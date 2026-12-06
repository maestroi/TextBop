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
    params: Vec<textbop_core::ParamSpec>,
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
            params: a.params(),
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
            params: a.params(),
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

fn keep_on_screen(window: &tauri::WebviewWindow) {
    let Ok(Some(monitor)) = window.current_monitor() else {
        return;
    };
    let work = monitor.work_area();
    let Ok(pos) = window.outer_position() else {
        return;
    };
    let Ok(size) = window.outer_size() else {
        return;
    };
    let min_visible = 80i32;
    let min_x = work.position.x - size.width as i32 + min_visible;
    let max_x = work.position.x + work.size.width as i32 - min_visible;
    let min_y = work.position.y;
    let max_y = work.position.y + work.size.height as i32 - min_visible;
    let x = pos.x.clamp(min_x, max_x);
    let y = pos.y.clamp(min_y, max_y);
    if x != pos.x || y != pos.y {
        let _ = window.set_position(tauri::PhysicalPosition::new(x, y));
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .invoke_handler(tauri::generate_handler![
            list_actions,
            search_actions,
            run_action,
            run_script
        ])
        .setup(|app| {
            if let Some(window) = app.get_webview_window("main") {
                let w = window.clone();
                window.on_window_event(move |event| {
                    if matches!(
                        event,
                        tauri::WindowEvent::Moved(_) | tauri::WindowEvent::Resized(_)
                    ) {
                        keep_on_screen(&w);
                    }
                });
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
