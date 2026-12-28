//! Candidate-bound decisions over the existing Autofold/Guardfold-backed Verdict engine.
//! This module does no I/O, text generation, schema validation, authorisation or execution.
//! A successful classifier choice is a plan, never permission to act.

use crate::{Choice, Example, Verdict};
use std::collections::BTreeSet;
use std::fmt::Write as _;

pub const MAX_CANDIDATES: usize = 64;
pub const MAX_STATE_BYTES: usize = 32 * 1024;
const MAX_LABEL_BYTES: usize = 512;
const MAX_ID_BYTES: usize = 256;
pub const MAX_PAYLOAD_BYTES: usize = 64 * 1024;

/// An index into one observation's candidate table, not a persistent tool/element identity.
/// The table is encoded into every training/inference input and a Plan binds its exact bytes.
/// This permits runtime catalogues without compiling discovered tool names into an enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Slot(u8);

impl Slot {
    pub fn new(index: usize) -> Option<Self> {
        (index < MAX_CANDIDATES).then_some(Self(index as u8))
    }
    pub fn index(self) -> usize {
        self.0 as usize
    }
}

impl Choice for Slot {
    const INSTRUCTIONS: &'static str =
        "Choose one of the explicitly offered snapshot-local candidates; never invent a target.";
    fn variants() -> &'static [(&'static str, &'static str)] {
        &SLOTS
    }
    fn class_index(&self) -> usize {
        self.index()
    }
    fn from_class_index(index: usize) -> Option<Self> {
        Self::new(index)
    }
}

const SLOTS: [(&str, &str); MAX_CANDIDATES] = [
    ("slot_0", "Candidate at observed index 0"),
    ("slot_1", "Candidate at observed index 1"),
    ("slot_2", "Candidate at observed index 2"),
    ("slot_3", "Candidate at observed index 3"),
    ("slot_4", "Candidate at observed index 4"),
    ("slot_5", "Candidate at observed index 5"),
    ("slot_6", "Candidate at observed index 6"),
    ("slot_7", "Candidate at observed index 7"),
    ("slot_8", "Candidate at observed index 8"),
    ("slot_9", "Candidate at observed index 9"),
    ("slot_10", "Candidate at observed index 10"),
    ("slot_11", "Candidate at observed index 11"),
    ("slot_12", "Candidate at observed index 12"),
    ("slot_13", "Candidate at observed index 13"),
    ("slot_14", "Candidate at observed index 14"),
    ("slot_15", "Candidate at observed index 15"),
    ("slot_16", "Candidate at observed index 16"),
    ("slot_17", "Candidate at observed index 17"),
    ("slot_18", "Candidate at observed index 18"),
    ("slot_19", "Candidate at observed index 19"),
    ("slot_20", "Candidate at observed index 20"),
    ("slot_21", "Candidate at observed index 21"),
    ("slot_22", "Candidate at observed index 22"),
    ("slot_23", "Candidate at observed index 23"),
    ("slot_24", "Candidate at observed index 24"),
    ("slot_25", "Candidate at observed index 25"),
    ("slot_26", "Candidate at observed index 26"),
    ("slot_27", "Candidate at observed index 27"),
    ("slot_28", "Candidate at observed index 28"),
    ("slot_29", "Candidate at observed index 29"),
    ("slot_30", "Candidate at observed index 30"),
    ("slot_31", "Candidate at observed index 31"),
    ("slot_32", "Candidate at observed index 32"),
    ("slot_33", "Candidate at observed index 33"),
    ("slot_34", "Candidate at observed index 34"),
    ("slot_35", "Candidate at observed index 35"),
    ("slot_36", "Candidate at observed index 36"),
    ("slot_37", "Candidate at observed index 37"),
    ("slot_38", "Candidate at observed index 38"),
    ("slot_39", "Candidate at observed index 39"),
    ("slot_40", "Candidate at observed index 40"),
    ("slot_41", "Candidate at observed index 41"),
    ("slot_42", "Candidate at observed index 42"),
    ("slot_43", "Candidate at observed index 43"),
    ("slot_44", "Candidate at observed index 44"),
    ("slot_45", "Candidate at observed index 45"),
    ("slot_46", "Candidate at observed index 46"),
    ("slot_47", "Candidate at observed index 47"),
    ("slot_48", "Candidate at observed index 48"),
    ("slot_49", "Candidate at observed index 49"),
    ("slot_50", "Candidate at observed index 50"),
    ("slot_51", "Candidate at observed index 51"),
    ("slot_52", "Candidate at observed index 52"),
    ("slot_53", "Candidate at observed index 53"),
    ("slot_54", "Candidate at observed index 54"),
    ("slot_55", "Candidate at observed index 55"),
    ("slot_56", "Candidate at observed index 56"),
    ("slot_57", "Candidate at observed index 57"),
    ("slot_58", "Candidate at observed index 58"),
    ("slot_59", "Candidate at observed index 59"),
    ("slot_60", "Candidate at observed index 60"),
    ("slot_61", "Candidate at observed index 61"),
    ("slot_62", "Candidate at observed index 62"),
    ("slot_63", "Candidate at observed index 63"),
];

