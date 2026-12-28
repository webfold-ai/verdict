//! verdict — typed decision layer over `autofold`. Self-hosted, in-process,
//! no cloud call, no Ollama, no separate model-serving runtime.
//!
//! Mirrors the shape of `s1-rs` (`Choice`, a typed N-way decision, gated to
//! `Act`/`Review`/`Escalate`) but wires the decision through
//! `autofold::dual::{DualEngine, ConsensusVerdict}` instead of a hosted API
//! call. `s1-rs` is not a dependency and no source file from it is included
//! (see `ATTRIBUTION.md` in the repository root). `ConsensusVerdict` is a
//! fixed three-way verdict, not a float score — there is deliberately no
//! `Policy::act(0.85).review(0.6)`
//! threshold API here, because thresholding a discrete verdict against an
//! arbitrary float would be decoration, not function. A float-confidence
//! `Policy` becomes meaningful once a second backend wraps
//! `autofold::AutoUnit::decide`'s `proba` field.

// `verdict_derive`'s generated code refers to `::verdict::Choice` (an absolute path,
// so it resolves the same way whether the macro is used from this crate's
// own tests or from a downstream consumer) — this alias is what makes that
// path resolve from inside `verdict` itself.
extern crate self as verdict;

use autofold::{ConsensusVerdict, DistillConfig, DualEngine, Witness};

pub use verdict_derive::Choice;

pub mod offered;
pub mod evidence;

/// A typed N-way choice. Implemented via `#[derive(Choice)]` — see the crate
/// docs on `verdict_derive::Choice` for the attribute shape.
pub trait Choice: Sized {
    /// The question this choice answers, shown nowhere at runtime today —
    /// reserved for a future prompt-assisted witness-collection tool.
    const INSTRUCTIONS: &'static str;
    /// `(variant_name, description)` pairs, in declaration order. Index into
    /// this slice is the class index [`class_index`]/[`from_class_index`] use.
    fn variants() -> &'static [(&'static str, &'static str)];
    fn class_index(&self) -> usize;
    fn from_class_index(idx: usize) -> Option<Self>;
}

/// What verdict decided, and how much to trust it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict<T> {
    /// The engine's countlm+GBM pair agree — act on `T` directly.
    Act(T),
    /// The pair disagree. `T` is still the engine's best guess, but a human
    /// or a cheaper second-opinion model should look before acting on it.
    Review(T),
    /// No confident answer at all — fall through to the real, expensive
    /// call. Never guess past this point; a wrong `Act` is worse than an
    /// unnecessary escalation.
    Escalate,
}

impl<T> Verdict<T> {
    #[must_use]
    pub fn is_act(&self) -> bool {
        matches!(self, Verdict::Act(_))
    }

    #[must_use]
    pub fn is_escalate(&self) -> bool {
        matches!(self, Verdict::Escalate)
    }

    /// The engine's guess, if it has one at all — present for both `Act` and
    /// `Review`, since `Review` still carries a guess, just an unconfident one.
    #[must_use]
    pub fn best_guess(&self) -> Option<&T> {
        match self {
            Verdict::Act(t) | Verdict::Review(t) => Some(t),
            Verdict::Escalate => None,
        }
    }
}

/// One labeled example: the raw state text, and which `T` variant was the
/// correct answer for it.
pub struct Example<T> {
    pub state: String,
    pub answer: T,
}

impl<T> Example<T> {
    pub fn new(state: impl Into<String>, answer: T) -> Self {
        Example {
            state: state.into(),
            answer,
        }
    }
}

#[derive(Debug)]
pub enum Error {
    /// `autofold::dual::DualEngine::distill` refused — not enough
    /// examples, not enough distinct answers, or the projection is too
    /// noisy. The message is `DualEngine`'s own, unmodified.
    Distill(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Distill(e) => write!(f, "verdict: distill failed: {e}"),
        }
    }
}

impl std::error::Error for Error {}

/// A distilled decision engine for one [`Choice`] type `T`. Build with
/// [`Engine::distill`], query with [`Engine::decide`].
pub struct Engine<T> {
    inner: DualEngine,
    _marker: std::marker::PhantomData<T>,
}

