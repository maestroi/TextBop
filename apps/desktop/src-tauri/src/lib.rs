use serde::Serialize;
use tauri::Manager;

#[derive(Serialize)]
struct ActionInfo {
    id: String,
    name: String,
    description: String,
    category: String,
    tags: Vec<String>,
    aliases: Vec<String>,
    bias: f32,
    kind: String,
}

#[derive(Serialize)]
struct ActionResult {
    text: String,
    info: Option<String>,
    warnings: Vec<String>,
    kind: String,
}

fn kind_str(k: textbop_core::ActionKind) -> &'static str {
    match k {
        textbop_core::ActionKind::Transform => "transform",
        textbop_core::ActionKind::Generator => "generator",
        textbop_core::ActionKind::Validator => "validator",
        textbop_core::ActionKind::Inspector => "inspector",
    }
}

fn registry() -> textbop_core::Registry {
    textbop_core::Registry::new(textbop_actions::all_actions())
}

#[tauri::command]
fn list_actions() -> Vec<ActionInfo> {
    registry()
        .all()
        .iter()
        .map(|a| ActionInfo {
            id: a.id().to_string(),
            name: a.name().to_string(),
            description: a.description().to_string(),
            category: a.category().to_string(),
            tags: a.tags().iter().map(|s| s.to_string()).collect(),
            aliases: a.aliases().iter().map(|s| s.to_string()).collect(),
            bias: a.bias(),
            kind: kind_str(a.kind()).to_string(),
        })
        .collect()
}

#[tauri::command]
fn search_actions(query: String, limit: Option<usize>) -> Vec<ActionInfo> {
    let reg = registry();
    reg.search(&query, limit.unwrap_or(20))
        .into_iter()
        .map(|(a, _)| ActionInfo {
            id: a.id().to_string(),
            name: a.name().to_string(),
            description: a.description().to_string(),
            category: a.category().to_string(),
            tags: a.tags().iter().map(|s| s.to_string()).collect(),
            aliases: a.aliases().iter().map(|s| s.to_string()).collect(),
            bias: a.bias(),
            kind: kind_str(a.kind()).to_string(),
        })
        .collect()
}

#[tauri::command]
fn run_action(
    id: String,
    input: String,
    params: serde_json::Value,
) -> Result<ActionResult, String> {
    let reg = registry();
    let out = reg.run(&id, &input, &params).map_err(|e| e.message)?;
    Ok(ActionResult {
        text: out.text,
        info: out.info,
        warnings: out.warnings,
        kind: kind_str(
            reg.get(&id)
                .map(|a| a.kind())
                .unwrap_or(textbop_core::ActionKind::Transform),
        )
        .to_string(),
    })
}

#[tauri::command]
fn run_script(
    source: String,
    full_text: String,
    selection_start: Option<usize>,
    selection_end: Option<usize>,
    caret: Option<usize>,
) -> Result<serde_json::Value, String> {
    let selection = match (selection_start, selection_end) {
        (Some(s), Some(e)) => Some((s, e)),
        _ => None,
    };
    let input = textbop_scripting::ScriptInput {
        full_text: &full_text,
        selection,
        caret: caret.unwrap_or(full_text.len()),
    };
    let out = textbop_scripting::run_script(
        &source,
        &input,
        std::time::Duration::from_secs(2),
        64 * 1024 * 1024,
    )
    .map_err(|e| e.to_string())?;
    Ok(serde_json::json!({
        "text": out.text,
        "info": out.info,
        "errors": out.errors,
    }))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            list_actions,
            search_actions,
            run_action,
            run_script
        ])
        .setup(|app| {
            let _ = app.get_webview_window("main");
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