/// Opaque identities supplied by the authoritative caller, not by a model or web page.
/// Digests are identities only: this module neither authenticates them nor grants authority.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObservationBinding {
    pub scope: [u8; 32],
    pub authority: [u8; 32],
    pub catalogue: [u8; 32],
    pub revision: u64,
}

/// The writer may fill this payload only. Target ids and operation choices are outside it.
/// JSON's schema identity must name the exact schema the caller validates before execution.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Payload<'a> {
    None,
    Text {
        max_bytes: usize,
    },
    Query {
        max_bytes: usize,
    },
    Json {
        schema_id: &'a str,
        max_bytes: usize,
    },
}

impl Payload<'_> {
    /// Only the byte/UTF-8 envelope. JSON parsing/schema checks, secret policy and permissions
    /// are still mandatory at the executor boundary; this does not approve the contents.
    pub fn check_bytes(self, bytes: &[u8]) -> Result<(), Error> {
        let max = match self {
            Self::None => 0,
            Self::Text { max_bytes } | Self::Query { max_bytes } | Self::Json { max_bytes, .. } => {
                max_bytes
            }
        };
        if bytes.len() > max || std::str::from_utf8(bytes).is_err() {
            Err(Error::InvalidPayload)
        } else {
            Ok(())
        }
    }
}

#[derive(Debug)]
pub struct Candidate<'a, T> {
    pub choice: T,
    /// Executor-owned opaque reference, never a model-written selector, URL or command.
    pub id: &'a str,
    /// Redacted descriptive text used as input to the decision model, not trusted instructions.
    pub label: &'a str,
    pub payload: Payload<'a>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Empty,
    TooManyCandidates,
    StateTooLarge,
    InvalidId,
    LabelTooLarge,
    InvalidClass,
    DuplicateClass,
    DuplicateId,
    InvalidPayload,
    UnknownCandidate,
    StaleObservation,
    UngroundedEvidence,
}

fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= MAX_ID_BYTES && !id.chars().any(char::is_control)
}

/// One immutable offered set. All candidate data is encoded with byte-length framing, including
/// the operation class and payload contract. Changing order/content changes the model input.
pub struct Offered<'a, T> {
    observation: ObservationBinding,
    candidates: &'a [Candidate<'a, T>],
    model_input: String,
    evidence_identity: Option<crate::evidence::Identity>,
}

