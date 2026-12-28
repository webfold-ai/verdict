//! Native bounded evidence for typed candidate decisions. No network,
//! decoding, model labels, authorization or actions. Raster measurements
//! are physical facts, not semantic vision predictions.
use crate::offered::MAX_STATE_BYTES;
use apeiron::crypto::sha256::sha256;
use std::fmt::Write as _;
use wirefold::contentid::ContentId;
pub const MAX_FRAMES: usize = 128;
pub const MAX_RASTER_BYTES: usize = 32 * 1024 * 1024;
const MAX_SIDE: u32 = 4096;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Requirement {
    TextBytes,
    ExtractedText,
    ImageMeasurements,
    TemporalMeasurements,
    SemanticVision,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Bounds,
    InvalidUtf8,
    MissingGrounding,
    Incomplete,
    Unsupported,
    StateTooLarge,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Identity {
    pub sha256: [u8; 32],
    pub content: ContentId,
}
impl Identity {
    pub fn of(bytes: &[u8]) -> Self {
        let digest = sha256(bytes);
        let mut prefix = [0; 16];
        prefix.copy_from_slice(&digest[..16]);
        Self {
            sha256: digest,
            content: ContentId::from_bytes(prefix),
        }
    }
}
#[derive(Debug)]
pub struct Evidence {
    kind: Requirement,
    identity: Identity,
    state: String,
}
impl Evidence {
    fn build(kind: Requirement, mut binding: Vec<u8>, state: String) -> Result<Self, Error> {
        if state.len() > MAX_STATE_BYTES {
            return Err(Error::StateTooLarge);
        }
        binding.extend_from_slice(&(state.len() as u64).to_le_bytes());
        binding.extend_from_slice(state.as_bytes());
        Ok(Self {
            kind,
            identity: Identity::of(&binding),
            state,
        })
    }
    pub fn identity(&self) -> Identity {
        self.identity
    }
    pub fn state_for(&self, requirement: Requirement) -> Result<&str, Error> {
        if requirement == Requirement::SemanticVision || self.kind != requirement {
            return Err(Error::Unsupported);
        }
        Ok(&self.state)
    }
    /// Exact source bytes, no Unicode normalization or invented characters.
    pub fn text_bytes(source: &[u8], start: usize, end: usize) -> Result<Self, Error> {
        if source.len() > MAX_RASTER_BYTES
            || start >= end
            || end > source.len()
            || end - start > MAX_STATE_BYTES / 2
        {
            return Err(Error::Bounds);
        }
        let all = std::str::from_utf8(source).map_err(|_| Error::InvalidUtf8)?;
        let text = all.get(start..end).ok_or(Error::InvalidUtf8)?;
        let mut binding = b"verdict-evidence/text/v1\0".to_vec();
        binding.extend_from_slice(&Identity::of(source).sha256);
        binding.extend_from_slice(&(start as u64).to_le_bytes());
        binding.extend_from_slice(&(end as u64).to_le_bytes());
        Self::build(
            Requirement::TextBytes,
            binding,
            format!("evidence-v1\ntext:{}:{text}", text.len()),
        )
    }
    /// Source digest is from the trusted authorized store; raster SHA is computed
    /// here. This does not independently verify source-to-decoded-raster relation.
    pub fn image(source: [u8; 32], frame: Raster<'_>, region: Rect) -> Result<Self, Error> {
        if source == [0; 32] {
            return Err(Error::MissingGrounding);
        }
        frame.validate()?;
        region.validate(frame.width, frame.height)?;
        let mut binding = b"verdict-evidence/image/v1\0".to_vec();
        binding.extend_from_slice(&source);
        frame.bind(&mut binding);
        region.bind(&mut binding);
        let mut state = String::from("evidence-v1\nimage-measurements\n");
        let _ = writeln!(
            state,
            "raster:{}x{};region:{},{},{},{}",
            frame.width, frame.height, region.x, region.y, region.width, region.height
        );
        frame.measure(region).render(&mut state);
        Self::build(Requirement::ImageMeasurements, binding, state)
    }
    /// Require exact predeclared ordered sample times. Unsampled intervals remain
    /// unobserved; equal adjacent frame bytes never eliminate a timestamp.
    pub fn video(
        source: [u8; 32],
        expected_us: &[u64],
        frames: &[Sample<'_>],
    ) -> Result<Self, Error> {
        if source == [0; 32] {
            return Err(Error::MissingGrounding);
        }
        if expected_us.len() < 2
            || expected_us.len() > MAX_FRAMES
            || expected_us.len() != frames.len()
        {
            return Err(Error::Incomplete);
        }
        if expected_us.windows(2).any(|x| x[0] >= x[1]) {
            return Err(Error::Bounds);
        }
        let mut bytes = 0usize;
        let mut binding = b"verdict-evidence/video/v1\0".to_vec();
        binding.extend_from_slice(&source);
        let mut state = String::from("evidence-v1\ntemporal-samples (not continuous coverage)\n");
        for (i, sample) in frames.iter().enumerate() {
            if sample.pts_us != expected_us[i] {
                return Err(Error::Incomplete);
            }
            sample.raster.validate()?;
            bytes = bytes
                .checked_add(sample.raster.rgba.len())
                .ok_or(Error::Bounds)?;
            if bytes > MAX_RASTER_BYTES {
                return Err(Error::Bounds);
            }
            binding.extend_from_slice(&sample.pts_us.to_le_bytes());
            sample.raster.bind(&mut binding);
            let _ = writeln!(state, "sample:{i};pts-us:{}", sample.pts_us);
            let f = sample.raster;
            let _ = writeln!(state, "raster:{}x{}", f.width, f.height);
            f.measure(Rect {
                x: 0,
                y: 0,
                width: f.width,
                height: f.height,
            })
            .render(&mut state);
            if i > 0 {
                let p = frames[i - 1].raster;
                if p.width != f.width || p.height != f.height {
                    return Err(Error::Bounds);
                }
                let changed = p
                    .rgba
                    .chunks_exact(4)
                    .zip(f.rgba.chunks_exact(4))
                    .filter(|(a, b)| a != b)
                    .count();
                let _ = writeln!(state, "changed-rgba-pixels-from-previous:{changed}");
            }
        }
        Self::build(Requirement::TemporalMeasurements, binding, state)
    }
    /// Responsible parser's source-bound span (PDF user-space points). Native
    /// and OCR remain distinguished, VLM/external unqualified claims refused.
    pub fn document_span(span: DocumentSpan<'_>) -> Result<Self, Error> {
        if span.geometry != SpanGeometry::ExactProducerAnchor {
            return Err(Error::MissingGrounding);
        }
        if span.document_sha256 == [0; 32]
            || span.page == 0
            || span.text.is_empty()
            || span.text.len() > MAX_STATE_BYTES / 2
            || span.producer.is_empty()
            || span.producer.len() > 256
            || span.producer.chars().any(char::is_control)
        {
            return Err(Error::MissingGrounding);
        }
        let [x, y, w, h] = span.bbox_pts;
        let [pw, ph] = span.page_pts;
        if ![x, y, w, h, pw, ph].iter().all(|v| v.is_finite())
            || x < 0.
            || y < 0.
            || w <= 0.
            || h <= 0.
            || pw <= 0.
            || ph <= 0.
            || x + w > pw
            || y + h > ph
        {
            return Err(Error::Bounds);
        }
        let kind = match span.origin {
            TextOrigin::Native => "native",
            TextOrigin::Ocr => "ocr",
            TextOrigin::Vlm | TextOrigin::External => return Err(Error::Unsupported),
        };
        let mut binding = b"verdict-evidence/document-span/v1\0".to_vec();
        binding.extend_from_slice(&span.document_sha256);
        binding.extend_from_slice(&span.page.to_le_bytes());
        binding.extend_from_slice(&span.region.to_le_bytes());
        binding.extend_from_slice(&span.span.to_le_bytes());
        for v in [x, y, w, h, pw, ph] {
            binding.extend_from_slice(&v.to_bits().to_le_bytes())
        }
        binding.extend_from_slice(&(span.producer.len() as u64).to_le_bytes());
        binding.extend_from_slice(span.producer.as_bytes());
        Self::build(
            Requirement::ExtractedText,
            binding,
            format!(
                "evidence-v1\nextracted-text;origin:{kind};page:{};region:{};span:{}\ntext:{}:{}",
                span.page,
                span.region,
                span.span,
                span.text.len(),
                span.text
            ),
        )
    }
}
/// Geometry must come from a separately qualified producer anchor; a parser
/// fallback or merely populated box is not evidence of exact positioning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpanGeometry {
    ExactProducerAnchor,
    Coarse,
    Unverified,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextOrigin {
    Native,
    Ocr,
    Vlm,
    External,
}
/// PDF lower-left origin in points, matching Superdocuments graph geometry.
/// A trusted caller supplies the parser/model identity and actual span.
pub struct DocumentSpan<'a> {
    pub document_sha256: [u8; 32],
    pub page: u32,
    pub region: u32,
    pub span: u32,
    pub bbox_pts: [f64; 4],
    pub page_pts: [f64; 2],
    pub origin: TextOrigin,
    pub geometry: SpanGeometry,
    pub producer: &'a str,
    pub text: &'a str,
}
#[derive(Clone, Copy, Debug)]
pub struct Raster<'a> {
    pub width: u32,
    pub height: u32,
    pub rgba: &'a [u8],
}
#[derive(Clone, Copy, Debug)]
pub struct Rect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}
impl Rect {
    fn validate(self, w: u32, h: u32) -> Result<(), Error> {
        if self.width == 0
            || self.height == 0
            || self.x.checked_add(self.width).is_none_or(|x| x > w)
            || self.y.checked_add(self.height).is_none_or(|y| y > h)
        {
            Err(Error::Bounds)
        } else {
            Ok(())
        }
    }
    fn bind(self, out: &mut Vec<u8>) {
        for x in [self.x, self.y, self.width, self.height] {
            out.extend_from_slice(&x.to_le_bytes());
        }
    }
}
impl Raster<'_> {
    fn validate(self) -> Result<(), Error> {
        if self.width == 0
            || self.height == 0
            || self.width > MAX_SIDE
            || self.height > MAX_SIDE
            || self.rgba.len() > MAX_RASTER_BYTES
            || u64::from(self.width) * u64::from(self.height) * 4 != self.rgba.len() as u64
        {
            return Err(Error::Bounds);
        }
        Ok(())
    }
    fn bind(self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.width.to_le_bytes());
        out.extend_from_slice(&self.height.to_le_bytes());
        out.extend_from_slice(&Identity::of(self.rgba).sha256);
    }
    fn measure(self, r: Rect) -> Stats {
        let mut s = Stats::default();
        for y in r.y..r.y + r.height {
            let start = (y as usize * self.width as usize + r.x as usize) * 4;
            for px in self.rgba[start..start + r.width as usize * 4].chunks_exact(4) {
                match px[3] {
                    255 => {
                        s.opaque += 1;
                        for i in 0..3 {
                            s.sum[i] += u64::from(px[i]);
                        }
                    }
                    0 => s.transparent += 1,
                    _ => s.partial += 1,
                }
            }
        }
        s
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Sample<'a> {
    pub pts_us: u64,
    pub raster: Raster<'a>,
}
#[derive(Default)]
struct Stats {
    opaque: u64,
    transparent: u64,
    partial: u64,
    sum: [u64; 3],
}
impl Stats {
    fn render(self, out: &mut String) {
        let _ = writeln!(
            out,
            "opaque-pixels:{};transparent-pixels:{};partial-alpha-pixels:{}",
            self.opaque, self.transparent, self.partial
        );
        if self.opaque > 0 {
            let _ = writeln!(
                out,
                "opaque-rgb-channel-sums:{},{},{}",
                self.sum[0], self.sum[1], self.sum[2]
            );
            let _ = writeln!(
                out,
                "opaque-rgb-channel-mean-floor:{},{},{}",
                self.sum[0] / self.opaque,
                self.sum[1] / self.opaque,
                self.sum[2] / self.opaque
            );
        } else {
            out.push_str("opaque-rgb-channel-mean-floor:unknown\n");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn r(x: &[u8]) -> Raster<'_> {
        Raster {
            width: 2,
            height: 1,
            rgba: x,
        }
    }
    fn rect() -> Rect {
        Rect {
            x: 0,
            y: 0,
            width: 2,
            height: 1,
        }
    }
    #[test]
    fn exact_text_and_utf8_boundaries() {
        let x = b"a\xc3\xa9z";
        let e = Evidence::text_bytes(x, 1, 3).unwrap();
        assert!(e
            .state_for(Requirement::TextBytes)
            .unwrap()
            .ends_with("text:2:é"));
        assert!(Evidence::text_bytes(x, 2, 3).is_err());
        assert_eq!(
            e.state_for(Requirement::ImageMeasurements),
            Err(Error::Unsupported)
        );
        assert_eq!(
            e.state_for(Requirement::SemanticVision),
            Err(Error::Unsupported)
        );
        assert_ne!(
            e.identity(),
            Evidence::text_bytes(b"b\xc3\xa9z", 1, 3)
                .unwrap()
                .identity()
        );
    }
    #[test]
    fn image_measures_only_opaque_channels() {
        let a = [255, 0, 0, 255, 0, 255, 0, 0];
        let e = Evidence::image([1; 32], r(&a), rect()).unwrap();
        let s = e.state_for(Requirement::ImageMeasurements).unwrap();
        assert!(s.contains("opaque-pixels:1;transparent-pixels:1"));
        assert!(s.contains("opaque-rgb-channel-sums:255,0,0"));
        assert!(s.contains("opaque-rgb-channel-mean-floor:255,0,0"));
        assert!(e.state_for(Requirement::ExtractedText).is_err());
        assert!(e.state_for(Requirement::SemanticVision).is_err());
        let b = [0, 0, 0, 0, 255, 255, 255, 128];
        assert!(Evidence::image([1; 32], r(&b), rect())
            .unwrap()
            .state_for(Requirement::ImageMeasurements)
            .unwrap()
            .contains("opaque-rgb-channel-mean-floor:unknown"));
    }
    #[test]
    fn provenance_hash_and_region_bound_different_sources() {
        let a = [1, 2, 3, 255, 4, 5, 6, 255];
        let e = Evidence::image([1; 32], r(&a), rect()).unwrap();
        let f = Evidence::image([2; 32], r(&a), rect()).unwrap();
        assert_eq!(
            e.state_for(Requirement::ImageMeasurements),
            f.state_for(Requirement::ImageMeasurements)
        );
        assert_ne!(e.identity(), f.identity());
        assert_eq!(
            e.identity().content,
            ContentId::from_bytes(e.identity().sha256[..16].try_into().unwrap())
        );
        assert!(Evidence::image(
            [1; 32],
            r(&a),
            Rect {
                x: u32::MAX,
                y: 0,
                width: 2,
                height: 1
            }
        )
        .is_err());
        assert!(Evidence::image([1; 32], r(&a[..4]), rect()).is_err());
        assert!(Evidence::image([0; 32], r(&a), rect()).is_err());
    }
    #[test]
    fn video_preserves_repeated_samples_and_exact_changes() {
        let a = [255, 0, 0, 255, 0, 255, 0, 255];
        let b = [255, 0, 0, 255, 0, 0, 255, 255];
        let o = [
            Sample {
                pts_us: 0,
                raster: r(&a),
            },
            Sample {
                pts_us: 20,
                raster: r(&a),
            },
            Sample {
                pts_us: 40,
                raster: r(&b),
            },
        ];
        let e = Evidence::video([1; 32], &[0, 20, 40], &o).unwrap();
        let s = e.state_for(Requirement::TemporalMeasurements).unwrap();
        assert!(s.contains("changed-rgba-pixels-from-previous:0"));
        assert!(s.contains("changed-rgba-pixels-from-previous:1"));
        assert!(s.contains("not continuous coverage"));
        assert!(Evidence::video([1; 32], &[0, 20, 40], &o[..2]).is_err());
        assert!(Evidence::video([1; 32], &[0, 40, 20], &o).is_err());
        let t = [
            Sample {
                pts_us: 0,
                raster: r(&a),
            },
            Sample {
                pts_us: 10,
                raster: r(&a),
            },
            Sample {
                pts_us: 40,
                raster: r(&b),
            },
        ];
        assert!(Evidence::video([1; 32], &[0, 20, 40], &t).is_err());
        assert_ne!(
            e.identity(),
            Evidence::video([1; 32], &[0, 10, 40], &t)
                .unwrap()
                .identity()
        );
    }
    #[test]
    fn document_requires_exact_qualifying_provenance() {
        let make = |origin, bbox| DocumentSpan {
            document_sha256: [7; 32],
            page: 1,
            region: 2,
            span: 0,
            bbox_pts: bbox,
            page_pts: [100., 100.],
            origin,
            geometry: SpanGeometry::ExactProducerAnchor,
            producer: "native-parser revision 1",
            text: "Observed line",
        };
        let mut coarse = make(TextOrigin::Native, [1., 2., 3., 4.]);
        coarse.geometry = SpanGeometry::Coarse;
        assert!(matches!(
            Evidence::document_span(coarse),
            Err(Error::MissingGrounding)
        ));
        let mut unverified = make(TextOrigin::Native, [1., 2., 3., 4.]);
        unverified.geometry = SpanGeometry::Unverified;
        assert!(matches!(
            Evidence::document_span(unverified),
            Err(Error::MissingGrounding)
        ));
        let a = Evidence::document_span(make(TextOrigin::Native, [1., 2., 3., 4.])).unwrap();
        let b = Evidence::document_span(make(TextOrigin::Ocr, [1., 2., 3., 4.])).unwrap();
        assert_ne!(a.identity(), b.identity());
        assert!(a
            .state_for(Requirement::ExtractedText)
            .unwrap()
            .contains("origin:native"));
        assert!(b
            .state_for(Requirement::ExtractedText)
            .unwrap()
            .contains("origin:ocr"));
        assert!(Evidence::document_span(make(TextOrigin::Vlm, [1., 2., 3., 4.])).is_err());
        assert!(Evidence::document_span(make(TextOrigin::External, [1., 2., 3., 4.])).is_err());
        assert!(Evidence::document_span(make(TextOrigin::Native, [f64::NAN, 2., 3., 4.])).is_err());
        assert!(Evidence::document_span(make(TextOrigin::Native, [99., 2., 3., 4.])).is_err());
    }
}

#[cfg(test)]
mod decision_test {
    use super::*;
    use crate::offered::{Candidate, Decision, ObservationBinding, Offered, Payload};
    use crate::{Choice, Engine};
    #[derive(Choice, Debug, Clone)]
    #[verdict(instructions = "Which benign synthetic swatch has the measured colour?")]
    enum Swatch {
        #[verdict("The measured opaque swatch is red")]
        Red,
        #[verdict("The measured opaque swatch is blue")]
        Blue,
    }
    #[test]
    fn actual_engine_accepts_same_evidence_contract_without_authority() {
        let c = [
            Candidate {
                choice: Swatch::Red,
                id: "red",
                label: "red",
                payload: Payload::None,
            },
            Candidate {
                choice: Swatch::Blue,
                id: "blue",
                label: "blue",
                payload: Payload::None,
            },
        ];
        let ctx = ObservationBinding {
            scope: [1; 32],
            authority: [2; 32],
            catalogue: [3; 32],
            revision: 1,
        };
        let roi = Rect {
            x: 0,
            y: 0,
            width: 1,
            height: 1,
        };
        let mut examples = Vec::new();
        for i in 1..=8u8 {
            for (rgb, label) in [([255, 0, 0, 255], "red"), ([0, 0, 255, 255], "blue")] {
                let e = Evidence::image(
                    [i; 32],
                    Raster {
                        width: 1,
                        height: 1,
                        rgba: &rgb,
                    },
                    roi,
                )
                .unwrap();
                let o = Offered::new_evidence(ctx, &e, Requirement::ImageMeasurements, &c).unwrap();
                examples.push(o.example(label).unwrap());
            }
        }
        let engine = Engine::distill(&examples).expect("fixture distill");
        let mut decisions = Vec::new();
        for (rgb, label) in [([255, 0, 0, 255], "red"), ([0, 0, 255, 255], "blue")] {
            // Different source identity from training; identical measured feature.
            let e = Evidence::image(
                [99; 32],
                Raster {
                    width: 1,
                    height: 1,
                    rgba: &rgb,
                },
                roi,
            )
            .unwrap();
            let o = Offered::new_evidence(ctx, &e, Requirement::ImageMeasurements, &c).unwrap();
            let d = engine.decide_offered(&o);
            decisions.push(match d {
                Decision::Act(p) => {
                    assert_eq!(p.candidate_id(), label);
                    assert_eq!(p.evidence_identity(), Some(e.identity()));
                    "act-plan"
                }
                Decision::Review { candidate_id } => {
                    assert_eq!(candidate_id, label);
                    "review"
                }
                Decision::Escalate => "escalate",
            });
        }
        // Fixture smoke verifies the actual native decision path, not held
        // generalization: measured colours are repeated by construction.
        eprintln!(
            "native synthetic repeated-feature swatches: {:?}",
            decisions
        );
    }
}
