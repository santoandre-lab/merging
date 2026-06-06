use constitutional_runtime::AdmissionDecision;

mod labd_tests {
    use anyhow::Result;
    use labd::act::Act;
    use labd::register::RegisterProjection;
    use serde_json::Value;
    use std::path::{Path, PathBuf};

    pub fn repo_path(path: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(path)
    }

    pub fn load_act(path: &str) -> Result<Act> {
        let value: Value = serde_json::from_str(&std::fs::read_to_string(repo_path(path))?)?;
        Act::from_value(value)
    }

    pub fn load_register() -> Result<RegisterProjection> {
        RegisterProjection::from_path(repo_path("register/projection.json"))
    }
}

use labd_tests::{load_act, load_register, repo_path};

#[test]
fn gate_1_register_act_admits_and_lowers() {
    let act = load_act("register/acts/lab512-register.act.json").unwrap();
    let register = load_register().unwrap();
    let outcome = labd::bridge::admit_route_lower(&act, &register.admission_context(None)).unwrap();
    assert_eq!(outcome.admission.decision, AdmissionDecision::Yes);
    assert!(outcome.admission.passport_id.is_some());
    assert!(outcome.admission.visa_id.is_some());
    assert!(outcome.admission.gate_id.is_some());
    assert!(!outcome.graph.is_empty());
    assert!(!outcome.plan.node_plans.is_empty());
}

#[test]
fn l06_health_closes_end_to_end() {
    let act = load_act("register/acts/l06-health.act.json").unwrap();
    let register = load_register().unwrap();
    let evidence = tempfile::NamedTempFile::new().unwrap();
    let runtime = labd::runtime::LabRuntime::local(evidence.path()).unwrap();
    let receipt = runtime
        .run_act(&act, &register.admission_context(None))
        .unwrap();
    assert_eq!(receipt.act["did"], "probe.health");
    assert_eq!(receipt.receipt_version, "receipt.v0");
    assert!(!receipt.envelope_hash.is_empty());
    assert!(receipt
        .evidence
        .iter()
        .any(|r| r.kind == "execution.report"));
}

#[test]
fn due_tick_runs_l06() {
    let register = load_register().unwrap();
    let evidence = tempfile::NamedTempFile::new().unwrap();
    let runtime = labd::runtime::LabRuntime::local(evidence.path()).unwrap();
    let receipts = labd::clock::tick_file(
        &runtime,
        repo_path("register/due-acts.json"),
        &register,
        "2026-06-05T00:00:00Z",
    )
    .unwrap();
    assert_eq!(receipts.len(), 1);
    assert_eq!(receipts[0].act["did"], "probe.health");
}