impl<'a, T: Choice> Offered<'a, T> {
    pub fn new(
        observation: ObservationBinding,
        state: &str,
        candidates: &'a [Candidate<'a, T>],
    ) -> Result<Self, Error> {
        if candidates.is_empty() {
            return Err(Error::Empty);
        }
        if candidates.len() > MAX_CANDIDATES {
            return Err(Error::TooManyCandidates);
        }
        if state.len() > MAX_STATE_BYTES {
            return Err(Error::StateTooLarge);
        }
        let mut classes = BTreeSet::new();
        let mut ids = BTreeSet::new();
        let mut encoded = String::from("verdict-offered-v1\n");
        let _ = writeln!(encoded, "state:{}:{state}", state.len());
        for candidate in candidates {
            if !valid_id(candidate.id) {
                return Err(Error::InvalidId);
            }
            if candidate.label.len() > MAX_LABEL_BYTES {
                return Err(Error::LabelTooLarge);
            }
            let class = candidate.choice.class_index();
            if class >= T::variants().len() || T::from_class_index(class).is_none() {
                return Err(Error::InvalidClass);
            }
            if !classes.insert(class) {
                return Err(Error::DuplicateClass);
            }
            if !ids.insert(candidate.id) {
                return Err(Error::DuplicateId);
            }
            let (kind, limit, schema) = match candidate.payload {
                Payload::None => ("none", 0, ""),
                Payload::Text { max_bytes } => ("text", max_bytes, ""),
                Payload::Query { max_bytes } => ("query", max_bytes, ""),
                Payload::Json {
                    schema_id,
                    max_bytes,
                } => {
                    if !valid_id(schema_id) {
                        return Err(Error::InvalidPayload);
                    }
                    ("json", max_bytes, schema_id)
                }
            };
            if kind != "none" && (limit == 0 || limit > MAX_PAYLOAD_BYTES) {
                return Err(Error::InvalidPayload);
            }
            let _ = writeln!(
                encoded,
                "class:{class};id:{}:{};label:{}:{};payload:{kind}:{limit};schema:{}:{}",
                candidate.id.len(),
                candidate.id,
                candidate.label.len(),
                candidate.label,
                schema.len(),
                schema
            );
        }
        Ok(Self {
            observation,
            candidates,
            model_input: encoded,
            evidence_identity: None,
        })
    }

    /// Evidence-specific admission: the caller chooses the required observation type.
    pub fn new_evidence(
        observation: ObservationBinding,
        evidence: &crate::evidence::Evidence,
        requirement: crate::evidence::Requirement,
        candidates: &'a [Candidate<'a, T>],
    ) -> Result<Self, Error> {
        let state = evidence
            .state_for(requirement)
            .map_err(|_| Error::UngroundedEvidence)?;
        let mut offered = Self::new(observation, state, candidates)?;
        offered.evidence_identity = Some(evidence.identity());
        Ok(offered)
    }

    pub fn evidence_identity(&self) -> Option<crate::evidence::Identity> {
        self.evidence_identity
    }

    pub fn model_input(&self) -> &str {
        &self.model_input
    }
    pub fn observation(&self) -> ObservationBinding {
        self.observation
    }

    /// The trusted task verifier labels an actual offered id. This is a training record, not
    /// proof of correctness or permission to train from private/unreviewed page content.
    pub fn example(&self, id: &str) -> Result<Example<T>, Error>
    where
        T: Clone,
    {
        let candidate = self
            .candidates
            .iter()
            .find(|c| c.id == id)
            .ok_or(Error::UnknownCandidate)?;
        Ok(Example::new(
            self.model_input.clone(),
            candidate.choice.clone(),
        ))
    }

    pub(crate) fn bind<'s>(&'s self, verdict: Verdict<T>) -> Decision<'s, T> {
        let (review, choice) = match verdict {
            Verdict::Act(choice) => (false, choice),
            Verdict::Review(choice) => (true, choice),
            Verdict::Escalate => return Decision::Escalate,
        };
        let Some(candidate) = self
            .candidates
            .iter()
            .find(|c| c.choice.class_index() == choice.class_index())
        else {
            return Decision::Escalate;
        };
        if review {
            Decision::Review {
                candidate_id: candidate.id,
            }
        } else {
            Decision::Act(Plan {
                offered: self,
                candidate_id: candidate.id,
            })
        }
    }
}

/// Review carries a hint only, without a Plan. Both Review and Escalate must use the caller's
/// existing bounded fallback; neither becomes an automatic action or an unconditional DONE.
pub enum Decision<'a, T> {
    Act(Plan<'a, T>),
    Review { candidate_id: &'a str },
    Escalate,
}

pub struct Plan<'a, T> {
    offered: &'a Offered<'a, T>,
    candidate_id: &'a str,
}

