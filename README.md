# `verdict`

![verdict](assets/social-card.png)

> **Preview build.** Research code, not published to crates.io (`publish = false`), no stability, compatibility or support guarantee, results not peer reviewed.

> A typed decision layer over `autofold`. Self-hosted, in process.

`verdict` wraps `autofold::DualEngine` in a typed decision layer. You define an enum of answers with
`#[derive(Choice)]`, distil an `Engine<T>` from labelled text examples, and ask it to decide on new text.
Everything runs in the process: no cloud call, no Ollama, no separate model-serving runtime.

## The types

| Type | What it is |
|---|---|
| **`Choice`** | The trait a decision answers with, implemented by `#[derive(Choice)]` (re-exported from `verdict-derive`). Each variant carries a `#[verdict("...")]` description; the enum carries `#[verdict(instructions = "...")]`. The derive provides `variants()`, `class_index()` and `from_class_index()` |
| **`Example<T>`** | One labelled example: `state: String` (the raw text) and `answer: T`. Built with `Example::new(state, answer)` |
| **`Engine<T>`** | `Engine::distill(&[Example<T>]) -> Result<Engine<T>, Error>` to train; `engine.decide(&str) -> Verdict<T>` to query |
| **`Verdict<T>`** | `Act(T)`, `Review(T)` or `Escalate` — the mapping from the engine's `ConsensusVerdict` |

| `ConsensusVerdict` | `Verdict<T>` | Meaning |
|---|---|---|
| `Certain { class, .. }` | `Act(T)` | The two engines agree; act on `T` |
| `Flagged { countlm_class, .. }` | `Review(T)` | They disagree; `T` is the CountLM guess and should be checked before acting |
| `Deopt` | `Escalate` | No confident answer; fall through to the full, expensive call |

An out-of-range class index from the engine also becomes `Escalate`. `Verdict` has `is_act()`, `is_escalate()`
and `best_guess()` helpers. `Error` has one variant, `Error::Distill(String)`, which carries the message from
`DualEngine::distill`.

## Use it

```rust
use verdict::{Choice, Engine, Example, Verdict};

#[derive(Choice, Debug, Clone, PartialEq, Eq)]
#[verdict(instructions = "Which team should handle this ticket?")]
enum Department {
    #[verdict("Payment, invoice, refund, or subscription issues")]
    Billing,
    #[verdict("Bugs, errors, or integration problems")]
    Technical,
}

fn main() -> Result<(), verdict::Error> {
    let examples = vec![
        Example::new("my invoice is wrong, please refund me", Department::Billing),
        Example::new("charged twice for my subscription", Department::Billing),
        Example::new("payment failed but I was still billed", Department::Billing),
        Example::new("can you cancel my subscription and refund", Department::Billing),
        Example::new("the app crashes when I open settings", Department::Technical),
        Example::new("getting a 500 error on the api endpoint", Department::Technical),
        Example::new("integration webhook is not firing", Department::Technical),
        Example::new("login is broken after the last update", Department::Technical),
    ];
    let engine = Engine::distill(&examples)?;

    match engine.decide("my invoice is wrong, please refund me") {
        Verdict::Act(team) => println!("route to {team:?}"),
        Verdict::Review(guess) => println!("check first, best guess {guess:?}"),
        Verdict::Escalate => println!("escalate to the full model"),
    }
    Ok(())
}
```

This mirrors `engine_distills_and_decides_end_to_end` in `verdict/src/lib.rs` and uses the same calls.

The triage example (the enum with its instruction and descriptions) is taken from the `s1-rs` README (MIT OR
Apache-2.0); see [`ATTRIBUTION.md`](./ATTRIBUTION.md).

## What the distil does, exactly

`Engine::distill` uses a fixed configuration; nothing is tunable from the outside:

- it builds the `DualEngine` with n-gram orders `[3, 4]` and `k = 64`, and `DistillConfig` with
  `holdout_frac: 0.0`;
- it needs **at least 4 examples** — fewer returns `Error::Distill`. Other refusals from `DualEngine::distill`
  (too few distinct answers, a projection that is too noisy) also come back as `Error::Distill`;
