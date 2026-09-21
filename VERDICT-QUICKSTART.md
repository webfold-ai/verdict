# Verdict quickstart — wire a typed decision into any project in under 5 minutes

This is the recipe referenced by `conduit/VERDICT-SPEC.md` §4.3.3 ("a person new
to the codebase MUST be able to add one new typed decision in under 30
minutes"), tightened for the case where an AI agent is doing the wiring. Three
worked examples exist and are the reference implementation of this recipe, not
just prose — two ran live, end-to-end, against real data; the third is
written and compiles but was blocked from a live run by an unrelated,
pre-existing environment issue (disclosed, not hidden, in its own section):

- `tim/verdict/examples/orca_triage.rs` — **ran live.** Classifies real,
  live `orca worktree ps` agent status text as `NeedsAttention` vs
  `OnTrack`. 8/8 real messages classified correctly on inspection, including
  one flagged `Review` (genuinely ambiguous) rather than forced.
- `webfold/examples/verdict_escalation.rs` — **ran live**, twice, against
  real URLs (`example.com`, a live Wikipedia article). Does a real HTTP
  fetch, computes a real content-ratio signal, decides `Accept`/`Escalate`
  via `verdict`, and on escalation actually re-fetches through webfold's own
  real stealth `headless::Page` engine (never a Chromium wrapper — see the
  file's own header comment) and prints the real extracted content.
- `vocalize-rs/src/voice_intent.rs` + `examples/voice_intent_demo.rs`
  (behind the `verdict` feature) — classifies an utterance the deterministic
  `commands::apply_transcript`/`parse_command` grammar already treated as
  plain dictation into `Dictation` vs `LikelyCommand`, in shadow mode
  (augmenting, never gating, the existing dispatch). **Written but NOT
  successfully compiled or run this session** — every build attempt,
  including a plain default-feature build with none of this session's
  changes active, hit the same pre-existing environment blocker. See "Known
  limits" below for the exact reason; do not treat this file as verified
  until it has actually compiled.

## The six steps

1. **State the decision as a question with 2–6 named outcomes.** Not "is this
   good" (unbounded) — "which of these N things is this" (a `Choice`). If the
   real call site needs a float score or a yes/no with a magnitude, that's
   `modelfold::auto`'s `Score`/`Noul` primitives directly (see
   `conduit/VERDICT-SPEC.md` §4.2) — `verdict`'s derive macro today only
   covers `Choice`.

2. **Write the `#[derive(Choice)]` enum.**
   ```rust
   #[derive(Choice, Debug, Clone, PartialEq, Eq)]
   #[verdict(instructions = "Should this fetch result be accepted or escalated?")]
   enum FetchAction {
       #[verdict("The fetch returned real content or a legitimate empty result")]
       Accept,
       #[verdict("The fetch was blocked, thin-content, or a challenge page")]
       Escalate,
   }
   ```
   Fieldless variants only — a `Choice` variant is a class label, not a
   payload (`verdict-derive` enforces this at compile time).

3. **Collect at least 4 REAL labeled examples — never fabricate them.** Pull
   the raw text from the target system itself: real log lines, real
   transcripts, real doc-evidence, real CLI/JSON output. This is the step an
   AI agent should spend most of its 5 minutes on, and it is also the step
   that makes the difference between a demo and a disclosed-thin proof:
   grep the target repo's own docs/logs/tests for real observed instances of
   each outcome before writing a single `Example::new(...)` call. If a class
   only has 2 real instances available right now, say so in a comment — don't
   pad it with invented text to make the set look balanced.

4. **Distill once, cache the `Engine`.**
   ```rust
   let engine = Engine::<FetchAction>::distill(&examples)?; // needs >=4 examples
   ```
   Distillation is the one non-trivial-cost step (tens of ms to seconds,
   depending on example count) — do it once at startup/build time, not per
   decision.

5. **Decide at the call site.**
   ```rust
   match engine.decide(&observed_text) {
       Verdict::Act(FetchAction::Accept) => { /* proceed */ }
       Verdict::Act(FetchAction::Escalate) | Verdict::Review(_) => { /* escalate path */ }
       Verdict::Escalate => { /* fall through to the existing (pre-verdict) path */ }
   }
   ```

6. **`Verdict::Escalate` (and usually `Review`) MUST fall through to whatever
   the call site already did before verdict existed.** Verdict is additive —
   it never becomes the only path to an outcome, and it never gates a
   deterministic/security-critical decision (`conduit/VERDICT-SPEC.md` §4.5's
   augment-never-gate rule). If the call site has no safe fallback today,
   that is a sign verdict is the wrong tool there, not a reason to force it.

## What this buys you (vs. TypeSafe.ai / Jev's `s1-rs`)

Same four-line shape (`ask a typed question → get a verdict → branch`), same
compiler-enforced exhaustiveness — but in-process, sub-millisecond once
distilled, zero network call, zero per-decision cost, and no data leaves the
machine. The gap this recipe closes is ergonomics, not capability — see
`conduit/VERDICT-SPEC.md` Part 1 for the full comparison.

## Handing this to an AI agent

The prompt that actually works, verified live against two of the three examples above (webfold, orca):

> "Wire a verdict typed decision into `<project>` for `<the specific
> decision>`. Read `tim/VERDICT-QUICKSTART.md` and follow its six steps. Pull
> the training examples from real text already in this repo (logs, docs,
> fixtures, prior output) — do not invent example text. Show me the
> `#[derive(Choice)]` enum, the example set with where each example's text
> came from, and the call site before you write the distill/decide wiring."

The last sentence is load-bearing: it forces the agent to surface its example
sourcing for review before committing to the wiring, which is where a rushed
5-minute pass is most likely to quietly slip in fabricated data.

## Known limits (disclosed, not hidden)

- `Choice` only — no derive front end yet for `Score`/`Noul` primitives that
  `modelfold::auto::AutoUnit::decide_state` already supports.
- No `Policy::act(x).review(y)` float-threshold API — `ConsensusVerdict` is a
  fixed three-way discrete verdict by design (see `verdict/src/lib.rs`'s own
  module doc for why a float threshold over it would be decoration).
- Distillation quality is bounded by how many real, distinct examples exist
  per class right now, in this repo, today. A thin class (2–3 examples) will
  distill and decide, but the confidence gate has less to calibrate against
  — this shows up as a higher `Review`/`Escalate` rate, not a silent wrong
  answer, because the engine fails closed by design.
- `webfold/src/fetch.rs`'s `NativeFetcher` floors every request timeout at
  30s regardless of what `FetchOptions.timeout_ms` actually asks for
  (`options.timeout_ms.max(30_000)`, line ~255). Not a `verdict` bug, but if
  you wire verdict around a webfold fetch and your own outer timeout is
  <=30s, you will race webfold's floor and see a false hang — give it more
  time, not a workaround.
- **`vocalize-rs` could not be built at all in this session's sandbox**,
  with or without the new `verdict` feature — confirmed by running a plain
  default-feature `cargo check` with none of this session's changes active,
  which failed identically. Two separate, pre-existing, unrelated causes,
  both confirmed by direct evidence, neither caused by the `verdict`
  integration: (1) offline builds fail with `no matching package named
  cudarc found` — `cudarc` (an existing optional GPU dependency, pinned in
  the committed `Cargo.lock` with a real checksum) has no local crates.io
  index cache entry in this sandbox; (2) online builds fail resolving
  `sangsec`'s git dependency on `https://github.com/Ptyktos/tim` — that
  repository does not exist (name collision with this repo's own local
  `tim/`, unrelated) — pulled in transitively via `bedrock` -> `memoryfold`
  -> `sangsec`, even though `bedrock` is optional and outside the new
  `verdict` feature entirely. `vocalize-rs/src/voice_intent.rs` and
  `vocalize-rs/examples/voice_intent_demo.rs` are written to the same
  pattern already proven live in the webfold and orca examples, but treat
  them as unverified until someone with a working `vocalize-rs` build
  environment actually compiles and runs them.
