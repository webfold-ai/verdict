# Security policy

`verdict` is a typed decision layer over `autofold`. It defines an enum
of answers with `#[derive(Choice)]`, distills an `Engine<T>` from labelled text
examples, and decides in-process — no cloud call, no separate model server.

## Threat model

The decision path is local and offline, so the threats are about the inputs and
the build rather than the transport:

1. **Adversarial input aimed at the decision.** `verdict` inherits its
   admission behaviour from `autofold`'s split-conformal guard, whose
   semantics are documented in `guardfold`
   (https://github.com/webfold-ai/guardfold). Do not disable the guard to make
   an example pass; the guard is the reason a decision is safe to act on.
2. **A tainted example set or candidate table.** An `Engine<T>` exists only in
   memory: this crate has no serialisation, no load and no save, so there is
   no engine artifact to tamper with. What crosses a trust boundary is the
   labelled example set an engine is distilled from, and the candidates
   offered to `Engine::decide_offered`. Distil from examples you control. A
   plan returned for offered candidates must be checked with `Plan::confirm`
   before anything acts on it, again after a writer has run.
3. **Label leakage producing confidently wrong answers.** The engine is only as
   good as its labelled examples; an engine distilled from contaminated labels
   will decide the wrong thing with full confidence. Keep the distillation set
   and the evaluation set disjoint.
4. **Derive-macro surface.** `verdict-derive` is a proc macro and therefore
   runs at compile time with your build's privileges. It is part of this
   repository, so review it here rather than assuming a published crate.

## Reporting a vulnerability

Contact: `security@webfold.ai`, or use GitHub private vulnerability reporting:
the **Security** tab of https://github.com/webfold-ai/verdict, then
**Report a vulnerability**. Please do not open a public issue for a suspected
vulnerability. If private reporting is not enabled on the repository, open a
public issue that says only that you have a security report and asks for a
private channel; do not include details in it.

For non-sensitive correctness bugs a public issue is fine.

In scope: code in this repository. Out of scope: vulnerabilities in
third-party dependencies, which belong to their maintainers; the audit below
tracks them.

## Support

This is a preview build with no support or response-time guarantee. Reports are handled on a best-effort basis.

## Dependency audit

`cargo audit --deny warnings` and `cargo deny check` run in CI against `.cargo/audit.toml` and `deny.toml` at the
workspace root (`supply-chain.yml`): on every pull request that changes a manifest or the lockfile, on every push
to `main` and once a day.

## Supported versions

Pre-1.0: only the latest `main` receives fixes.
