use anyhow::{Context, Result};
use constitutional_runtime::{
    close_execution_evidence, execute_compiled_plan, AdmissionContext, AdmissionDecision,
    EvidenceRecord, EvidenceStore, ExecutionReport, FileEvidenceStore,
};
use logline_status::{compute_envelope_hash, content_hash, tuple_hash, Canon, Operation};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::Path;

use crate::{act::Act, bridge, substrate::LocalDispatcher};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LabReceipt {
    pub receipt_version: String,
    pub act: Value,
    pub admission: Value,
    pub strong_grammar: String,
    pub ir_graph: Value,
    pub execution: Value,
    pub evidence: Vec<EvidenceRecord>,
    pub engine: Value,
    pub hashes: Value,
    pub envelope_hash: String,
}

pub struct LabRuntime {
    canon: Canon,
    store: Box<dyn EvidenceStore>,
}

impl LabRuntime {
    pub fn new(canon: Canon, store: Box<dyn EvidenceStore>) -> Self {
        Self { canon, store }
    }

    pub fn local(evidence_path: impl AsRef<Path>) -> Result<Self> {
        let canon = Canon::from_json_str(include_str!(
            "../../engine/crates/status/examples/logline.canon.json"
        ))
        .context("load bundled LogLine canon")?;
        Ok(Self::new(
            canon,
            Box::new(FileEvidenceStore::new(evidence_path)),
        ))
    }

    pub fn run_act(&self, act: &Act, admission_ctx: &AdmissionContext) -> Result<LabReceipt> {
        let bridged = bridge::admit_route_lower(act, admission_ctx)?;
        let mut evidence = Vec::new();
        evidence.push(EvidenceRecord {
            kind: "admission.ruling".into(),
            payload_json: serde_json::to_value(&bridged.admission)?,
        });

        if bridged.admission.decision != AdmissionDecision::Yes {
            evidence.push(EvidenceRecord::from_closure_status(
                &constitutional_runtime::NodeId("admission".into()),
                false,
                json!({"reason": "admission did not return yes"}),
            ));
            close_execution_evidence(self.store.as_ref(), evidence.clone())?;
            return self.close_receipt(
                act,
                bridged.strong_json,
                serde_json::to_value(&bridged.graph)?,
                None,
                evidence,
            );
        }

        for node_plan in &bridged.plan.node_plans {
            evidence.push(EvidenceRecord::from_plan(
                &node_plan.node_id,
                &node_plan.lowering,
                &node_plan.command,
            ));
        }

        let dispatcher = LocalDispatcher::default();
        let report = execute_compiled_plan(&bridged.plan, &dispatcher);
        evidence.extend(dispatcher.evidence());
        evidence.push(EvidenceRecord {
            kind: "execution.report".into(),
            payload_json: serde_json::to_value(&report)?,
        });
        for result in &report.results {
            evidence.push(EvidenceRecord::from_closure_status(
                &result.node_id,
                matches!(
                    result.outcome,
                    constitutional_runtime::NodeOutcome::Success { .. }
                ),
                serde_json::to_value(&result.outcome)?,
            ));
        }
        close_execution_evidence(self.store.as_ref(), evidence.clone())?;
        self.close_receipt(
            act,
            bridged.strong_json,
            serde_json::to_value(&bridged.graph)?,
            Some(report),
            evidence,
        )
    }

    fn close_receipt(
        &self,
        act: &Act,
        strong_grammar: String,
        ir_graph: Value,
        report: Option<ExecutionReport>,
        evidence: Vec<EvidenceRecord>,
    ) -> Result<LabReceipt> {
        let engine_logline = act.to_engine_logline();
        let engine = logline_status::run(&self.canon, &engine_logline, Operation::Confirmar)
            .context("engine close")?;
        let mut receipt_value = json!({
            "receipt_version": "receipt.v0",
            "act": act.to_value(),
            "admission": evidence.iter().find(|r| r.kind == "admission.ruling").map(|r| r.payload_json.clone()),
            "strong_grammar": strong_grammar,
            "ir_graph": ir_graph,
            "execution": report,
            "evidence": evidence,
            "engine": engine,
        });
        let tuple = tuple_hash(&receipt_value)?;
        let content = content_hash(&receipt_value)?;
        receipt_value["hashes"] = json!({
            "tuple_hash": tuple,
            "content_hash": content,
        });
        let envelope = compute_envelope_hash(&receipt_value)?;
        receipt_value["envelope_hash"] = json!(envelope);
        serde_json::from_value(receipt_value).context("build lab receipt")
    }
}