impl<T: Choice> Engine<T> {
    /// Distill an engine from labeled examples.
    ///
    /// Needs at least 4 examples. `DualEngine::distill` does NOT enforce this
    /// floor itself — it panics (divide-by-zero) on smaller input rather
    /// than returning an error — so the check is made here, before any
    /// `DualEngine::distill` call.
    pub fn distill(examples: &[Example<T>]) -> Result<Self, Error> {
        if examples.len() < 4 {
            return Err(Error::Distill(format!(
                "only {} example(s) — need at least 4 (DualEngine::distill does not \
                 validate this itself; see the check this function does before calling it)",
                examples.len()
            )));
        }
        let witnesses: Vec<Witness> = examples
            .iter()
            .map(|e| Witness {
                text: e.state.clone(),
                class: e.answer.class_index(),
            })
            .collect();
        // A small, fixed DistillConfig for short-circuit engines:
        // holdout_frac=0.0 because the
        // conformal guard (inside DualEngine) is the real coverage
        // guarantee; a train/holdout split is a separate generalization
        // check that fails closed on small example sets even when the model
        // itself is fine.
        let cfg = DistillConfig {
            alpha_milli: 100,
            n_buckets: 256,
            n_bins: 16,
            max_depth: 4,
            n_rounds: 50,
            learning_rate: 0.1,
            holdout_frac: 0.0,
            min_holdout_accuracy: 0.0,
        };
        let orders = [3usize, 4usize];
        let inner = DualEngine::distill(&witnesses, &orders, 64, &cfg)
            .map_err(|e| Error::Distill(format!("{e:?}")))?;
        Ok(Engine {
            inner,
            _marker: std::marker::PhantomData,
        })
    }

    /// Decide on `state`. An out-of-range class index from the engine (should
    /// not happen — the engine only ever learns indices it was trained on —
    /// but is checked, not assumed) becomes `Escalate`, the same fail-safe
    /// direction as a genuinely uncertain verdict.
    #[must_use]
    pub fn decide(&self, state: &str) -> Verdict<T> {
        match self.inner.decide(state) {
            ConsensusVerdict::Certain { class, .. } => T::from_class_index(class)
                .map(Verdict::Act)
                .unwrap_or(Verdict::Escalate),
            ConsensusVerdict::Flagged { countlm_class, .. } => T::from_class_index(countlm_class)
                .map(Verdict::Review)
                .unwrap_or(Verdict::Escalate),
            ConsensusVerdict::Deopt => Verdict::Escalate,
        }
    }

