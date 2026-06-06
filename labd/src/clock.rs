use anyhow::{Context, Result};
use serde_json::Value;
use std::{fs, path::Path};

use crate::{
    act::Act,
    register::RegisterProjection,
    runtime::{LabReceipt, LabRuntime},
};

pub fn tick_file(
    runtime: &LabRuntime,
    acts_path: impl AsRef<Path>,
    register: &RegisterProjection,
    now: &str,
) -> Result<Vec<LabReceipt>> {
    let text = fs::read_to_string(acts_path.as_ref())
        .with_context(|| format!("read acts {}", acts_path.as_ref().display()))?;
    let values: Vec<Value> = serde_json::from_str(&text).context("parse acts array")?;
    let ctx = register.admission_context(Some(now.to_string()));
    let mut receipts = Vec::new();
    for value in values {
        if is_due(&value, now) {
            let act = Act::from_value(value)?;
            receipts.push(runtime.run_act(&act, &ctx)?);
        }
    }
    Ok(receipts)
}

fn is_due(value: &Value, now: &str) -> bool {
    let when = value
        .get("when")
        .and_then(Value::as_str)
        .unwrap_or_default();
    matches!(when, "*" | "any_time" | "due" | "now") || when <= now
}
