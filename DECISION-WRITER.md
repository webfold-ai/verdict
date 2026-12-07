# Native decision and model-writer contract

Owner instruction, Orca item131. Source implementation checkpoint; no trained browser/tool
policy, running-product wiring or performance result is established by this document.

The intended path is:

`observe -> permission-filter candidates -> native decision -> bounded writer if needed -> recheck observation/schema/authority -> existing executor -> outcome receipt`

| Surface | Native closed decisions | Model-written payload |
| --- | --- | --- |
| Browser | Operation, observed element, observed dropdown option; wait, complete or blocked | Text for the already selected field |
| MCP / WebMCP | Registered tool or completion; approved method of reaching a tool | Arguments against that exact tool's input schema |
| NLWeb / search | Ask/open/complete, selected result, and separately evaluated site-side result ranking | Query text |

Verdict owns the typed decision interface. Its existing Autofold `DualEngine` combines native
readers/classifiers; Autofold's existing Guardfold guard may decline the fast path. Guardfold
is an uncertainty/admission mechanism, **not authentication, permission, schema validation or
proof of task completion**. Those remain with the existing Telos/Conduit/Webfold authorities.
No Jev, browser-use, new hosted decider or parallel orchestrator is required.

## Implemented library slice

`Engine::decide_offered` calls the real existing `Engine::decide`, preserving `Act`, `Review`
and `Escalate`. `offered::Offered` encodes the current state, offered ids, labels, class indexes
and payload contracts using a versioned, byte-length-framed representation. `Offered::example`
labels an actually offered id using the same representation for distillation. Training uses
authorised verified records, not labels inferred from a successful HTTP response or agent prose.

Static enums still work. `offered::Slot` supplies64 snapshot-local class labels for runtime
tool/element/result catalogues. It is an observed candidate index, never a stable semantic
identity or permission. Models must learn and be evaluated on this candidate-aware input;
an existing raw-text model cannot be declared suitable for it. The selected class is resolved
against the current offered table, never a cached global index or model-written tool name.

An `Act` returns a `Plan`. `Review` exposes only a hint; an unavailable class becomes
`Escalate`. A plan's `confirm` rejects changes in tenant/session scope, authority identity,
catalogue identity, revision, state, candidate order, ids, labels and payload/schema contract.
Call it before asking the writer and after the writer returns. A caller that supplies stale
observations can still be wrong: executors must re-observe authoritative state immediately
before mutation and use their existing atomic/transactional checks where necessary.

Payload contracts are `None`, bounded `Text`, bounded `Query`, or bounded `Json` with an exact
schema identity. `Payload::check_bytes` checks size/UTF-8 only. It deliberately does not accept
JSON syntax, validate a schema, redact secrets or authorise a call. Writer output cannot replace
the plan's operation/target/tool identity. Use the existing parser, schema checks and executor
afterward; never execute generated selectors, scripts, shell or arbitrary remote tool ids.

Limits:64 candidates,32KiB state,512-byte labels,256-byte ids/schema identities and64KiB payload.
Over-limit input is refused, not silently truncated into a different choice set. Browser operation,
target and dropdown heads may be separate bounded decisions. If the required control was not
offered, re-observe/search using supported actions or use the existing bounded fallback. Do not
invent a hidden control or call a missing affordance a completed task.

## Consumer seams and remaining work

Read-only source mapping at inspection:

- Verdict default `6ea80e44c753e697dfc124bc1eb9c59f37305866` pins Autofold
  `9fe9e7e9b88f9eb2bc5de08a7aa4b50fd2eb5bd2`; its lock pins Guardfold
  `1c40b98fd1cceae7b94696feb56eda70c29ee365`. No dependency or lock change in this slice.
- Conduit `f60882965256b3017b44ebfe441b3151da8da038` has `federation::build_catalog`
  and `agent_loop_dispatch::ConduitDispatch`, which forwards an already selected name/arguments.
  It is a post-choice dispatch seam, not proof of a pre-argument selector. The pinned agent-loop
  crate lives in `webfold-coding-agent`; integrate at that loop's selection boundary, then retain
  Conduit's real dispatch rather than selecting again after the writer.
- GUI journey candidate `030518b139e1ffa69404910537311584d8d6adae` delegates individual tool
  choices to its existing runner child. Adding this library does not change that child.
- Existing Webfold engine/CDP/WebMCP selection and execution must retain observation freshness,
  target validation and current permissions. NLWeb selection/ranking needs a concrete current
  endpoint/index adapter; this slice does not claim a deployed `/ask` service.

Telos default `d9fe41315791e7ab036cec07adb05a51f8931783` already contains `telos-verdict`,
including `contracts::{Observation,CandidateAction,ContextBundle,ActionReceipt,Capability,EvaluationRow}`,
`risk_gate` and `loop_advisory`. Those are the canonical operational/receipt records; do not add
another companion or store. The lightweight `offered::ObservationBinding` in this crate is only
an opaque comparison key projected by that caller, not a competing serialised observation.
The adapter must bind the real tenant/session, authoritative permission epoch, catalogue/schema
identity and observation generation. The existing loop advisory is a shadow route classifier;
it is not evidence of pre-argument tool selection. `telos-verdict` root/member/lock integration
remains with item73, and this change does not alter it.

