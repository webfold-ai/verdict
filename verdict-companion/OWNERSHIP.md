# T0 ownership record

Per `.agent-work/verdict-handover-2026-09-21/TASKS.md`'s shared preamble:
"before editing, give the integrator exact intended paths; shared manifests,
root exports and dispatch/session integration belong to T0's integrator."
This is that record — concretized against real repo layout, not TASKS.md's
looser prose.

Everything below is a **new** file/path unless marked `(existing, edit)`.
Two tasks touching the same `(existing, edit)` path is the collision this
table exists to prevent — check here before creating a file TASKS.md only
loosely scoped.

| Task | Owns | Notes |
|---|---|---|
| **T0** (this crate) | `tim/verdict-companion/**` (new crate: `Cargo.toml`, `src/lib.rs`, `src/contracts.rs`, `examples/observation_demo.rs`, `tests/serde_roundtrip.rs`, this file) + `tim/Cargo.toml` (existing, edit — one line, added `verdict-companion` to `members`) | No edits to conduit/, agent-loop/, telos/, webfold/, syndesi/ source. |
| **T1** | `AT-SPI2-cua/crates/{atspi-perception,uinput-action,mcp-server}/src/**` | Confirm the prior desktop session (`term_9b058497-f58b-4244-a6f7-c85d7bc8f937` per the handover's session list) has relinquished these files before editing — do not assume. |
| **T2** | New compression/CCR adapter test files (path TBD by T2 under `ai-gateway/tests/` or `headroom/crates/headroom-core/tests/`) + `ai-gateway/src/pipelines/headroom_compress.rs` (existing, edit) | T0 (not T2) owns `ai-gateway`'s router registration/manifest — T2 does not touch `ai-gateway/src/pipelines/mod.rs` or `Cargo.toml`. |
| **T3** | New Conduit context-query adapter (e.g. `conduit/src/context_query.rs`, new) + new Memoryfold retrieval adapter/tests (e.g. `memoryfold/src/context_retrieval.rs`, new) | Explicitly NOT `twn-group/syndesi/src/session.rs` or `main.rs` (that's T4/T0). Uses [`crate::contracts::ContextBundle`]/[`crate::contracts::EvidenceItem`] as the return shape. |
| **T4** | `twn-group/syndesi/src/session.rs` (existing, edit) — compaction/context seam + its own focused tests | Only T0 integrates CLI/`main.rs` dispatch changes; T4 does not touch `main.rs`. Depends on T2 (compression) + T3 (`ContextBundle` retrieval). |
| **T5** | `tim/verdict-companion/src/capability.rs` (new, sibling to `contracts.rs` — proposed location, since [`crate::contracts::Capability`]/`ContractVerdict` already live here) + its own tests | Uses `modelfold::auto::{action,synth,ratchet,contract,artifact}` directly (T5 DOES take a real `modelfold` dependency, unlike T0's contracts, which only mirror `contract::Verdict`'s shape). Depends on T0 (this crate) + T3 (context for episode mining). |
| **T6** | New demo UI/packaging area — proposed `tim/verdict-companion-ui/` (separate crate/dir), or a GJS bridge under it if the compositor UI requires one | No backend-library edits (not `contracts.rs`, not `agent-loop`, not `conduit`). Depends on T1-T5. |
| **T7** | New eval fixtures/runner/report — proposed `tim/verdict-companion/eval/` (fixtures + runner script, NOT part of the `verdict-companion` Cargo crate itself — keep eval out of the lib's own build graph) | No tuning of product code, no hidden label adjustment. Produces [`crate::contracts::EvaluationRow`] rows. |

## What T0 actually verified working (not proposed) this session

- `verdict_companion::contracts` — all six record types, real `serde` JSON
  round-trip, `cargo test -p verdict-companion`.
- `ActionSpec` — verified 1:1 against `agent_loop::action::CodeAction`'s
  real source (all 7 variants), not paraphrased.
- `EffectStatus` — verified to match `agent_loop::dispatch::McpDispatch::call`'s
  and `conduit::agent_loop_dispatch::ConduitDispatch::call`'s real
  `Option<Result<String, String>>` three-state shape exactly — this is the
  contract T1-T7 should target for "typed unsupported action," not a new one.
- `examples/observation_demo.rs` — a REAL local MCP server (conduit's own
  tested `echo_mcp_fixture` binary) spawned, federated through Conduit's real
  `spawn_upstreams`/`build_catalog`/`call_federated`, producing one real
  `Observation` from a real tool call, plus one real `ActionReceipt` with
  `EffectStatus::Unsupported` from a genuine catalog miss.
- `src/risk_gate.rs` + `policies/tool-call-risk.jdm.json` — a real tool-call
  risk gate: `CandidateAction` -> real `telos_policy::PolicyEngine::authorize`
  (Cedar + real GoRules `zen-engine`, own `verdict.tool.*` purpose namespace,
  does not touch `telos-client::agent_loop_gate::TelosPolicyGate`). Three
  real tiers proven by test: Read/Glob/Grep/Think allowed; Write/Edit denied
  by the real Zen per-action cost cap; Bash denied outright at the Zen
  table. Denials escalate through a real `verdict::Choice`
  (`EscalationRoute`) into a `Handoff` record.
- `src/loop_advisory.rs` — a real shadow-mode `verdict::Choice` classifier
  over `agent_loop::turn::plan_turn` (the pure, already-tested turn
  scheduler). Never overrides the real route; records agreement as a
  witness (the `auto::interpose` pattern from `SPEC-AGENT-DETERMINISM.md`
  §11.4, generalized beyond tool calls). Only covers the 5 of 9 `TurnRoute`
  variants `plan_turn` can actually return — confirmed by reading its body.

## Real, disclosed gaps (do not assume these are done)

- `McpConfig::Remote` (HTTP/SSE) is still an unimplemented stub in
  `conduit/src/federation.rs` — confirmed live in code, not just prior notes.
  Any task needing a remote MCP endpoint (e.g. Operately/projects-tas) is
  blocked on this, same as before this session.
- `webfold-mcp` is a real, buildable local MCP binary
  (`webfold/src/bin/webfold_mcp.rs`) but is NOT yet federated into
  `verdict-companion`'s demo or `syndesi`'s catalog — `examples/observation_demo.rs`
  uses conduit's `echo_mcp_fixture` instead (zero build risk, already
  integration-tested in conduit's own suite). Wiring `webfold-mcp` in is a
  real, ready next step, following `syndesi/src/main.rs`'s existing
  `inject_lexigraph_upstream`/`SYNDESI_LEXIGRAPH_BIN` pattern — not attempted
  here to keep T0's own scope to contracts + one proof, not a second product
  integration.
- the context contract's `{Observation,Decision,Handoff,Engram,LoopRun}` already
  exists with a very similar field shape to this crate's `Observation` — see
  `crate::contracts` module docs for why this crate reimplements rather than
  depends on it (that crate doesn't compile standalone, 113 pre-existing
  errors). If it is ever fixed, reconciling these two shapes (not
  maintaining two parallel `Observation` types forever) is real future work,
  not done here.
- `TelosPolicyGate::check_full` is real and wired (`twn-group/telos/telos-client/
  src/agent_loop_gate.rs`, implements `agent_loop::gate::PolicyGate`), but the
  claim-verification-loop spec it would eventually gate on
  (`twn-group/telos/docs/specs/claim-verification-loop.md`) has **zero** Rust
  implementation yet — confirmed, a 360-line design doc only. T7's "Telos may
  record completion only after the independent checker passes" done-criterion
  is not buildable until that spec has real code.
