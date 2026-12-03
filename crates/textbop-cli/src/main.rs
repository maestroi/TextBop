use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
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
    /// List available actions
    List,
    /// Show details for an action
    Describe { id: String },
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
        Cmd::List => {
            for a in registry.all() {
                println!("{}\t{}", a.id(), a.name());
            }
        }
        Cmd::Describe { id } => {
            let a = registry
                .get(&id)
                .with_context(|| format!("unknown action: {id}"))?;
            println!("id: {}", a.id());
            println!("name: {}", a.name());
            println!("description: {}", a.description());
            println!("category: {}", a.category());
            println!("tags: {}", a.tags().join(", "));
            println!("aliases: {}", a.aliases().join(", "));
            println!("bias: {}", a.bias());
        }
        Cmd::Run { id, params } => {
            let a = registry
                .get(&id)
                .with_context(|| format!("unknown action: {id}"))?;
            let params: serde_json::Value =
                serde_json::from_str(&params).context("invalid --params JSON")?;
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