These consumer integrations remain unwired. No policy was distilled, installed or enabled,
no model/provider was switched, and no production/browser session was driven by this source.
Keep the existing selector as the bounded fallback until each head qualifies. Review/Escalate
never becomes forced Act; permission denial must never fall back around the denied action.

## Decision receipts and journey integration

Use the existing tenant-owned event/receipt path, not another store. Record the observation and
candidate-set identity, model/build/calibration identity, decision head, native verdict, chosen
opaque id, fallback reason and writer/schema validation result. Record separate native selection,
writer and execution timings, provider token/cost receipts where available, and task outcome.
Do not store credentials, private reasoning or unrestricted writer payloads in these receipts.
Missing accounting stays unavailable. Replaying a receipt must not execute the action again.

Item127 supplies the existing journey/replay view; extend its event contract under its current
owner. Its passing reducer/build checks are not evidence for this new decision policy. Item130
owns separate Switch scheduling parity; neither task authorises another runtime/controller.

## Qualification and falsifying cases

Keep the same writer model/settings, task, candidate construction, tool permissions, fresh
isolated fixture and task verifier in native versus existing-selector arms. Split training and
calibration from held-out evaluation by task/site/template; keep reordered candidate tables and
unseen tools/elements/results in the held-out set. Include shuffled-label and majority baselines.
Do not count agreement with a fallback as independently correct task completion.

Report per-head fast-path, Review/Escalate, invalid-target and stale-plan rates; task success and
unsafe-action counts; end-to-end and selection/writer/execution latency distributions; token and
cost coverage. Compare all arms including failures, retries and fallbacks. A faster accepted
subset does not establish a faster or equally reliable whole workflow.

Required counterexamples include changed catalogue/schema/permissions during writing, duplicate
ids/classes, unknown classes, absent tools, empty/oversized candidate sets, hidden search affordances,
partial pages, reordered dropdowns, injected descriptions, malformed/oversized arguments and a
false completion decision. A source mutation removing plan freshness checks must turn the focused
gate red before restoring a green source. Permission and task-verifier failures must block execution.

Focused source gates, through the existing managed build route:

```text
cargo test --release --locked --offline -p verdict --lib offered
cargo test --release --locked --offline -p verdict --lib offered_engine
cargo test --release --locked --offline --workspace
cargo clippy --release --locked --offline --workspace --all-targets -- -D warnings
```

The exact release/offline house gates above have not run. Hosted CI on source `412c0bd`
using Rust1.100.1 passed11 library tests (five new boundary cases, one real existing-engine
fixture plus five earlier tests),0failed/ignored, and workspace check/fmt/Clippy. That is real
source/fixture evidence, not held-out browser/MCP/NLWeb policy quality, a pinned house release,
runtime integration or production readiness. Subsequent source revisions require their own
checks; these historical results stay bound to their original head.

### Maintained house recipe

`flake.nix` uses the public caretaker/Crane library in [`webfold-ai/caretaker`](https://github.com/webfold-ai/caretaker) at
`b8cda7e4590c8aa6576d834c6363a6266ae5b9d8`, the existing house Rust1.99 compiler and the
workspace's actual Cargo version. All five locked Git SourceIDs are mapped, including both
Apeiron revisions; the25 registry entries remain pinned by Cargo.lock. There is no dependency,
licence exception or advisory-ignore change. All six standard check gates stay enabled.

The flake lock takes its NAR hashes from Webfold's existing public-pipeline lock at
`a1706b1cbf9c7c7f8098df108a0f4089c44f0626`; its root input name/revision match this recipe.
On 2026-12-08 the `tas-nix` input moved to the canonical repository name, `webfold-ai/caretaker`, at the same
revision, and the lock was regenerated with nix 2.35.6 on the build box: nix fetched that input again and kept its
NAR hash, and only the two `url` lines of the `tas-nix` node changed. The other four nodes were not fetched again;
their NAR hashes are inherited lock evidence, not newly recomputed checks. No Nix evaluation of the pipeline,
source acquisition, vendoring or build has run for this recipe. The preflight found no existing realised Verdict
closure, so a fresh managed input/closure preparation and whole-job admission stage is required; compiler presence
alone is insufficient.

Once that stage is actually admitted, use `nix build --no-update-lock-file .#verdict-deps`
and `nix flake check --no-update-lock-file`. The library's default package is its test gate,
not a claimed installed runtime/binary. Existing hosted stable-CI results and future pinned
Crane results must be recorded separately. No secret copying, alternate store trust or daemon
configuration is authorised by the recipe.

## External reference and limits

The owner supplied [Ora's evaluation](https://ora.ai/blog/evaluating-jev). Its
[published dataset description](https://raw.githubusercontent.com/ora/research/main/jev-agentic-web/README.md)
describes240 runs across9 browser,10 WebMCP and5 NLWeb tasks, both arms using the same writer.
It also states that per-step decision/cost records and raw traces are not in that release.
That study motivates the split; its speed, price and success results are not Webfold measurements
and do not qualify our native models or executors. No competitor code/assets are copied here.
