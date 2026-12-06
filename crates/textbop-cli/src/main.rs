use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
mod update;
use std::io::{Read, Write};
use std::process::ExitCode;

#[derive(Parser)]
#[command(
    name = "textbop",
    version,
    about = "Privacy-first text transformation CLI"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Transform stdin with an action id
    Run {
        /// Action id (e.g. json.format)
        id: String,
        /// JSON params object
        #[arg(long, default_value = "{}")]
        params: String,
    },
    /// Run a Boop-compatible script file against stdin
    Script {
        /// Path to the .js script file
        file: String,
    },
    /// List available actions
    List {
        /// Emit JSON
        #[arg(long)]
        json: bool,
    },
    /// Update to the latest release
    Update,
    /// Show details for an action
    Describe {
        id: String,
        /// Emit JSON
        #[arg(long)]
        json: bool,
    },
}

fn validate_params(a: &dyn textbop_core::Action, params: &serde_json::Value) -> Result<()> {
    for spec in a.params() {
        let v = params.get(spec.name);
        if spec.required && v.is_none() {
            return Err(anyhow::anyhow!("missing required param: {}", spec.name));
        }
        let Some(v) = v else { continue };
        match &spec.ty {
            textbop_core::ParamType::Enum(allowed) => {
                let s = v
                    .as_str()
                    .context(format!("param {} must be a string", spec.name))?;
                if !allowed.iter().any(|a| a == s) {
                    return Err(anyhow::anyhow!(
                        "param {} must be one of: {}",
                        spec.name,
                        allowed.join(", ")
                    ));
                }
            }
            textbop_core::ParamType::Int | textbop_core::ParamType::Decimal => {
                let n = v
                    .as_f64()
                    .context(format!("param {} must be a number", spec.name))?;
                if let Some(min) = spec.min {
                    if n < min {
                        return Err(anyhow::anyhow!("param {} must be >= {min}", spec.name));
                    }
                }
                if let Some(max) = spec.max {
                    if n > max {
                        return Err(anyhow::anyhow!("param {} must be <= {max}", spec.name));
                    }
                }
            }
            textbop_core::ParamType::Bool => {
                if !v.is_boolean() {
                    return Err(anyhow::anyhow!("param {} must be a boolean", spec.name));
                }
            }
            textbop_core::ParamType::String | textbop_core::ParamType::Multiline => {
                if !v.is_string() {
                    return Err(anyhow::anyhow!("param {} must be a string", spec.name));
                }
            }
        }
    }
    Ok(())
}

fn kind_str(k: textbop_core::ActionKind) -> &'static str {
    match k {
        textbop_core::ActionKind::Transform => "transform",
        textbop_core::ActionKind::Generator => "generator",
        textbop_core::ActionKind::Validator => "validator",
        textbop_core::ActionKind::Inspector => "inspector",
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e:#}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    let registry = textbop_core::Registry::new(textbop_actions::all_actions());
    match cli.cmd {
        Cmd::List { json } => {
            if json {
                let items: Vec<serde_json::Value> = registry
                    .all()
                    .iter()
                    .map(|a| {
                        serde_json::json!({
                            "id": a.id(),
                            "name": a.name(),
                            "description": a.description(),
                            "category": a.category(),
                            "tags": a.tags(),
                            "aliases": a.aliases(),
                            "bias": a.bias(),
                            "kind": kind_str(a.kind()),
                            "params": a.params(),
                        })
                    })
                    .collect();
                println!("{}", serde_json::to_string_pretty(&items)?);
            } else {
                for a in registry.all() {
                    println!("{}\t{}", a.id(), a.name());
                }
            }
        }
        Cmd::Describe { id, json } => {
            let a = registry
                .get(&id)
                .with_context(|| format!("unknown action: {id}"))?;
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "id": a.id(),
                        "name": a.name(),
                        "description": a.description(),
                        "category": a.category(),
                        "tags": a.tags(),
                        "aliases": a.aliases(),
                        "bias": a.bias(),
                        "kind": kind_str(a.kind()),
                        "params": a.params(),
                    }))?
                );
            } else {
                println!("id: {}", a.id());
                println!("name: {}", a.name());
                println!("description: {}", a.description());
                println!("category: {}", a.category());
                println!("tags: {}", a.tags().join(", "));
                println!("aliases: {}", a.aliases().join(", "));
                println!("bias: {}", a.bias());
                println!("kind: {}", kind_str(a.kind()));
                for p in a.params() {
                    println!("param: {} ({:?})", p.name, p.ty);
                }
            }
        }
        Cmd::Script { file } => {
            let source = std::fs::read_to_string(&file)
                .with_context(|| format!("failed to read script: {file}"))?;
            let mut input = String::new();
            std::io::stdin()
                .read_to_string(&mut input)
                .context("failed to read stdin")?;
            let input_ref = textbop_scripting::ScriptInput::new(&input);
            let out = textbop_scripting::run_script(
                &source,
                &input_ref,
                std::time::Duration::from_secs(2),
                64 * 1024 * 1024,
            )
            .map_err(|e| anyhow::anyhow!("{e}"))?;
            let mut stdout = std::io::stdout().lock();
            stdout
                .write_all(out.text.as_deref().unwrap_or(&input).as_bytes())
                .context("failed to write stdout")?;
            for i in &out.info {
                eprintln!("info: {i}");
            }
            for e in &out.errors {
                eprintln!("error: {e}");
            }
        }
        Cmd::Update => {
            update::run()?;
        }
        Cmd::Run { id, params } => {
            let a = registry
                .get(&id)
                .with_context(|| format!("unknown action: {id}"))?;
            let params: serde_json::Value =
                serde_json::from_str(&params).context("invalid --params JSON")?;
            validate_params(a, &params)?;
            let mut input = String::new();
            std::io::stdin()
                .read_to_string(&mut input)
                .context("failed to read stdin")?;
            let out = a.run(&input, &params).map_err(|e| anyhow::anyhow!("{e}"))?;
            let mut stdout = std::io::stdout().lock();
            stdout
                .write_all(out.text.as_bytes())
                .context("failed to write stdout")?;
            if let Some(info) = &out.info {
                eprintln!("info: {info}");
            }
            for w in &out.warnings {
                eprintln!("warning: {w}");
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn json_format() -> Box<dyn textbop_core::Action> {
        textbop_actions::all_actions()
            .into_iter()
            .find(|a| a.id() == "json-format")
            .unwrap()
    }

    #[test]
    fn validate_params_rejects_out_of_range() {
        let a = json_format();
        let params = serde_json::json!({"indent": 99});
        assert!(validate_params(a.as_ref(), &params).is_err());
    }

    #[test]
    fn validate_params_accepts_valid() {
        let a = json_format();
        let params = serde_json::json!({"indent": 4});
        assert!(validate_params(a.as_ref(), &params).is_ok());
    }

    #[test]
    fn validate_params_rejects_wrong_type() {
        let a = json_format();
        let params = serde_json::json!({"indent": "four"});
        assert!(validate_params(a.as_ref(), &params).is_err());
    }
}
