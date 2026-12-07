# Third-party dependency licences

This table lists every package in the committed `Cargo.lock` (34 packages: the 2 crates of this workspace and 32
dependencies), with the licence each package declares in its `Cargo.toml` and where it comes from.

Produced on the build box (cargo 1.96.0) on 2026-12-08 from the committed lockfile with:

```sh
cargo metadata --locked --format-version 1
cargo tree --locked --workspace --target all -e normal,build,dev --prefix none --format '{p}|{l}'
```

`--locked` makes cargo fail if `Cargo.lock` and the manifests disagree, so the table and the lockfile cannot drift
apart silently. The licence and source of each package were read from the first command's output and joined to the
lockfile package by package (34 of 34, none missing); the second command prints the same facts as a tree. To
regenerate the table, run both and compare.

Every dependency is available under MIT, Apache-2.0, Unlicense, CC0-1.0, MIT-0 or Unicode-3.0 terms, or a
combination of them; there is no copyleft dependency. The git dependencies are public repositories of `webfold-ai`,
each pinned by revision in `Cargo.toml` and `Cargo.lock`.

| package | version | licence | source |
|---|---|---|---|
| aho-corasick | 1.1.5 | Unlicense OR MIT | crates.io |
| apeiron | 0.1.0 | Apache-2.0 | git https://github.com/webfold-ai/apeiron @ b101b156 |
| apeiron | 0.1.0 | Apache-2.0 | git https://github.com/webfold-ai/apeiron @ e8dab3e1 |
| arrayvec | 0.7.9 | MIT OR Apache-2.0 | crates.io |
| autofold | 0.1.0 | Apache-2.0 | git https://github.com/webfold-ai/autofold @ 9fe9e7e9 |
| blake3 | 1.8.8 | CC0-1.0 OR Apache-2.0 OR Apache-2.0 WITH LLVM-exception | crates.io |
| boostfold | 0.1.0 | Apache-2.0 | git https://github.com/webfold-ai/autofold @ 9fe9e7e9 |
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
| rayon | 1.12.0 | MIT OR Apache-2.0 | crates.io |
| rayon-core | 1.13.0 | MIT OR Apache-2.0 | crates.io |
| regex | 1.13.2 | MIT OR Apache-2.0 | crates.io |
| regex-automata | 0.4.19 | MIT OR Apache-2.0 | crates.io |
| regex-syntax | 0.8.12 | MIT OR Apache-2.0 | crates.io |
| rustversion | 1.0.23 | MIT OR Apache-2.0 | crates.io |
| shlex | 2.0.1 | MIT OR Apache-2.0 | crates.io |
| syn | 2.0.119 | MIT OR Apache-2.0 | crates.io |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | crates.io |
| verdict | 0.1.0 | Apache-2.0 | this workspace |
| verdict-derive | 0.1.0 | Apache-2.0 | this workspace |
| wirefold | 0.1.0 | Apache-2.0 | git https://github.com/webfold-ai/wirefold @ fdbad94b |
| wirefold_derive | 0.1.0 | Apache-2.0 | git https://github.com/webfold-ai/wirefold @ fdbad94b |

## Retained notices

Notices that travel with the code in this repository although their project is not a Cargo dependency.

### s1-rs (the design `verdict` follows; not a dependency)

Source: <https://github.com/AbdelStark/s1-rs>, commit `b9168979a9beaeb74878483ff2876958acb98b86`. Its `Cargo.toml`
declares `MIT OR Apache-2.0`. The text below is the repository's `LICENSE` file, reproduced as published.

```text
MIT License

Copyright (c) 2026 Abdel Bakhta

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```
