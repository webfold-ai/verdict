# Security policy

`verdict` is a typed decision layer over `modelfold::auto`. It defines an enum
of answers with `#[derive(Choice)]`, distills an `Engine<T>` from labelled text
examples, and decides in-process — no cloud call, no separate model server.

## Threat model

The decision path is local and offline, so the threats are about the inputs and
the artifacts rather than the transport:

1. **Adversarial input aimed at the decision.** `verdict` inherits its
   admission behaviour from `modelfold::auto`'s split-conformal guard, whose
   semantics are documented in `guardfold`
   (https://github.com/webfold-ai/guardfold). Do not disable the guard to make
   an example pass; the guard is the reason a decision is safe to act on.
2. **A tampered distilled artifact.** An `Engine<T>` is a serialised artifact.
   Treat it as code: load it from a source you trust, and pin its digest where
   the artifact crosses a trust boundary.
3. **Label leakage producing confidently wrong answers.** The engine is only as
   good as its labelled examples; an engine distilled from contaminated labels
   will decide the wrong thing with full confidence. Keep the distillation set
   and the evaluation set disjoint.
4. **Derive-macro surface.** `verdict-derive` is a proc macro and therefore
   runs at compile time with your build's privileges. It is part of this
   repository, so review it here rather than assuming a published crate.

## Reporting a vulnerability

Email **`security@ptyktos.com`**. For non-sensitive issues, open a public issue
at https://github.com/webfold-ai/verdict/issues.

## Response targets

| Severity | First response | Fix target |
|---|---|---|
| Critical (admit can be skipped, artifact RCE) | 24h | 7d |
| High (silent wrong decision, label leak) | 48h | 30d |
| Medium / Low | next release window | next release window |

These are internal targets, not contractual SLAs.

## Dependency audit

`cargo deny check` runs in CI against `deny.toml` at the workspace root.

## Supported versions

Pre-1.0: only the latest `main` receives fixes.