- an engine is built **in memory only**. There is no saved model: no serialisation, no load/save, so it is
  re-distilled each time the process starts;
- it reports **no holdout accuracy**. The holdout split is disabled and the API exposes no accuracy figure.

## What this crate does not do

- It does not call a model, and it does not serve one. It is a classifier over text, in process.
- It does not persist an engine. If you need the engine to survive a restart, distil it again.
- It does not report accuracy; no accuracy figure is claimed anywhere in this repository.

## Build and test

```sh
git clone https://github.com/webfold-ai/verdict.git
cd verdict
cargo build --release
cargo test --workspace
```

The workspace holds the two crates `verdict` and `verdict-derive` (neither is published to crates.io).

The crates depend on git dependencies hosted under `webfold-ai` (`autofold` and its graph:
`guardfold`, `boostfold` (in-tree in autofold), `apeiron`, `wirefold`), all public repositories.

```sh
CARGO_NET_GIT_FETCH_WITH_CLI=true cargo test --workspace
```

`CARGO_NET_GIT_FETCH_WITH_CLI=true` matters: cargo's built-in git client cannot fetch a bare revision from
GitHub, and this graph pins bare revisions.

## State

- The CI workflow runs `cargo check --workspace --all-targets`, `cargo test --workspace --lib`,
  `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`. A second workflow runs
  `cargo audit --deny warnings` and `cargo deny check` on pull requests that change a manifest or the lockfile, on
  every push to `main` and once a day.
- There is **no published accuracy measurement** for this crate. The README states none, because none has been
  taken on held-out data with a named baseline, so none is claimed.

## See also

- [`webfold-ai/autofold`](https://github.com/webfold-ai/autofold) — the engine this layer wraps.
- [`webfold-ai/talon`](https://github.com/webfold-ai/talon) — the signed authorization verdict that pairs with a
  decision.
- [`VERDICT-QUICKSTART.md`](./VERDICT-QUICKSTART.md) — the short operational path.

## License, security, contributing

[Apache-2.0](./LICENSE) · [`NOTICE`](./NOTICE) · [`ATTRIBUTION.md`](./ATTRIBUTION.md) · [`THIRD-PARTY-LICENSES.md`](./THIRD-PARTY-LICENSES.md) · [`SECURITY.md`](./SECURITY.md) · [`CONTRIBUTING.md`](./CONTRIBUTING.md)


## Source-bound multimodal evidence

The `evidence` module constructs typed states for exact UTF-8 byte ranges,
qualified extracted document text, bounded RGBA8 pixel observations, and
scheduled temporal frame samples. These are physical or parser observations,
not a vision model or proof of the source-to-raster decoding relationship.
The authoritative caller supplies the original asset digest and qualified
producer identity; the adapter independently hashes supplied pixels/text and
binds explicit geometry/timestamps. Wirefold ContentId is the same canonical
prefix of Apeiron's SHA-256, not an alternative hash or authorization.

Use `Offered::new_evidence` with the task's required evidence type. Mismatched
or unsupported evidence refuses before inference; use the existing bounded
fallback. SemanticVision is intentionally unsupported until an actual
qualified vision model/grounding adapter exists. A missing video sample,
duplicate or reordered timestamp, unbounded raster, unqualified/coarse
document geometry, or unsupported VLM/external text cannot become a decision
state. Alpha-aware pixel and frame-change counts are measurements, not object
or motion labels. Repeated frame bytes retain their scheduled timestamp;
unsampled intervals remain unobserved.

The evidence identity is bound separately in the existing offered-plan
confirmation, so source changes invalidate a stale plan even when measured
features are identical. Digests are not learned model text. The existing
scope/authority/catalogue/revision, candidate limits, permissions, exact
schema and executor checks still apply; a successful classifier is a plan,
not permission to act.

See `fixtures/native-producers` for a reproducible native Framefold and
Superdocuments fixture. Superdocuments current graph geometry contains
coarse fallback boxes, so merely populated bounding boxes and source labels
are not sufficient for qualifying exact extracted spans.
