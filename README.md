# LogLine lab merge runtime

This workspace marries the referenced `logline-engine` crates and `constitutional-runtime` into one Rust process named `labd`.

## Gates implemented

- `labd certify` reads a real nine-slot Act.
- `labd admit` evaluates it with register-fed passports, visas, and gates.
- `labd route` / `labd lower` compile the Act through Strong Grammar into IR and a lowered operational plan.
- `labd close` executes the plan in-process, records evidence, and asks `logline-status` to close the receipt.
- `labd tick` reads due Acts and runs each through the same close path.
- `translator/src/middleware.mjs` turns a human sentence into a candidate Act and can call `labd admit`.

## Example

```bash
cargo run -p labd -- close register/acts/l06-health.act.json --register register/projection.json --evidence /tmp/labd-evidence.ndjson
```
