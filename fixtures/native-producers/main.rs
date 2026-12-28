use framefold::{Canvas, Rect as FrameRect, Rgba};
use superdocuments::graph::{BBox, DocumentGraph, Page, Region, RegionKind, Source, Span};
use verdict::evidence::{
    DocumentSpan, Evidence, Identity, Raster, Rect, Requirement, Sample, SpanGeometry, TextOrigin,
};
fn main() {
    let source =
        Identity::of(b"benign fixture: two opaque shapes rendering over three scheduled frames")
            .sha256;
    let mut a = Canvas::filled(192, 108, Rgba::rgb(0, 0, 0));
    a.fill_rect(
        FrameRect::new(10., 20., 30., 40.),
        Rgba::rgb(255, 0, 0),
        1.,
        None,
    );
    let same = a.clone();
    let mut b = a.clone();
    b.fill_rect(
        FrameRect::new(10., 20., 30., 40.),
        Rgba::rgb(0, 0, 255),
        1.,
        None,
    );
    let raster = |c: &Canvas| (c.width, c.height);
    let ig = Evidence::image(
        source,
        Raster {
            width: raster(&a).0,
            height: raster(&a).1,
            rgba: &a.data,
        },
        Rect {
            x: 10,
            y: 20,
            width: 30,
            height: 40,
        },
    )
    .unwrap();
    assert!(ig
        .state_for(Requirement::ImageMeasurements)
        .unwrap()
        .contains("opaque-rgb-channel-mean-floor:255,0,0"));
    let frames = [
        Sample {
            pts_us: 0,
            raster: Raster {
                width: a.width,
                height: a.height,
                rgba: &a.data,
            },
        },
        Sample {
            pts_us: 33333,
            raster: Raster {
                width: same.width,
                height: same.height,
                rgba: &same.data,
            },
        },
        Sample {
            pts_us: 66666,
            raster: Raster {
                width: b.width,
                height: b.height,
                rgba: &b.data,
            },
        },
    ];
    let video = Evidence::video(source, &[0, 33333, 66666], &frames).unwrap();
    let state = video.state_for(Requirement::TemporalMeasurements).unwrap();
    assert!(state.contains("changed-rgba-pixels-from-previous:0"));
    assert!(state.contains("changed-rgba-pixels-from-previous:1200"));
    let mut graph = DocumentGraph::new();
    let mut page = Page::new(1, 180., 100.);
    let mut r = Region::new(
        RegionKind::Paragraph,
        Source::Native {
            model: "fixture synthetic parser".into(),
        },
        0,
    );
    r.spans.push(Span {
        text: "Observed line".into(),
        bbox: Some(BBox::new(10., 20., 30., 10.)),
        cell: None,
    });
    page.push_region(r);
    graph.pages.push(page);
    let p = &graph.pages[0];
    let region = &p.regions[0];
    let sp = &region.spans[0];
    let bb = sp.bbox.unwrap();
    let origin = match region.source {
        Source::Native { .. } => TextOrigin::Native,
        Source::Ocr { .. } => TextOrigin::Ocr,
        Source::Vlm { .. } => TextOrigin::Vlm,
        Source::External { .. } => TextOrigin::External,
    };
    let doc = Evidence::document_span(DocumentSpan {
        document_sha256: Identity::of(b"synthetic original page").sha256,
        page: p.number,
        region: region.reading_order,
        span: 0,
        bbox_pts: [bb.x, bb.y, bb.width, bb.height],
        page_pts: [p.width_pts, p.height_pts],
        origin,
        geometry: SpanGeometry::ExactProducerAnchor,
        producer: region.source.label(),
        text: &sp.text,
    })
    .unwrap();
    assert!(doc
        .state_for(Requirement::ExtractedText)
        .unwrap()
        .contains("Observed line"));
    let original = std::fs::read("../superdocuments/tests/fixtures/reportlab-invoice.pdf").unwrap();
    let parsed = superdocuments::graph::from_pdf_path(
        "../superdocuments/tests/fixtures/reportlab-invoice.pdf",
    )
    .unwrap();
    let mut refused = 0;
    for page in &parsed.pages {
        for region in &page.regions {
            for (index, sp) in region.spans.iter().enumerate() {
                if let Some(bb) = sp.bbox {
                    let q = Evidence::document_span(DocumentSpan {
                        document_sha256: Identity::of(&original).sha256,
                        page: page.number,
                        region: region.reading_order,
                        span: index as u32,
                        bbox_pts: [bb.x, bb.y, bb.width, bb.height],
                        page_pts: [page.width_pts, page.height_pts],
                        origin: TextOrigin::Ocr,
                        geometry: SpanGeometry::Unverified,
                        producer: "superdocuments graph",
                        text: &sp.text,
                    });
                    assert!(q.is_err());
                    refused += 1;
                }
            }
        }
    }
    assert!(refused > 0);
    println!("existing actual PDF graph unqualified anchors refused: {refused}");
    let start = std::time::Instant::now();
    for _ in 0..1000 {
        std::hint::black_box(Evidence::video(source, &[0, 33333, 66666], &frames).unwrap());
    }
    println!("actual Framefold Canvas 192x108; changed=1200/20736; three-frame evidence 1000 iterations {} ms; actual Superdocuments graph span admitted; semantic requires unavailable: {}",start.elapsed().as_millis(),ig.state_for(Requirement::SemanticVision).is_err());
}
