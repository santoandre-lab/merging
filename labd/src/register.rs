use anyhow::{Context, Result};
use constitutional_runtime::{AdmissionContext, Gate, Passport, Visa};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{fs, path::Path};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct RegisterProjection {
    #[serde(default)]
    pub passports: Vec<Passport>,
    #[serde(default)]
    pub visas: Vec<Visa>,
    #[serde(default)]
    pub gates: Vec<Gate>,
}

impl RegisterProjection {
    pub fn admission_context(&self, now: Option<String>) -> AdmissionContext {
        AdmissionContext {
            passports: self.passports.clone(),
            visas: self.visas.clone(),
            gates: self.gates.clone(),
            boundaries: vec![],
            now,
        }
    }

    pub fn from_path(path: impl AsRef<Path>) -> Result<Self> {
        let text = fs::read_to_string(path.as_ref())
            .with_context(|| format!("read register projection {}", path.as_ref().display()))?;
        serde_json::from_str(&text).context("parse register projection")
    }

    pub fn from_acts(acts: &[Value]) -> Result<Self> {
        let mut projection = RegisterProjection::default();
        for act in acts {
            let did = act.get("did").and_then(Value::as_str).unwrap_or_default();
            let body = act.get("this").cloned().unwrap_or(Value::Null);
            match did {
                "register.passport" => projection.passports.push(serde_json::from_value(body)?),
                "register.visa" => projection.visas.push(serde_json::from_value(body)?),
                "register.gate" => projection.gates.push(serde_json::from_value(body)?),
                _ => {}
            }
        }
        Ok(projection)
    }
}
