# `verdict`

> A typed decision layer over `modelfold::auto`. Self-hosted, in process.

`verdict` wraps `modelfold::auto::DualEngine` in a typed decision layer. You define an enum of answers with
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

This mirrors `engine_distills_and_decides_end_to_end` in `verdict/src/lib.rs`, and the signatures are checked
against that file by the crate's tests.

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
- It does not report accuracy. If you need that number, measure it in `agent-evals`.

## Build and test

```sh
git clone https://github.com/webfold-ai/verdict.git
cd verdict
cargo build --release
cargo test --workspace
```

The workspace holds the two published crates, `verdict` and `verdict-derive`. `verdict-companion` is in the tree
but is **its own workspace**: it is integration glue for sibling checkouts that are not published (one of them
has no public repository at all), so its path dependencies cannot resolve for anyone who clones this repository.
While it was a member of this workspace, that broke resolution for every member — including the two crates
above. It is built separately, in an environment that has those siblings.

The crates depend on private repositories (`webfold-ai/modelfold` and its transitive graph), so a build needs
read access to them:

```sh
git config --global url."https://x-access-token:$TOKEN@github.com/".insteadOf "https://github.com/"
CARGO_NET_GIT_FETCH_WITH_CLI=true cargo test --workspace
```

`CARGO_NET_GIT_FETCH_WITH_CLI=true` matters: cargo's built-in git client cannot fetch a bare revision from
GitHub, and this graph pins bare revisions.

## State

- `verdict` and `verdict-derive` build, test and lint clean; the CI workflow runs `cargo fmt --check`,
  `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`.
- There is **no published accuracy measurement** for this crate. The README states none, because none has been
  taken on held-out data with a named baseline; the evals in `webfold-ai/agent-evals` are where such a number
  belongs.

## Part of the stack

This repository is one part of the Webfold AI stack. The parts you need are **not** here:

| what | where |
|---|---|
| **the evals** — one binary, closed-form scoring, no model calls in the judging path | [`webfold-ai/agent-evals`](https://github.com/webfold-ai/agent-evals) |
| **the gates** — the caretakers that refuse work (policy, provenance, scope) | [`webfold-ai/caretaker`](https://github.com/webfold-ai/caretaker) |
| **the store** — the substrate; new storage code belongs here | [`webfold-ai/iotadb`](https://github.com/webfold-ai/iotadb) |
| **the training** — the distributed fleet and the Gram/RidgeFold shards | [`webfold-ai/webtrainer`](https://github.com/webfold-ai/webtrainer) |
| **the models** — the model crates and the checkpoint format | [`webfold-ai/modelfold`](https://github.com/webfold-ai/modelfold), [`webfold-ai/seed-format`](https://github.com/webfold-ai/seed-format) |
| **the serving** — the engine, the gateway and the admission guard | [`webfold-ai/peregrine-ng`](https://github.com/webfold-ai/peregrine-ng), [`webfold-ai/ai-gateway`](https://github.com/webfold-ai/ai-gateway), [`webfold-ai/guardfold`](https://github.com/webfold-ai/guardfold) |
| **the statistics** — the monoid, the Gram, the significance tests | [`webfold-ai/statfold`](https://github.com/webfold-ai/statfold) |
| **the product** — the extraction engine | [`webfold-ai/webfold`](https://github.com/webfold-ai/webfold) |
| **the HTTP substrate** — the small crates the API is composed of | [`Ptyktos/servelet`](https://github.com/Ptyktos/servelet) |

**The evals are the gate.** A change is measured by `agent-evals` (or by the benchmark harness in this
repository), never by a private script:

```sh
git clone https://github.com/webfold-ai/agent-evals && cd agent-evals
cargo build --release
./target/release/agent_evals list                    # every benchmark it knows
./target/release/agent_evals run <bench> --dataset=<file>.jsonl
```

If a benchmark you need does not exist there, add it there — not in a scratch directory next to the code.

## See also

- [`webfold-ai/modelfold`](https://github.com/webfold-ai/modelfold) — the classifier this layer wraps.
- [`webfold-ai/talon`](https://github.com/webfold-ai/talon) — the signed authorization verdict that pairs with a
  decision.
- [`VERDICT-QUICKSTART.md`](./VERDICT-QUICKSTART.md) — the short operational path.

## License, security, contributing

[Apache-2.0](./LICENSE) · [`SECURITY.md`](./SECURITY.md)

## Part of

**Webfold AI** — an Australian AI lab based in Tasmania, Australia. <https://webfold.ai>

## The faces, and what each one is NOT

| face | it is | it is **not** |
|---|---|---|
| `Engine<T>::distill(&[Example<T>])` | the training step: fold the labelled examples into a read for a **typed** answer space `T` | not an optimisation loop. No epochs, no gradients, no learning rate; a second corpus is a second `distill` over the union |
| `Engine::<T>::decide(&str) -> Verdict<T>` | the decision: one pass over the input, one read | not a chat completion. It returns a *verdict*, not tokens |
| `Verdict<T>` | three-way: `act` (answer), `escalate` (I do not know), `best_guess` (the closest thing) | not a confidence float. `is_act`/`is_escalate`/`best_guess` are the API; a caller decides what "escalate" costs |
| `Example<T>::new(state, answer)` | one labelled state | not a prompt/completion pair with a loss attached; `T` is whatever your enum is |

**Where this sits in the stack**: `verdict` is the *decision* layer over `modelfold::auto`. It is not a
server (`ai-gateway` serves), not a router (`guardfold::switchyard` routes), and not an admission gate
(`guardfold::Guard` admits). If a task needs "should this go to a model at all", that is
`guardfold::Guard`; if it needs "which model", that is `guardfold::switchyard`; if it needs "what is the
answer, or tell me to escalate", it is this crate.
