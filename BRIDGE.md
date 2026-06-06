# Gate 1 bridge notes

This repository now makes the seam executable instead of merely describing it.

## Compiled shape

1. A nine-slot JSON Act is parsed by `labd::act::Act`.
2. `Act::to_proposed` produces `constitutional_runtime::ProposedLogLineAct` for `evaluate_admission`.
3. `RegisterProjection::admission_context` turns closed passports, visas, and gates into the pure `AdmissionContext`.
4. `Act::strong_json` lowers the Act's `this.execute` payload to Strong Grammar `Execute` JSON.
5. `compile_strong_json_to_ir_graph` emits the constitutional IR graph.
6. `plan_ir_graph` validates, routes, and lowers the graph with `StandardRuntimeLowerer` and a local `labd.local` manifest.
7. `execute_compiled_plan` runs in-process through `LocalDispatcher`.
8. `close_execution_evidence` writes evidence records.
9. `logline_status::run` closes the original Act through the LogLine engine.
10. `tuple_hash`, `content_hash`, and `compute_envelope_hash` produce the receipt identity.

## Gate result

The fixture `register/acts/lab512-register.act.json` is admitted by the real admission evaluator and produces a lowered plan. The fixture `register/acts/l06-health.act.json` closes end-to-end through the same runtime path.

## Deferred by design

Remote summon transport, TS/oclif CLI, bench UI, experiments, capacity projections, and small-model Operational Grammar execution remain outside this v1 runtime seam.
