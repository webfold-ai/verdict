# Attribution

Preview build. Priors, algorithms and dependencies behind this repository (`verdict` and `verdict-derive`; the
`verdict-companion` directory is a separate workspace with its own dependency set and is not covered here).

Method: source headers and comments searched for `ported / adapted / based on / derived from / copied /
vendored`; dependency table generated from the committed `Cargo.lock` with `cargo tree --locked -p verdict -e normal,build,dev --prefix none --format '{p}|{l}'`.

## A. Lifted or adapted code

None. No third-party source files are included in `verdict/src` or `verdict-derive/src`. The tool configuration
files (`deny.toml`, `cliff.toml`, `release-plz.toml`) contain tool settings only.

## B. Algorithms, formats and priors (reimplemented or used through a dependency)

| what | where | source | licence | how much |
|---|---|---|---|---|
| Reject-option / selective classification (act, review, escalate) | `verdict/src/lib.rs` | Chow (1970), "On optimum recognition error and reject tradeoff" | n/a | concept only; the decision itself comes from `autofold::DualEngine` (a count-based reader and a gradient-boosted model agreeing or not) |
| Split-conformal admission guard | through `autofold` (`guardfold`) | Angelopoulos and Bates, arXiv:2107.07511 | n/a | used through a dependency |
| Derive-macro pattern for fieldless enums | `verdict-derive` | standard `syn`/`quote` proc-macro practice | n/a | reimplemented |

## C. Dependencies

`verdict` and `verdict-derive`, from `cargo tree` on the committed `Cargo.lock`. Every dependency is a public
repository or crates.io; there is no copyleft dependency. `apeiron` appears at two revisions because `wirefold`
pins an older one.

| crate | version | licence | source |
|---|---|---|---|
| aho-corasick | 1.1.5 | Unlicense OR MIT | crates.io |
| apeiron | 0.1.0 | Apache-2.0 | git https://github.com/webfold-ai/apeiron @ b101b156 |
| apeiron | 0.1.0 | Apache-2.0 | git https://github.com/webfold-ai/apeiron @ e8dab3e1 |
| arrayvec | 0.7.9 | MIT OR Apache-2.0 | crates.io |
| autofold | 0.1.0 | Apache-2.0 | git https://github.com/webfold-ai/autofold @ f651f9da |
| blake3 | 1.8.8 | CC0-1.0 OR Apache-2.0 OR Apache-2.0 WITH LLVM-exception | crates.io |
| boostfold | 0.1.0 | Apache-2.0 | git https://github.com/webfold-ai/autofold @ f651f9da |
| cc | 1.12.0 | MIT OR Apache-2.0 | crates.io |
| cfg-if | 1.0.5 | MIT OR Apache-2.0 | crates.io |
| constant_time_eq | 0.6.2 | CC0-1.0 OR MIT-0 OR Apache-2.0 | crates.io |
| cpufeatures | 0.3.1 | MIT OR Apache-2.0 | crates.io |
| crossbeam-deque | 0.8.8 | MIT OR Apache-2.0 | crates.io |
| crossbeam-epoch | 0.9.21 | MIT OR Apache-2.0 | crates.io |
| crossbeam-utils | 0.8.23 | MIT OR Apache-2.0 | crates.io |
| either | 1.19.0 | MIT OR Apache-2.0 | crates.io |
| find-msvc-tools | 0.1.16 | MIT OR Apache-2.0 | crates.io |
| guardfold | 0.1.0 | Apache-2.0 | git https://github.com/webfold-ai/guardfold @ 1c40b98f |
| libc | 0.2.191 | MIT OR Apache-2.0 | crates.io |
| memchr | 2.8.3 | Unlicense OR MIT | crates.io |
| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 | crates.io |
| quote | 1.0.47 | MIT OR Apache-2.0 | crates.io |
| rayon-core | 1.13.0 | MIT OR Apache-2.0 | crates.io |
| rayon | 1.12.0 | MIT OR Apache-2.0 | crates.io |
| regex-automata | 0.4.19 | MIT OR Apache-2.0 | crates.io |
| regex-syntax | 0.8.12 | MIT OR Apache-2.0 | crates.io |
| regex | 1.13.2 | MIT OR Apache-2.0 | crates.io |
| rustversion | 1.0.23 | MIT OR Apache-2.0 | crates.io |
| shlex | 2.0.1 | MIT OR Apache-2.0 | crates.io |
| syn | 2.0.119 | MIT OR Apache-2.0 | crates.io |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | crates.io |
| verdict-derive | 0.1.0 | Apache-2.0 | this workspace |
| verdict | 0.1.0 | Apache-2.0 | this workspace |
| wirefold_derive | 0.1.0 | Apache-2.0 | git https://github.com/webfold-ai/wirefold @ fdbad94b |
| wirefold | 0.1.0 | Apache-2.0 | git https://github.com/webfold-ai/wirefold @ fdbad94b |

## D. Licence

`Cargo.toml` declares `Apache-2.0`; `LICENSE` holds the Apache License, Version 2.0.
