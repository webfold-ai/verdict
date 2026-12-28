# Native decision evidence producer fixture

This is an explicit offline integration/benchmark harness, not a runtime
backend or a product model. The default Verdict library depends only on its
existing Apeiron/Wirefold/AutoFold closure.

Use a standalone temporary Rust crate with the checked-out Verdict package
as a path dependency; add Framefold and Superdocuments using their exact
public commits and default features disabled:

- Framefold: ebeb5bd7fe08d6d75cdca652b81cc9157733f465
- Superdocuments: f2a1edacc93bacee6268cf5a78aad412d4a98d08

Copy main.rs into the standalone crate. Run from the sibling checkout
arrangement (harness/ beside superdocuments/ and framefold/); the PDF fixture
is already in Superdocuments, not copied here. Use native cargo build/run
with a locked resolved dependency closure. No external media fetch or
network action occurs in the harness.

The synthetic Canvas scene measures an exact 30x40 opaque swatch and three
192x108 scheduled frames (one identical repeat, one 1200 changed RGBA pixels).
It also imports an explicitly constructed exact synthetic DocumentGraph span
and refuses unqualified geometry from the actual existing PDF graph.

The synthetic repeated-feature Engine smoke is separate. It does not
establish unseen-image generalization, OCR correctness, semantic vision,
video decoding or autonomous decisions.
