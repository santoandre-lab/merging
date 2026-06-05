use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use serde_json::Value;
use std::{fs, path::PathBuf};

use labd::act::Act;
use labd::register::RegisterProjection;
use labd::runtime::LabRuntime;

#[derive(Parser)]
#[command(name = "labd", about = "One-process LogLine + constitutional runtime")]
struct Cli {
    #[command(subcommand)]
    cmd: Command,
}

#[derive(Subcommand)]
enum Command {
    Certify {
        act: PathBuf,
    },
    Admit {
        act: PathBuf,
        #[arg(long)]
        register: PathBuf,
    },
    Route {
        act: PathBuf,
        #[arg(long)]
        register: PathBuf,
    },
    Lower {
        act: PathBuf,
        #[arg(long)]
        register: PathBuf,
    },
    Close {
        act: PathBuf,
        #[arg(long)]
        register: PathBuf,
        #[arg(long, default_value = "evidence.ndjson")]
        evidence: PathBuf,
    },
    Evidence {
        act: PathBuf,
        #[arg(long)]
        register: PathBuf,
        #[arg(long, default_value = "evidence.ndjson")]
        evidence: PathBuf,
    },
    Tick {
        acts: PathBuf,
        #[arg(long)]
        register: PathBuf,
        #[arg(long)]
        now: String,
        #[arg(long, default_value = "evidence.ndjson")]
        evidence: PathBuf,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.cmd {
        Command::Certify { act } => print_json(&load_act(&act)?.to_value()),
        Command::Admit { act, register } => {
            let act = load_act(&act)?;
            let register = RegisterProjection::from_path(register)?;
            let ctx = register.admission_context(None);
            print_json(&serde_json::to_value(
                constitutional_runtime::evaluate_admission(&act.to_proposed(), &ctx),
            )?)
        }
        Command::Route { act, register } | Command::Lower { act, register } => {
            let act = load_act(&act)?;
            let register = RegisterProjection::from_path(register)?;
            let bridged = labd::bridge::admit_route_lower(&act, &register.admission_context(None))?;
            print_json(&serde_json::to_value(&bridged.plan)?)
        }
        Command::Close {
            act,
            register,
            evidence,
        }
        | Command::Evidence {
            act,
            register,
            evidence,
        } => {
            let act = load_act(&act)?;
            let register = RegisterProjection::from_path(register)?;
            let runtime = LabRuntime::local(evidence)?;
            let receipt = runtime.run_act(&act, &register.admission_context(None))?;
            print_json(&serde_json::to_value(receipt)?)
        }
        Command::Tick {
            acts,
            register,
            now,
            evidence,
        } => {
            let register = RegisterProjection::from_path(register)?;
            let runtime = LabRuntime::local(evidence)?;
            let receipts = labd::clock::tick_file(&runtime, acts, &register, &now)?;
            print_json(&serde_json::to_value(receipts)?)
        }
    }
}

fn load_act(path: &PathBuf) -> Result<Act> {
    let text = fs::read_to_string(path).with_context(|| format!("read act {}", path.display()))?;
    let value: Value = serde_json::from_str(&text).context("parse act json")?;
    Act::from_value(value)
}

fn print_json(value: &Value) -> Result<()> {
    println!("{}", serde_json::to_string_pretty(value)?);
    Ok(())
}
