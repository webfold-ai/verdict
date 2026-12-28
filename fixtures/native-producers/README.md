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

## Controlled semantic orientation/direction replay

`semantic_orientation_replay.rs` is a reconstructed research fixture, not a
production vision model. Source-scene labels are generated independently of
inference from benign procedural Framefold scenes; inference receives only
raw RGBA, the explicit ROI/schedule, and authorized source identity. Four
orientation identities and four sampled temporal directions are tested.
No natural-image corpus, user media, learned checkpoint or model output is
distributed. Generic SemanticVision remains unsupported in Verdict.

To reproduce, use a standalone crate named `vision-semantic-replay` version
`0.1.0`, edition 2021, with Verdict and Framefold local checkout path
dependencies (Framefold default features disabled) at these exact commits:

- Verdict: 20e4efaee935717254f256c08b13d7f04459224f
- Framefold: ebeb5bd7fe08d6d75cdca652b81cc9157733f465
- Apeiron: git tag v0.2.0 (e98d525f3cbe10f8a2a93bf21af235bfc750235e),
  same dependency source already used by Verdict.

Use `semantic_orientation_replay.rs` as src/main.rs and
`semantic_replay.Cargo.lock` as Cargo.lock. Fetch the exact declared build
dependencies if absent, then `cargo build --locked --offline --release`.
Run the resulting binary on one CPU. It refuses to proceed to held2 if any
of the earlier frozen model identifiers diverges.

The original v1 held split was rejected (image23/24 correct, one known
refusal and one false unknown acceptance; video8 correct/4 wrong/12 refuse).
The subsequent independent held2 used distinct palettes/rounded appearances,
calibration-only circle/diagonal negatives, and held cross/blank/ring
controls; no held-tuning. Results from the pre-reset v2/v3 execution were
retained in the execution receipt. A cloud rollback erased its local source.
This is a reconstructed implementation from retained command source, not
claimed byte-identical to that lost file. The repeated execution matched all
four frozen model content identities before holdout, exact packed image
identity and all five held results, plus 144 held and fit/cal parity cases.

| Controlled held2 task | Correct / known | Wrong | Known refused | Unknown refused / controls |
|---|---:|---:|---:|---:|
| Image current global evidence | 2 / 24 | 6 | 16 | 11 / 18 |
| Image two-view packed latent | 19 / 24 | 0 | 5 | 18 / 18 |
| Video current global evidence | 0 / 24 | 0 | 24 | 6 / 6 |
| Video signed packed latent | 22 / 24 | 0 | 2 | 6 / 6 |
| Video deterministic direction | 24 / 24 | 0 | 0 | 6 / 6 |

The exact packed image centroid storage is 2,064 bytes (down from 8,208),
temporal 48 bytes (down from 144), excluding code/allocator overhead.
Hyperbolic lanes retain both observed positions, parabolic carries signed
displacement, elliptic norm is used for magnitude consistency. Model digests
are separate from original frame identity and not model input; guesses bind
the actual evidence/readout identity. The deterministic directional reference
outperforms the learned video head in this limited task and should be preferred
for it. This is not evidence of generic video understanding or correctness
outside the controlled distribution.

Full evidence admission + bound readout, nine alternating single-CPU
repetitions, microseconds (source digest already supplied by authorized store):

| Path | Original measured v3 run 1 | Original measured v3 run 2 | Recovered exact-behavior replay |
|---|---:|---:|---:|
| Image baseline | 150.622 | 135.545 | 129.755 |
| Image packed latent | 148.919 | 141.246 | 137.903 |
| Video baseline | 458.384 | 410.620 | 413.295 |
| Video packed latent | 440.762 | 411.193 | 423.545 |
| Video deterministic reference | 468.684 | 398.539 | 422.311 |

Noise and small overhead prevent claiming a strict speed victory; comparable
sub-millisecond full-path latency for this bounded scene size is evidenced.
The first v3 reference run used learned-model receipt identity in the
reference path; the second and recovered replay bind the reference's own
algorithm identity. No defaults, deployment, OCR CER or generic semantic
accuracy claim.

## Controlled semantic orientation/direction replay

Experimental synthetic fixture only; no runtime default or evidence authority change. Copy semantic_orientation_replay.rs as the standalone crate's src/main.rs. Use Verdict pinned 20e4efaee935717254f256c08b13d7f04459224f and Framefold ebeb5bd7fe08d6d75cdca652b81cc9157733f465 (default features disabled); Rust 1.97, locked release build, CPU 0. Reconstructed following local environment rollback, with frozen model IDs and aggregate counts asserted before timing; not claimed byte-identical to the lost file. No held-set threshold tuning after reconstruction.

The 96×96 procedural image scenes use 64×64 provided ROI, independently generated shape labels, disjoint fit/calibration/held palette, size, appearance; unknown held cross/blank/ring. Video contains three scheduled frames, four directions and stationary unknown. Inference gets pixels, ROI and schedule only. Actual Apeiron Cell separates hyperbolic feature channels, carried parabolic displacement and elliptic norm. This is not natural-image or open-vocabulary semantics. The deterministic video reference has a separate algorithm identity. Source evidence admission is included; authorized asset identity supplied before admission.

| Frozen second held set | Correct | Wrong | Refused | Unknown refused | Replayed median µs |
|---|---:|---:|---:|---:|---:|
| Image global | 2 | 6 | 16 | 11/18 | 129.755 |
| Image packed latent | 19 | 0 | 5 | 18/18 | 137.903 |
| Video global | 0 | 0 | 24 | 6/6 | 413.295 |
| Video latent | 22 | 0 | 2 | 6/6 | 423.545 |
| Video deterministic | 24 | 0 | 0 | 6/6 | 422.311 |

Nine alternating pinned-CPU repeats. Packed image readout/center parity exact over 144 fit/calibration/held cases; prototype storage 8208→2064 bytes, temporal 144→48. All five frozen model identities matched. Original repeated median timings were image global/latent 150.622/148.919 and 135.545/141.246; video global/latent/reference 458.384/440.762/468.684 and 410.620/411.193/398.539. Differences vary by run. No unconditional speed win; deterministic direction is preferable on this narrowly defined video task. SemanticVision remains refused. No deployment, model weights, paid inference or human/natural-media quality claim.