impl<T: Choice> Plan<'_, T> {
    pub fn evidence_identity(&self) -> Option<crate::evidence::Identity> {
        self.offered.evidence_identity
    }

    pub fn candidate_id(&self) -> &str {
        self.candidate_id
    }

    pub fn observation(&self) -> ObservationBinding {
        self.offered.observation
    }

    /// Call before requesting free text, and again after it returns. Any catalogue, state,
    /// permission epoch, tenant/session scope or generation change requires a new decision.
    /// The caller still checks its current permissions, exact schema and safe executor rules.
    pub fn confirm<'a>(&self, current: &'a Offered<'a, T>) -> Result<&'a Candidate<'a, T>, Error> {
        if current.observation != self.offered.observation
            || current.model_input != self.offered.model_input
            || current.evidence_identity != self.offered.evidence_identity
        {
            return Err(Error::StaleObservation);
        }
        current
            .candidates
            .iter()
            .find(|c| c.id == self.candidate_id)
            .ok_or(Error::UnknownCandidate)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(crate::Choice, Debug, Clone)]
    #[verdict(instructions = "Which fixture action is appropriate?")]
    enum Action {
        #[verdict("Read a record")]
        Read,
        #[verdict("Task complete")]
        Done,
    }
    fn observation() -> ObservationBinding {
        ObservationBinding {
            scope: [1; 32],
            authority: [2; 32],
            catalogue: [3; 32],
            revision: 7,
        }
    }
    fn candidates() -> [Candidate<'static, Action>; 2] {
        [
            Candidate {
                choice: Action::Read,
                id: "tool:read",
                label: "Read a record",
                payload: Payload::Json {
                    schema_id: "sha256:read-v1",
                    max_bytes: 2048,
                },
            },
            Candidate {
                choice: Action::Done,
                id: "done",
                label: "The verifier accepts task completion",
                payload: Payload::None,
            },
        ]
    }
    #[test]
    fn act_review_escalation_and_unavailable_choices_stay_distinct() {
        let all = candidates();
        let offered = Offered::new(observation(), "Task state", &all).unwrap();
        assert!(matches!(
            offered.bind(Verdict::Review(Action::Read)),
            Decision::Review {
                candidate_id: "tool:read"
            }
        ));
        assert!(matches!(
            offered.bind(Verdict::Escalate),
            Decision::Escalate
        ));
        let Decision::Act(plan) = offered.bind(Verdict::Act(Action::Read)) else {
            panic!("Act must return a plan")
        };
        assert_eq!(plan.confirm(&offered).unwrap().id, "tool:read");
        let restricted = Offered::new(observation(), "Task state", &all[1..]).unwrap();
        assert!(matches!(
            restricted.bind(Verdict::Act(Action::Read)),
            Decision::Escalate
        ));
    }
    #[test]
    fn old_plan_rejects_reordered_candidates_changed_state_or_authority() {
        let all = candidates();
        let offered = Offered::new(observation(), "Task state", &all).unwrap();
        let Decision::Act(plan) = offered.bind(Verdict::Act(Action::Read)) else {
            panic!("Act")
        };
        let changed = Offered::new(observation(), "Changed state", &all).unwrap();
        assert_eq!(plan.confirm(&changed).unwrap_err(), Error::StaleObservation);
        let mut authority = observation();
        authority.authority[0] ^= 1;
        let changed = Offered::new(authority, "Task state", &all).unwrap();
        assert_eq!(plan.confirm(&changed).unwrap_err(), Error::StaleObservation);
        let swapped = [
            Candidate {
                choice: Action::Done,
                ..all[1]
            },
            Candidate {
                choice: Action::Read,
                ..all[0]
            },
        ];
        let changed = Offered::new(observation(), "Task state", &swapped).unwrap();
        assert_eq!(plan.confirm(&changed).unwrap_err(), Error::StaleObservation);
    }
    #[test]
    fn duplicate_mapping_invalid_payload_and_excessive_input_are_refused() {
        let mut all = candidates();
        all[1].choice = Action::Read;
        assert!(matches!(
            Offered::new(observation(), "", &all),
            Err(Error::DuplicateClass)
        ));
        let mut all = candidates();
        all[1].id = all[0].id;
        assert!(matches!(
            Offered::new(observation(), "", &all),
            Err(Error::DuplicateId)
        ));
        let mut all = candidates();
        all[0].payload = Payload::Text {
            max_bytes: MAX_PAYLOAD_BYTES + 1,
        };
        assert!(matches!(
            Offered::new(observation(), "", &all),
            Err(Error::InvalidPayload)
        ));
        assert!(matches!(
            Offered::new(
                observation(),
                &"x".repeat(MAX_STATE_BYTES + 1),
                &candidates()
            ),
            Err(Error::StateTooLarge)
        ));
    }

    #[test]
    fn runtime_slots_are_bounded_and_rebinding_an_id_changes_the_observation() {
        assert_eq!(Slot::new(63).unwrap().index(), 63);
        assert!(Slot::new(MAX_CANDIDATES).is_none());
        let slots = [
            Candidate {
                choice: Slot::new(0).unwrap(),
                id: "tool:lookup",
                label: "Lookup",
                payload: Payload::None,
            },
            Candidate {
                choice: Slot::new(1).unwrap(),
                id: "done",
                label: "Complete",
                payload: Payload::None,
            },
        ];
        let offered = Offered::new(observation(), "Task state", &slots).unwrap();
        assert_eq!(offered.example("tool:lookup").unwrap().answer.index(), 0);
        assert!(matches!(
            offered.example("invented-tool"),
            Err(Error::UnknownCandidate)
        ));
        let Decision::Act(plan) = offered.bind(Verdict::Act(Slot::new(0).unwrap())) else {
            panic!("Act")
        };
        let replacement = [
            Candidate {
                id: "tool:other",
                ..slots[0]
            },
            Candidate {
                choice: slots[1].choice,
                ..slots[1]
            },
        ];
        let current = Offered::new(observation(), "Task state", &replacement).unwrap();
        assert_eq!(plan.confirm(&current).unwrap_err(), Error::StaleObservation);
    }

    #[test]
    fn writer_byte_limits_do_not_claim_json_schema_validation() {
        assert!(Payload::None.check_bytes(b"").is_ok());
        assert_eq!(
            Payload::None.check_bytes(b"invented action"),
            Err(Error::InvalidPayload)
        );
        assert!(Payload::Text { max_bytes: 2 }
            .check_bytes("é".as_bytes())
            .is_ok());
        assert_eq!(
            Payload::Query { max_bytes: 1 }.check_bytes("é".as_bytes()),
            Err(Error::InvalidPayload)
        );
        assert_eq!(
            Payload::Text { max_bytes: 10 }.check_bytes(&[255]),
            Err(Error::InvalidPayload)
        );
        // Passing the envelope intentionally says nothing about JSON/schema correctness.
        assert!(Payload::Json {
            schema_id: "actual-schema",
            max_bytes: 20
        }
        .check_bytes(b"not JSON")
        .is_ok());
    }

    #[test]
    fn evidence_bound_plan_rejects_same_measurements_from_different_source() {
        use crate::evidence::{Evidence, Raster, Rect, Requirement};
        let rgba = [255, 0, 0, 255];
        let raster = Raster {
            width: 1,
            height: 1,
            rgba: &rgba,
        };
        let roi = Rect {
            x: 0,
            y: 0,
            width: 1,
            height: 1,
        };
        let first = Evidence::image([1; 32], raster, roi).unwrap();
        let second = Evidence::image([2; 32], raster, roi).unwrap();
        let c = candidates();
        let old = Offered::new_evidence(observation(), &first, Requirement::ImageMeasurements, &c)
            .unwrap();
        let current =
            Offered::new_evidence(observation(), &second, Requirement::ImageMeasurements, &c)
                .unwrap();
        assert_eq!(old.model_input(), current.model_input());
        let Decision::Act(plan) = old.bind(Verdict::Act(Action::Read)) else {
            panic!("fixture plan")
        };
        assert!(plan.confirm(&old).is_ok());
        assert_eq!(plan.evidence_identity(), Some(first.identity()));
        assert!(matches!(
            plan.confirm(&current),
            Err(Error::StaleObservation)
        ));
        assert!(matches!(
            Offered::new_evidence(observation(), &first, Requirement::SemanticVision, &c),
            Err(Error::UngroundedEvidence)
        ));
    }
}