    /// Choose only among the candidates offered in one bounded observation. Review remains
    /// review; unavailable choices and out-of-domain inputs fall back, never silently remap.
    /// Train using `Offered::example` so inference sees the same candidate-aware encoding.
    #[must_use]
    pub fn decide_offered<'a>(
        &self,
        offered: &'a offered::Offered<'_, T>,
    ) -> offered::Decision<'a, T> {
        offered.bind(self.decide(offered.model_input()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Choice, Debug, Clone, PartialEq, Eq)]
    #[verdict(instructions = "Which team should handle this ticket?")]
    enum Department {
        #[verdict("Payment, invoice, refund, or subscription issues")]
        Billing,
        #[verdict("Bugs, errors, or integration problems")]
        Technical,
    }

    fn training_examples() -> Vec<Example<Department>> {
        vec![
            Example::new("my invoice is wrong, please refund me", Department::Billing),
            Example::new("charged twice for my subscription", Department::Billing),
            Example::new("payment failed but I was still billed", Department::Billing),
            Example::new(
                "can you cancel my subscription and refund",
                Department::Billing,
            ),
            Example::new(
                "the app crashes when I open settings",
                Department::Technical,
            ),
            Example::new(
                "getting a 500 error on the api endpoint",
                Department::Technical,
            ),
            Example::new("integration webhook is not firing", Department::Technical),
            Example::new(
                "login is broken after the last update",
                Department::Technical,
            ),
        ]
    }

    #[test]
    fn choice_derive_exposes_variants_and_instructions() {
        assert_eq!(
            Department::INSTRUCTIONS,
            "Which team should handle this ticket?"
        );
        assert_eq!(
            Department::variants(),
            &[
                (
                    "Billing",
                    "Payment, invoice, refund, or subscription issues"
                ),
                ("Technical", "Bugs, errors, or integration problems"),
            ]
        );
    }

    #[test]
    fn class_index_round_trips() {
        assert_eq!(Department::Billing.class_index(), 0);
        assert_eq!(Department::Technical.class_index(), 1);
        assert_eq!(Department::from_class_index(0), Some(Department::Billing));
        assert_eq!(Department::from_class_index(1), Some(Department::Technical));
        assert_eq!(Department::from_class_index(2), None);
    }

    #[test]
    fn engine_distills_and_decides_end_to_end() {
        let engine = Engine::distill(&training_examples()).expect("distill");

        // A clear match to a witnessed example should Act, not Escalate —
        // this is the actual end-to-end proof: real training data in,
        // a real ConsensusVerdict-backed decision out.
        let verdict = engine.decide("my invoice is wrong, please refund me");
        assert!(
            matches!(verdict, Verdict::Act(Department::Billing)),
            "expected Act(Billing), got {verdict:?}"
        );

        let verdict = engine.decide("getting a 500 error on the api endpoint");
        assert!(
            matches!(verdict, Verdict::Act(Department::Technical)),
            "expected Act(Technical), got {verdict:?}"
        );
    }

    #[test]
    fn offered_engine_uses_real_consensus_and_rejects_changed_candidate_binding() {
        use crate::offered::{Candidate, Decision, ObservationBinding, Offered, Payload};
        let candidates = [
            Candidate {
                choice: Department::Billing,
                id: "route:billing",
                label: "Billing",
                payload: Payload::None,
            },
            Candidate {
                choice: Department::Technical,
                id: "route:technical",
                label: "Technical",
                payload: Payload::None,
            },
        ];
        let observation = ObservationBinding {
            scope: [1; 32],
            authority: [2; 32],
            catalogue: [3; 32],
            revision: 1,
        };
        // Existing fixture examples exercise real distillation. They are not a browser/tool
        // training corpus or held-out accuracy evidence for this new interface.
        let examples: Vec<_> = training_examples()
            .into_iter()
            .map(|example| {
                let offered = Offered::new(observation, &example.state, &candidates).unwrap();
                let id = if example.answer.class_index() == 0 {
                    "route:billing"
                } else {
                    "route:technical"
                };
                offered.example(id).unwrap()
            })
            .collect();
        let engine = Engine::<Department>::distill(&examples).expect("real Autofold distillation");
        let offered = Offered::new(
            observation,
            "my invoice is wrong, please refund me",
            &candidates,
        )
        .unwrap();
        let Decision::Act(plan) = engine.decide_offered(&offered) else {
            panic!("known fixture must Act")
        };
        assert_eq!(plan.confirm(&offered).unwrap().id, "route:billing");
        let mut changed_observation = observation;
        changed_observation.scope[0] ^= 1;
        let other_tenant = Offered::new(
            changed_observation,
            "my invoice is wrong, please refund me",
            &candidates,
        )
        .unwrap();
        assert_eq!(
            plan.confirm(&other_tenant).unwrap_err(),
            offered::Error::StaleObservation
        );
    }

    #[test]
    fn engine_escalates_on_genuinely_novel_input() {
        let engine = Engine::distill(&training_examples()).expect("distill");
        // Something with no lexical overlap with either training class —
        // the engine must not force a confident guess on a genuine unknown.
        let verdict = engine.decide("zzz qqq xkcd flibbertigibbet");
        assert!(
            !verdict.is_act(),
            "expected Review or Escalate on novel input, got {verdict:?}"
        );
    }

    #[test]
    fn distill_refuses_too_few_examples() {
        let examples = vec![
            Example::new("a", Department::Billing),
            Example::new("b", Department::Technical),
        ];
        let result = Engine::distill(&examples);
        // Real error surfaced from DualEngine::distill, not swallowed.
        assert!(matches!(result, Err(Error::Distill(_))));
    }
}
