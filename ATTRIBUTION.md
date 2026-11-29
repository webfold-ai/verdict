# Attribution

Preview build. Priors, algorithms, lifted code and dependencies behind this repository (`verdict`,
`verdict-derive`, `verdict-companion`). Anything not verifiable from this repository alone is **UNVERIFIED**; it
is never assumed fine.

*Not legal advice. Lifted-code findings need counsel review.*

Method: source headers and comments searched for `ported / adapted / based on / derived from / copied /
vendored`; configuration files compared with their sibling repositories; no external repository was diffed.

## A. Lifted or adapted code

| what | where | source | licence | how much | permission | status |
|---|---|---|---|---|---|---|
| Tooling configuration: `deny.toml`, `.cargo/audit.toml`, `cliff.toml`, `release-plz.toml`, `.github/workflows/supply-chain.yml` | repo root | copied from a sibling in-house repository that describes itself as a "fork of pi-coding-agent (omp.sh)" (the original files named that project; names and sources lists have been rewritten here) | the sibling's licence and the upstream's licence are **UNVERIFIED** | configuration boilerplate, adapted; no product code | n/a | **UNVERIFIED**; low risk (tool config), confirm upstream licence of the sibling |

No lifted product code was found in `verdict/src`, `verdict-derive/src` or `verdict-companion/src`.

## B. Algorithms, formats and priors (reimplemented or used through a dependency)

| what | where | source | licence | how much |
|---|---|---|---|---|
| Reject-option / selective classification (act, review, escalate) | `verdict/src/lib.rs` | Chow (1970), "On optimum recognition error and reject tradeoff" | n/a | concept only; the decision itself comes from `modelfold::auto` (CountLM + a second engine agreeing or not) |
| GoRules JDM decision-table format, evaluated by the `zen-engine` crate | `verdict-companion/policies/tool-call-risk.jdm.json`, `src/risk_gate.rs` | GoRules Zen, https://github.com/gorules/zen | MIT (**UNVERIFIED**: licence of the exact version not read) | ruleset written here in the JDM format; engine used as a dependency |
| Cedar authorisation language | `verdict-companion` (via `telos-policy`) | AWS Cedar, https://github.com/cedar-policy/cedar | Apache-2.0 (**UNVERIFIED** for the exact version) | used through a dependency |
| Derive-macro pattern for fieldless enums | `verdict-derive` | standard `syn`/`quote` proc-macro practice | n/a | reimplemented |

## C. Dependencies

### `verdict` and `verdict-derive` (from `cargo metadata` on the committed `Cargo.lock`)

| crate | version | licence | source |
|---|---|---|---|
| apeiron | 0.1.0 | Apache-2.0 | git https://github.com/webfold-ai/apeiron |
| cast-cli-macro | 0.1.0 | Apache-2.0 | git https://github.com/webfold-ai/modelfold |
| crossbeam-deque | 0.8.8 | MIT OR Apache-2.0 | crates.io |
| crossbeam-epoch | 0.9.21 | MIT OR Apache-2.0 | crates.io |
| crossbeam-utils | 0.8.23 | MIT OR Apache-2.0 | crates.io |
| either | 1.19.0 | MIT OR Apache-2.0 | crates.io |
| guardfold | 0.1.0 | Apache-2.0 | git https://github.com/webfold-ai/guardfold |
| itoa | 1.0.19 | MIT OR Apache-2.0 | crates.io |
| libc | 0.2.191 | MIT OR Apache-2.0 | crates.io |
| memchr | 2.8.3 | Unlicense OR MIT | crates.io |
| modelfold | 0.1.0 | Apache-2.0 | git https://github.com/webfold-ai/modelfold |
| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 | crates.io |
| quote | 1.0.47 | MIT OR Apache-2.0 | crates.io |
| rayon | 1.12.0 | MIT OR Apache-2.0 | crates.io |
| rayon-core | 1.13.0 | MIT OR Apache-2.0 | crates.io |
| serde | 1.0.229 | MIT OR Apache-2.0 | crates.io |
| serde_core | 1.0.229 | MIT OR Apache-2.0 | crates.io |
| serde_derive | 1.0.229 | MIT OR Apache-2.0 | crates.io |
| serde_json | 1.0.154 | MIT OR Apache-2.0 | crates.io |
| syn | 2.0.119 | MIT OR Apache-2.0 | crates.io |
| syn | 3.0.10 | MIT OR Apache-2.0 | crates.io |
| transcode | 0.2.0 | UNKNOWN | git https://github.com/webfold-ai/transcode |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | crates.io |
| verdict | 0.1.0 | Apache-2.0 | path |
| verdict-derive | 0.1.0 | Apache-2.0 | path |
| wirefold | 0.1.0 | Apache-2.0 | git https://github.com/webfold-ai/wirefold |
| wirefold_derive | 0.1.0 | Apache-2.0 | git https://github.com/webfold-ai/wirefold |
| zmij | 1.0.23 | MIT | crates.io |

Flags: `transcode` (git, `webfold-ai/transcode`) declares **no `license` field** in its `Cargo.toml` (the repository
has a `LICENSE` file; its text was not read) — **UNKNOWN**, owner to confirm. No copyleft found.

### `verdict-companion` (own workspace root; 550 packages in its `Cargo.lock`)

See [verdict-companion/THIRD-PARTY.md](verdict-companion/THIRD-PARTY.md): 380 of 533 registry crates resolved, 153 still **UNVERIFIED** (the licence lookup was rate-limited). `smartstring` is MPL-2.0+ (weak copyleft, flagged).

### Git dependencies and their visibility (at the time of this audit)

`modelfold` (private), `guardfold` (private), `telos` (private, **not** among the repositories audited here),
`apeiron`, `wirefold`, `transcode` (public). `verdict-companion/Cargo.lock` also records two sources under the
`Ptyktos` GitHub organisation (`relayfold`, `transport`); they must be re-pinned to the `webfold-ai` locations
before an outsider build is reliable.

## D. Relicensing

`Cargo.toml` was `MIT OR Apache-2.0` and was changed to `Apache-2.0` only on 2026-11-07. Whether every
contributor consented is **UNVERIFIED** (owner action). `LICENSE` has no copyright holder line; `NOTICE` carries
a placeholder the owner must confirm.
