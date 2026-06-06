use constitutional_runtime::{
    DispatchOutcome, Dispatcher, EvidenceRecord, NodeId, OperationalCommand,
};
use serde_json::json;
use std::sync::Mutex;

#[derive(Default)]
pub struct LocalDispatcher {
    evidence: Mutex<Vec<EvidenceRecord>>,
}

impl LocalDispatcher {
    pub fn evidence(&self) -> Vec<EvidenceRecord> {
        self.evidence
            .lock()
            .expect("evidence mutex poisoned")
            .clone()
    }
}

impl Dispatcher for LocalDispatcher {
    fn dispatch(&self, node_id: &NodeId, command: &OperationalCommand) -> DispatchOutcome {
        let evidence_ref = format!("labd://evidence/{}", node_id.0);
        self.evidence.lock().expect("evidence mutex poisoned").push(
            EvidenceRecord::from_execution_result(node_id, true, Some(&evidence_ref)),
        );
        DispatchOutcome::Success {
            evidence_ref: Some(evidence_ref),
            detail: Some(json!({
                "command": {
                    "namespace": command.namespace,
                    "verb": command.verb,
                    "args": command.args,
                    "target_runtime": command.target_runtime,
                },
                "substrate": "local.simulated"
            })),
        }
    }
}
