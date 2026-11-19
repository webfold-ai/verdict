# verdict — tim

tim — typed decision layer over `modelfold::auto`. Self-hosted, no cloud.

## What it is

verdict wraps `modelfold::auto::DualEngine` in a typed decision layer. You
define an enum of answers with `#[derive(Choice)]`, distill an `Engine<T>` from
labeled text examples, and ask it to decide on new text. Everything runs
in-process: no cloud call, no Ollama, no separate model-serving runtime.

- **`Choice`** — a trait, implemented by `#[derive(Choice)]` (re-exported from
  `verdict-derive`). Each variant carries a `#[verdict("...")]` description and
  the enum carries `#[verdict(instructions = "...")]`. The derive provides
  `variants()`, `class_index()` and `from_class_index()`.
- **`Example<T>`** — one labeled example: `state: String` (the raw text) and
  `answer: T` (the correct variant). Built with `Example::new(state, answer)`.
- **`Engine<T>`** — `Engine::distill(&[Example<T>]) -> Result<Engine<T>, Error>`
  to train, and `engine.decide(&str) -> Verdict<T>` to query.
- **`Verdict<T>`** — `Act(T)`, `Review(T)` or `Escalate`. It maps
  `DualEngine`'s `ConsensusVerdict` (see `verdict/src/lib.rs`, `Engine::decide`):

  | `ConsensusVerdict` | `Verdict<T>` | Meaning |
  |---|---|---|
  | `Certain { class, .. }` | `Act(T)` | The two engines agree; act on `T`. |
  | `Flagged { countlm_class, .. }` | `Review(T)` | They disagree; `T` is the CountLM guess and should be checked before acting. |
  | `Deopt` | `Escalate` | No confident answer; fall through to the full, expensive call. |

  An out-of-range class index from the engine also becomes `Escalate`.
  `Verdict` has `is_act()`, `is_escalate()` and `best_guess()` helpers.

`Error` has one variant, `Error::Distill(String)`, which carries the message from
`DualEngine::distill`.

## Build

```sh
cargo build --release
```

This does not succeed on a machine that lacks the sibling checkouts, because
`verdict-companion` is a workspace member. The root `Cargo.toml` declares:

```toml
members = ["verdict", "verdict-derive", "verdict-companion"]
```

and `verdict-companion/Cargo.toml` declares these dependencies:

```toml
agent-loop = { path = "../../twn-group/agent-loop" }
conduit = { path = "../../conduit" }
telos-policy = { path = "../../twn-group/telos/telos-policy" }
apeiron = { git = "https://github.com/webfold-ai/apeiron", rev = "1c3d4a1da565cde409f6f3cb343086aa6853eb9c" }
```

The three `path` entries are resolved relative to `verdict-companion/` and must
exist there. The `apeiron` entry is a git dependency on a public GitHub repository
and needs no extra access. Cargo loads every
workspace member when it resolves, so the missing paths also break
`cargo build -p verdict` until they exist.

### Verified build recipe (verdict + verdict-derive)

Verified on 2026-10-30 against the real git dependencies (no stubs), with the
`verdict-companion` member left out of the workspace in a scratch copy
(`members = ["verdict", "verdict-derive"]`), the committed `Cargo.lock` removed
and regenerated, and `RUSTFLAGS="-D warnings"` as in `.github/workflows/ci.yml`:

```sh
export CARGO_NET_GIT_FETCH_WITH_CLI=true   # cargo's libgit2 cannot fetch a bare rev from GitHub
cargo check --workspace --all-targets      # ok
cargo build --all-targets                  # ok
cargo test --workspace                     # verdict: 5 passed, 0 failed; verdict-derive: 0 tests; 0 doc-tests
cargo clippy --workspace --all-targets -- -D warnings   # clean
cargo fmt --all -- --check                 # clean (after formatting examples/orca_triage.rs)
```

Two things in the dependency graph were not reachable from the verification
machine and were redirected with a private git `url.<new>.insteadOf` rewrite
(nothing committed): `github.com/Ptyktos/transcode` (read from
`github.com/webfold-ai/transcode`) and `github.com/Ptyktos/apeiron.git`
(a crate that `hashtrinity` pins by revision; read from the `hashtrinity`
repository). The committed `Cargo.lock` still pins `modelfold` d133c1a, whose
`hashtrinity` dependency points at the unreachable `gitlab.tas.twn.network`
host, so it has to be regenerated (`cargo update`) before it works anywhere
else; it was not regenerated in this repository because the lockfile also has
to cover `verdict-companion`, which cannot be resolved yet (see below).

`verdict-companion` was NOT built. `agent-loop` is not available (the
`github.com/Ptyktos/agent-loop` repository is not accessible with the
credentials used for the verification, and `conduit` pins it at
`59ea740bb8d9f468d34585c200e10aab2e4a013c`), and its manifest still uses
sibling `path` dependencies and the `gitlab.tas.twn.network` URL.

### What CI needs

`ci.yml` runs `cargo check/test/clippy --workspace`, which loads
`verdict-companion` and so fails until its dependencies resolve. Also, every
`Ptyktos/*` and `webfold-ai/*` dependency is private. CI therefore needs a
read-only token secret (for example `GH_DEPS_TOKEN`, a fine-grained personal
access token or GitHub App token created by the repository owner with
`Contents: read` on `webfold-ai/modelfold`,
`Ptyktos/guardfold`, `Ptyktos/transcode` (or its replacement) and the other
private repositories in the resolved graph), configured before the cargo step:

```yaml
- run: git config --global url."https://x-access-token:${{ secrets.GH_DEPS_TOKEN }}@github.com/".insteadOf "https://github.com/"
- run: cargo test --workspace
  env:
    CARGO_NET_GIT_FETCH_WITH_CLI: "true"
```

