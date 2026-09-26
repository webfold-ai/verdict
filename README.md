# verdict — tim

tim — typed decision layer over `modelfold::auto`. Self-hosted, no cloud.

## What it is

tim wraps `modelfold::auto` with a typed predicate layer so Ptyktos
applications can ask "is this assertion true?" without re-implementing the
classifier each time. Two primitives:

- **`Choice<A>`** — a typed enumeration (a discriminated union) the
  classifier can return. Each variant carries a confidence score.
- **`Engine`** — runs `modelfold::auto` against a `Choice<A>`, returning
  `Result<A, Error>` with a typed verdict.

The shape is intentionally minimal: anything that needs more flexibility
should compose tim with Ptyktos's other crates (sangsec for the verdict
record, telos for the policy gate that allows the choice).

## Build

```sh
cargo build --release
```

## Use

```rust
use verdict::{Choice, Engine};

let engine = Engine::new(verdict::VerdictConfig::default())?;
let choice: Choice<MyEnum> = engine.classify("input", &MyEnum::VARIANTS)?;
match choice {
    Choice::Confident(inner) => /* go */,
    Choice::Unsure =>       /* ask user */,
    Choice::Abstain =>       /* don't */,
}
```

## See also

- [`Ptyktos/modelfold`](https://github.com/Ptyktos/modelfold) — the
  classifier tim wraps
- [`Ptyktos/sangsec`](https://github.com/Ptyktos/sangsec) — emits a
  signed `AuthorizerVerdict` for each tim call

## License

SPDX: `MIT OR Apache-2.0`. Ptyktos substrate.