That secret does not exist yet; this repository does not contain one.

The `verdict` crate itself depends on `verdict-derive` (in this repo) and on
`modelfold` from `https://github.com/webfold-ai/modelfold`.

## Use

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

The example mirrors `engine_distills_and_decides_end_to_end` in
`verdict/src/lib.rs`. It is checked against the signatures in that file, not
compiled in this repo.

`Engine::distill` uses a fixed configuration; nothing is tunable from the
outside:

- It builds the `DualEngine` with n-gram orders `[3, 4]` and `k = 64`, and
  `DistillConfig` with `holdout_frac: 0.0`.
- It needs **at least 4 examples**. Fewer returns `Error::Distill`. Other
  refusals from `DualEngine::distill`, such as too few distinct answers or a
  projection that is too noisy, also come back as `Error::Distill`.
- An engine is built in memory only. There is **no saved model**: no
  serialization, no load/save, so it is retrained each time the process starts.
- It reports **no holdout accuracy**. The holdout split is disabled, and the
  API exposes no accuracy figure.

## See also

- [`webfold-ai/modelfold`](https://github.com/webfold-ai/modelfold) — the
  classifier tim wraps
- [`Ptyktos/sangsec`](https://github.com/Ptyktos/sangsec) — emits a
  signed `AuthorizerVerdict` for each tim call

## License

SPDX: `Apache-2.0`. Ptyktos substrate.

<!-- webfold-release:start -->
## What this is

**Verdict** is the evaluation plane: it scores folds, checks the claims a run makes about itself, and records the evidence a reviewer needs to trust a number.

## Quick start

```bash
cargo test --release
```

## Status

Merged on `main`: evidence capture and claim checking for the published benchmark suite.

## Reproducing the published numbers

The MLCommons atlas, the fleet benchmark, and the pre-print's tables are reproduced by the
`webfold-ai/peregrine` package (private during the release window): one setup script, one test runner,
and a setup guide that names the dataset, the hardware tiers, and the expected values per tier.
Numbers quoted here are measured outputs of merged `main` commits, not projections.

## Upstream and attribution

Extracted from the **fold monorepo** (`modelfold::auto`, Ptyktos, Apache-2.0) — the
upstream authors are credited in `LICENSE`/`NOTICE`.

## Authors and attribution

- **Lucas 'Paperboy' Rose-Winters** — creator of `apeiron` and the machine-proof framework whose identities verdict checks; his work inspired and underpins this crate.
- **Clay Townsend** — co-author of the pre-print and of the evidence/claim methodology.
- **Clay Townsend** and **Liam Lloyd** — core of the pre-print and of the benchmark narrative.
- **Webfold AI** (Launceston, Tasmania, Australia) — platform integration, production services,
  release engineering, and the business framing.

## License

See `LICENSE` in this repository. Third-party datasets and models keep their own terms; the
reproduction guide names each one and where its licence applies.

## Part of

**Webfold AI** — an Australian AI lab based in Tasmania, Australia. <https://webfold.ai>
<!-- webfold-release:end -->

## Where the rest of the stack lives

This repository is one part of the Webfold stack. The parts you need are **not** here:

| what | where |
|---|---|
| **the evals** — one binary, 101 benchmarks, closed-form scoring, zero model calls in the judging path | [`webfold-ai/agent-evals`](https://github.com/webfold-ai/agent-evals) |
| **the gates** — the caretakers that refuse work (policy, provenance, scope) | [`Ptyktos/caretaker`](https://github.com/Ptyktos/caretaker) |
| **the store** — the substrate; new storage code belongs here | [`Ptyktos/sangdb`](https://github.com/Ptyktos/sangdb), [`webfold-ai/iotadb`](https://github.com/webfold-ai/iotadb) |
| **the training** — the distributed fleet and the Gram/RidgeFold shards | [`webfold-ai/webtrainer`](https://github.com/webfold-ai/webtrainer) |
| **the models** — the model crates and the checkpoint format | [`webfold-ai/modelfold`](https://github.com/webfold-ai/modelfold), [`Ptyktos/seed-format`](https://github.com/Ptyktos/seed-format) |
| **the serving** — the engine, the gateway and the admission guard | [`webfold-ai/peregrine-ng`](https://github.com/webfold-ai/peregrine-ng), [`webfold-ai/ai-gateway`](https://github.com/webfold-ai/ai-gateway), [`webfold-ai/guardfold`](https://github.com/webfold-ai/guardfold) |
| **the statistics** — the monoid, the Gram, the significance tests | [`Ptyktos/statfold`](https://github.com/Ptyktos/statfold) |
| **the product** — the engine, the API and the console | [`webfold-ai/webfold`](https://github.com/webfold-ai/webfold), [`webfold-ai/webfold-saas-api`](https://github.com/webfold-ai/webfold-saas-api), [`Ptyktos/ptyktos-webgui`](https://github.com/Ptyktos/ptyktos-webgui) |
| **the agent** — the coding agent the harness adapters are written for | [`Ptyktos/ptyktos-coding-agent`](https://github.com/Ptyktos/ptyktos-coding-agent) |

**The evals are the gate.** A change is measured by `agent-evals` (or by the benchmark
harness in this repository), never by a private script:

```sh
git clone https://github.com/webfold-ai/agent-evals && cd agent-evals
cargo build --release
./target/release/agent_evals list                    # every benchmark it knows
./target/release/agent_evals run <bench> --dataset=<file>.jsonl
```

If a benchmark you need does not exist there, add it there — not in a scratch
directory next to the code.
