//! Reconstructed source from retained controlled qualification transcript.
//! No natural-image/semantic claims; held2 labels come from scene generator.
use apeiron::cell::{Cell, Sigma};
use framefold::{Canvas, Path, Rect as FRect, Rgba};
use std::{hint::black_box, time::Instant};
use verdict::evidence::{Evidence, Identity, Raster, Rect, Requirement, Sample};
const W: u32 = 96;
const H: u32 = 96;
const ROI: Rect = Rect {
    x: 16,
    y: 16,
    width: 64,
    height: 64,
};
const K: usize = 4;
const Q: i64 = 256;
#[derive(Clone, Copy)]
struct Appearance {
    bg: [u8; 3],
    fg: [u8; 3],
    scale: f32,
    dx: f32,
    dy: f32,
    round: f32,
    outline: bool,
}
fn rgb(a: [u8; 3]) -> Rgba {
    Rgba::rgb(a[0], a[1], a[2])
}
fn appearance(split: usize, i: usize) -> Appearance {
    let train = [
        ([20, 30, 40], [220, 210, 25]),
        ([40, 20, 70], [10, 220, 205]),
        ([230, 230, 210], [20, 45, 160]),
        ([140, 10, 90], [240, 220, 40]),
    ];
    let cal = [
        ([80, 110, 130], [255, 220, 250]),
        ([250, 210, 160], [15, 60, 80]),
        ([100, 80, 40], [15, 210, 245]),
    ];
    let held = [
        ([12, 65, 120], [235, 160, 20]),
        ([240, 180, 55], [20, 45, 90]),
        ([125, 235, 160], [190, 15, 145]),
        ([42, 17, 83], [190, 230, 155]),
        ([240, 125, 180], [30, 130, 45]),
        ([95, 35, 12], [230, 210, 150]),
    ];
    let (bg, fg) = match split {
        0 => train[i % 4],
        1 => cal[i % 3],
        _ => held[i % 6],
    };
    let scale = match split {
        0 => [0.82, 0.95, 1.05, 1.15][i % 4],
        1 => [0.88, 1.02, 1.09][i % 3],
        _ => [0.84, 0.94, 1.04, 1.14, 1.18, 0.97][i % 6],
    };
    Appearance {
        bg,
        fg,
        scale,
        dx: ((i * 7 + split * 3) % 9) as f32 - 4.,
        dy: ((i * 5 + split * 2) % 9) as f32 - 4.,
        round: if split == 2 {
            4.5
        } else if split == 1 {
            1.5
        } else {
            0.
        },
        outline: match split {
            0 => i % 4 == 3,
            1 => i % 3 == 2,
            _ => i % 2 == 1,
        },
    }
}
fn triangle(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, down: bool, color: Rgba) {
    let mut p = Path::new();
    if down {
        p.move_to(x - w / 2., y - h / 2.);
        p.line_to(x + w / 2., y - h / 2.);
        p.line_to(x, y + h / 2.);
    } else {
        p.move_to(x - w / 2., y + h / 2.);
        p.line_to(x + w / 2., y + h / 2.);
        p.line_to(x, y - h / 2.);
    }
    p.close();
    c.fill_path(&p, color, 1., None);
}
fn draw(c: &mut Canvas, kind: usize, x: f32, y: f32, a: Appearance) {
    let color = rgb(a.fg);
    let s = a.scale;
    match kind {
        0 | 1 => {
            triangle(c, x, y, 36. * s, 34. * s, kind == 1, color);
            if a.outline {
                triangle(c, x, y, 17. * s, 15. * s, kind == 1, rgb(a.bg));
            }
        }
        2 | 3 => {
            let (w, h) = if kind == 2 {
                (44. * s, 15. * s)
            } else {
                (15. * s, 44. * s)
            };
            c.fill_round_rect(
                FRect::new(x - w / 2., y - h / 2., w, h),
                a.round,
                color,
                1.,
                None,
            );
            if a.outline {
                c.fill_round_rect(
                    FRect::new(x - w / 4., y - h / 4., w / 2., h / 2.),
                    a.round / 2.,
                    rgb(a.bg),
                    1.,
                    None,
                );
            }
        }
        4 => {
            c.fill_rect(FRect::new(x - 18., y - 5., 36., 10.), color, 1., None);
            c.fill_rect(FRect::new(x - 5., y - 18., 10., 36.), color, 1., None);
        }
        6 => {
            c.fill_round_rect(FRect::new(x - 18., y - 18., 36., 36.), 18., color, 1., None);
        }
        7 => {
            let mut p = Path::new();
            p.move_to(x - 16., y - 10.);
            p.line_to(x - 10., y - 16.);
            p.line_to(x + 16., y + 10.);
            p.line_to(x + 10., y + 16.);
            p.close();
            c.fill_path(&p, color, 1., None);
        }
        8 => {
            c.fill_round_rect(FRect::new(x - 18., y - 18., 36., 36.), 18., color, 1., None);
            c.fill_round_rect(
                FRect::new(x - 11., y - 11., 22., 22.),
                11.,
                rgb(a.bg),
                1.,
                None,
            );
        }
        _ => {}
    }
}
fn scene(split: usize, i: usize, label: usize) -> Canvas {
    let a = appearance(split, i);
    let mut c = Canvas::filled(W, H, rgb(a.bg));
    draw(&mut c, label, 48. + a.dx, 48. + a.dy, a);
    c
}
fn sequence(split: usize, i: usize, label: usize) -> Vec<Canvas> {
    let mut a = appearance(split, i);
    a.scale *= 0.46;
    a.outline = false;
    let (dx, dy) = match label {
        0 => (10., 0.),
        1 => (-10., 0.),
        2 => (0., 10.),
        3 => (0., -10.),
        _ => (0., 0.),
    };
    (0..3)
        .map(|n| {
            let mut c = Canvas::filled(W, H, rgb(a.bg));
            let d = n as f32 - 1.;
            draw(&mut c, i % 4, 48. + a.dx + d * dx, 48. + a.dy + d * dy, a);
            c
        })
        .collect()
}
fn raster(c: &Canvas) -> Raster<'_> {
    Raster {
        width: c.width,
        height: c.height,
        rgba: &c.data,
    }
}
fn image(c: &Canvas) -> Evidence {
    observe_image(c, Identity::of(&c.data).sha256)
}
fn observe_image(c: &Canvas, source: [u8; 32]) -> Evidence {
    Evidence::image(source, raster(c), ROI).unwrap()
}
fn video(frames: &[Canvas]) -> Evidence {
    let source = Identity::of(b"controlled synthetic temporal capture v1").sha256;
    let samples: Vec<_> = frames
        .iter()
        .enumerate()
        .map(|(i, c)| Sample {
            pts_us: i as u64 * 33333,
            raster: raster(c),
        })
        .collect();
    Evidence::video(source, &[0, 33333, 66666], &samples).unwrap()
}
fn baseline(e: &Evidence, kind: Requirement) -> Option<Vec<i64>> {
    let s = e.state_for(kind).ok()?;
    let mut z = Vec::new();
    for l in s.lines() {
        if let Some(v) = l.strip_prefix("opaque-rgb-channel-mean-floor:") {
            let rgb: Option<Vec<i64>> = v.split(',').map(|x| x.parse().ok()).collect();
            z.extend(rgb?);
        }
        if let Some(v) = l.strip_prefix("changed-rgba-pixels-from-previous:") {
            z.push(v.parse::<i64>().ok()? * Q / i64::from(W * H));
        }
    }
    (!z.is_empty()).then_some(z)
}
fn panel(c: &Canvas, r: Rect, n: u32, shift: i64) -> Option<Vec<i64>> {
    let bg = c.pixel(r.x, r.y);
    for (x, y) in [
        (r.x + r.width - 1, r.y),
        (r.x, r.y + r.height - 1),
        (r.x + r.width - 1, r.y + r.height - 1),
    ] {
        if c.pixel(x, y) != bg {
            return None;
        }
    }
    let mut p = Vec::with_capacity((n * n) as usize);
    for j in 0..n {
        for i in 0..n {
            let x = (i64::from(r.x + ((2 * i + 1) * r.width) / (2 * n)) + shift)
                .clamp(i64::from(r.x), i64::from(r.x + r.width - 1)) as u32;
            let y = (i64::from(r.y + ((2 * j + 1) * r.height) / (2 * n)) - shift)
                .clamp(i64::from(r.y), i64::from(r.y + r.height - 1)) as u32;
            let q = c.pixel(x, y);
            if q.a != 255 || bg.a != 255 {
                return None;
            }
            let d =
                q.r.abs_diff(bg.r)
                    .max(q.g.abs_diff(bg.g))
                    .max(q.b.abs_diff(bg.b));
            p.push(if d >= 40 { Q } else { 0 });
        }
    }
    let sum: i64 = p.iter().sum();
    if sum < Q * 3 || sum > Q * i64::from(n * n - 16) {
        return None;
    }
    Some(p)
}
fn image_views(c: &Canvas) -> Option<(Vec<i64>, Vec<i64>, Vec<i64>)> {
    let a = panel(c, ROI, 16, -1)?;
    let b = panel(c, ROI, 16, 1)?;
    let m = a
        .iter()
        .zip(&b)
        .map(|(&x, &y)| {
            let cell = Cell::<i64>::of(x + y, x - y);
            assert_eq!(cell.upper(Sigma::Hyperbolic), Some(2 * x));
            assert_eq!(cell.lower(Sigma::Hyperbolic), Some(2 * y));
            cell.a / 2
        })
        .collect();
    Some((a, b, m))
}
fn image_latent(c: &Canvas) -> Option<Vec<i64>> {
    Some(image_views(c)?.2)
}
fn center_reference(c: &Canvas) -> Option<(i64, i64)> {
    let n = 32usize;
    let p = panel(
        c,
        Rect {
            x: 0,
            y: 0,
            width: W,
            height: H,
        },
        n as u32,
        0,
    )?;
    let mass: i64 = p.iter().sum();
    let x = p
        .iter()
        .enumerate()
        .map(|(i, &v)| v * (i % n) as i64 * Q)
        .sum::<i64>()
        / mass
        / (n as i64 - 1);
    let y = p
        .iter()
        .enumerate()
        .map(|(i, &v)| v * (i / n) as i64 * Q)
        .sum::<i64>()
        / mass
        / (n as i64 - 1);
    Some((x, y))
}
fn center(c: &Canvas) -> Option<(i64, i64)> {
    let n = 32usize;
    let bg = c.pixel(0, 0);
    for (x, y) in [(W - 1, 0), (0, H - 1), (W - 1, H - 1)] {
        if c.pixel(x, y) != bg {
            return None;
        }
    }
    if bg.a != 255 {
        return None;
    }
    let (mut mass, mut sx, mut sy) = (0i64, 0i64, 0i64);
    for j in 0..n {
        for i in 0..n {
            let x = ((2 * i + 1) * W as usize) / (2 * n);
            let y = ((2 * j + 1) * H as usize) / (2 * n);
            let k = (y * W as usize + x) * 4;
            let q = &c.data[k..k + 4];
            if q[3] != 255 {
                return None;
            }
            if q[0]
                .abs_diff(bg.r)
                .max(q[1].abs_diff(bg.g))
                .max(q[2].abs_diff(bg.b))
                >= 40
            {
                mass += Q;
                sx += Q * i as i64 * Q;
                sy += Q * j as i64 * Q;
            }
        }
    }
    if mass < Q * 3 || mass > Q * (n * n - 16) as i64 {
        return None;
    }
    Some((sx / mass / (n as i64 - 1), sy / mass / (n as i64 - 1)))
}
fn temporal_latent(frames: &[Canvas]) -> Option<Vec<i64>> {
    if frames.len() != 3 {
        return None;
    }
    let p: Option<Vec<_>> = frames.iter().map(center).collect();
    let p = p?;
    let mut z = Vec::new();
    let mut norms = Vec::new();
    for s in p.windows(2) {
        let (x1, y1) = s[0];
        let (x2, y2) = s[1];
        let x = Cell::<i64>::of(x1 + x2, x2 - x1);
        let y = Cell::<i64>::of(y1 + y2, y2 - y1);
        assert_eq!(x.upper(Sigma::Hyperbolic), Some(2 * x2));
        assert_eq!(x.lower(Sigma::Hyperbolic), Some(2 * x1));
        assert_eq!(y.upper(Sigma::Hyperbolic), Some(2 * y2));
        assert_eq!(y.lower(Sigma::Hyperbolic), Some(2 * y1));
        let px = Cell::<i64>::of(x1, x.b);
        let py = Cell::<i64>::of(y1, y.b);
        assert_eq!(px.channel(Sigma::Parabolic), Some(x1));
        assert_eq!(py.channel(Sigma::Parabolic), Some(y1));
        let d = Cell::<i64>::of(px.b, py.b);
        let mag = d.a.abs().max(d.b.abs());
        if mag < 5 {
            return None;
        }
        norms.push(d.norm_form(Sigma::Elliptic));
        z.extend([d.a * Q / mag, d.b * Q / mag]);
    }
    if norms[0].min(norms[1]) * 9 < norms[0].max(norms[1]) {
        return None;
    }
    Some(z)
}
fn reference_motion(frames: &[Canvas]) -> Option<usize> {
    let z = temporal_latent(frames)?;
    let axis = |x: i64, y: i64| {
        if x.abs() > y.abs() * 2 {
            Some(if x > 0 { 0 } else { 1 })
        } else if y.abs() > x.abs() * 2 {
            Some(if y > 0 { 2 } else { 3 })
        } else {
            None
        }
    };
    let a = axis(z[0], z[1])?;
    let b = axis(z[2], z[3])?;
    (a == b).then_some(a)
}
#[derive(Clone)]
struct Model {
    centers: Vec<Vec<i64>>,
    max_dist: i64,
    min_margin: i64,
}
fn dist(a: &[i64], b: &[i64]) -> i64 {
    assert_eq!(a.len(), b.len());
    a.iter().zip(b).map(|(x, y)| (x - y) * (x - y)).sum::<i64>() / a.len() as i64
}
impl Model {
    fn fit(rows: &[(usize, Vec<i64>)], cal: &[(usize, Vec<i64>)]) -> Self {
        let n = rows[0].1.len();
        let mut centers = vec![vec![0i64; n]; K];
        let mut count = [0i64; K];
        for (label, x) in rows {
            count[*label] += 1;
            for (j, &v) in x.iter().enumerate() {
                centers[*label][j] += v;
            }
        }
        for k in 0..K {
            for v in &mut centers[k] {
                *v /= count[k];
            }
        }
        let mut m = Self {
            centers,
            max_dist: 0,
            min_margin: i64::MAX,
        };
        let mut correct = 0;
        for (label, x) in cal {
            let (k, d, margin) = m.rank(x);
            if k == *label {
                correct += 1;
                m.max_dist = m.max_dist.max(d);
                m.min_margin = m.min_margin.min(margin);
            }
        }
        m.max_dist = m.max_dist * 11 / 10 + 1;
        m.min_margin = if correct == 0 {
            i64::MAX
        } else {
            (m.min_margin * 4 / 5).max(1)
        };
        if correct == 0 {
            m.max_dist = -1;
            m.min_margin = i64::MAX
        }
        println!(
            "CAL correct={correct}/{} maxdist={} minmargin={} dim={n}",
            cal.len(),
            m.max_dist,
            m.min_margin
        );
        m
    }
    fn constrain_negatives(&mut self, neg: Vec<Vec<i64>>) {
        let mut n = 0;
        for x in neg {
            let (_, d, m) = self.rank(&x);
            if m >= self.min_margin {
                self.max_dist = self.max_dist.min(d - 1);
                n += 1;
            }
        }
        println!(
            "NEGATIVE CAL qualified={} final_maxdist={}",
            n, self.max_dist
        );
    }
    fn rank(&self, x: &[i64]) -> (usize, i64, i64) {
        let mut d: Vec<_> = self
            .centers
            .iter()
            .enumerate()
            .map(|(i, c)| (dist(c, x), i))
            .collect();
        d.sort_unstable();
        (d[0].1, d[0].0, d[1].0 - d[0].0)
    }
    fn decide(&self, x: Option<Vec<i64>>) -> Option<usize> {
        let x = x?;
        let (k, d, m) = self.rank(&x);
        (d <= self.max_dist && m >= self.min_margin).then_some(k)
    }
    fn image_consensus(&self, c: &Canvas) -> Option<usize> {
        let (a, b, m) = image_views(c)?;
        let k = self.decide(Some(m))?;
        (self.rank(&a).0 == k && self.rank(&b).0 == k).then_some(k)
    }
    fn digest(&self) -> Identity {
        let mut b = Vec::new();
        for c in &self.centers {
            for x in c {
                b.extend_from_slice(&x.to_le_bytes())
            }
        }
        b.extend_from_slice(&self.max_dist.to_le_bytes());
        b.extend_from_slice(&self.min_margin.to_le_bytes());
        Identity::of(&b)
    }
}
struct PackedModel {
    centers: Vec<Vec<i16>>,
    max_dist: i64,
    min_margin: i64,
    identity: Identity,
}
impl PackedModel {
    fn from(m: &Model) -> Self {
        let centers = m
            .centers
            .iter()
            .map(|r| {
                r.iter()
                    .map(|&v| i16::try_from(v).expect("exact"))
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        let mut bytes = b"controlled-orientation-packed-v1".to_vec();
        for r in &centers {
            for v in r {
                bytes.extend_from_slice(&v.to_le_bytes());
            }
        }
        bytes.extend_from_slice(&m.max_dist.to_le_bytes());
        bytes.extend_from_slice(&m.min_margin.to_le_bytes());
        Self {
            centers,
            max_dist: m.max_dist,
            min_margin: m.min_margin,
            identity: Identity::of(&bytes),
        }
    }
    fn rank(&self, x: &[i64]) -> (usize, i64, i64) {
        let mut first = (i64::MAX, usize::MAX);
        let mut second = first;
        for (i, c) in self.centers.iter().enumerate() {
            assert_eq!(c.len(), x.len());
            let d = x
                .iter()
                .zip(c)
                .map(|(&a, &b)| {
                    let d = a - i64::from(b);
                    d * d
                })
                .sum::<i64>()
                / x.len() as i64;
            let r = (d, i);
            if r < first {
                second = first;
                first = r
            } else if r < second {
                second = r
            }
        }
        (first.1, first.0, second.0 - first.0)
    }
    fn decide(&self, x: Option<Vec<i64>>) -> Option<usize> {
        let x = x?;
        let (k, d, m) = self.rank(&x);
        (d <= self.max_dist && m >= self.min_margin).then_some(k)
    }
    fn image_consensus(&self, c: &Canvas) -> Option<usize> {
        let (a, b, m) = image_views(c)?;
        let k = self.decide(Some(m))?;
        (self.rank(&a).0 == k && self.rank(&b).0 == k).then_some(k)
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct BoundGuess {
    evidence: Identity,
    readout: Identity,
    choice: usize,
}
fn bind(e: &Evidence, id: Identity, p: Option<usize>) -> Option<BoundGuess> {
    Some(BoundGuess {
        evidence: e.identity(),
        readout: id,
        choice: p?,
    })
}
fn train_images(split: usize, latent: bool) -> Vec<(usize, Vec<i64>)> {
    let n = if split == 0 { 12 } else { 6 };
    let mut out = Vec::new();
    for k in 0..K {
        for i in 0..n {
            let c = scene(split, i, k);
            let e = image(&c);
            let p = if latent {
                image_latent(&c)
            } else {
                baseline(&e, Requirement::ImageMeasurements)
            };
            if let Some(x) = p {
                out.push((k, x));
            }
        }
    }
    out
}
fn train_video(split: usize, latent: bool) -> Vec<(usize, Vec<i64>)> {
    let n = if split == 0 { 12 } else { 6 };
    let mut out = Vec::new();
    for k in 0..K {
        for i in 0..n {
            let c = sequence(split, i, k);
            let e = video(&c);
            let p = if latent {
                temporal_latent(&c)
            } else {
                baseline(&e, Requirement::TemporalMeasurements)
            };
            if let Some(x) = p {
                out.push((k, x));
            }
        }
    }
    out
}
fn score<I: IntoIterator<Item = (usize, Option<usize>)>>(name: &str, rows: I) -> [usize; 5] {
    let mut out = [0; 5];
    for (k, p) in rows {
        if k < K {
            match p {
                Some(q) if q == k => out[0] += 1,
                Some(_) => out[1] += 1,
                None => out[2] += 1,
            }
        } else {
            if p.is_none() {
                out[3] += 1
            } else {
                out[4] += 1
            }
        }
    }
    println!(
        "RESULT {name} correct={} wrong={} refuse={} unknown_refuse={} unknown_wrong={}",
        out[0], out[1], out[2], out[3], out[4]
    );
    out
}
fn median(mut x: Vec<f64>) -> f64 {
    x.sort_by(|a, b| a.total_cmp(b));
    x[x.len() / 2]
}
fn main() {
    let ib = Model::fit(&train_images(0, false), &train_images(1, false));
    let mut il = Model::fit(&train_images(0, true), &train_images(1, true));
    il.constrain_negatives(
        (0..6)
            .flat_map(|i| {
                [6, 7]
                    .into_iter()
                    .filter_map(move |k| image_latent(&scene(1, i, k)))
            })
            .collect(),
    );
    let vb = Model::fit(&train_video(0, false), &train_video(1, false));
    let vl = Model::fit(&train_video(0, true), &train_video(1, true));
    for (n, m, expected) in [
        ("image-base", &ib, "0b2d1ca3dd0e068a6a3204431ab2737b"),
        ("image-latent", &il, "92d4a378f80250b268efbdace3b1fad6"),
        ("video-base", &vb, "efc72ce66fada199051041812d1ecdda"),
        ("video-latent", &vl, "89985a7f035a696d04f58fee488d56a1"),
    ] {
        let id = m.digest().content.to_string();
        println!("FROZEN {n} {id}");
        assert_eq!(id, expected, "replay mismatch before held");
    }
    let images: Vec<_> = (0..6)
        .flat_map(|i| {
            [0, 1, 2, 3, 4, 5, 8]
                .into_iter()
                .map(move |k| (k, scene(2, i, k)))
        })
        .collect();
    let videos: Vec<_> = (0..6)
        .flat_map(|i| (0..=4).map(move |k| (k, sequence(2, i, k))))
        .collect();
    assert_eq!(
        score(
            "image-base",
            images.iter().map(|(k, c)| (
                *k,
                ib.decide(baseline(&image(c), Requirement::ImageMeasurements))
            ))
        ),
        [2, 6, 16, 11, 7]
    );
    assert_eq!(
        score(
            "image-latent",
            images.iter().map(|(k, c)| (*k, il.image_consensus(c)))
        ),
        [19, 0, 5, 18, 0]
    );
    assert_eq!(
        score(
            "video-base",
            videos.iter().map(|(k, c)| (
                *k,
                vb.decide(baseline(&video(c), Requirement::TemporalMeasurements))
            ))
        ),
        [0, 0, 24, 6, 0]
    );
    assert_eq!(
        score(
            "video-latent",
            videos
                .iter()
                .map(|(k, c)| (*k, vl.decide(temporal_latent(c))))
        ),
        [22, 0, 2, 6, 0]
    );
    assert_eq!(
        score(
            "video-reference-direction",
            videos.iter().map(|(k, c)| (*k, reference_motion(c)))
        ),
        [24, 0, 0, 6, 0]
    );
    let pb = PackedModel::from(&ib);
    let pi = PackedModel::from(&il);
    let pvb = PackedModel::from(&vb);
    let pt = PackedModel::from(&vl);
    assert_eq!(
        pi.identity.content.to_string(),
        "5f9e04f5bf97ce62d4f4399cfa0beef1"
    );
    let sources: Vec<_> = images
        .iter()
        .map(|(_, c)| Identity::of(&c.data).sha256)
        .collect();
    let mut check = 0;
    for ((_, c), source) in images.iter().zip(&sources) {
        let e = observe_image(c, *source);
        assert_eq!(
            pb.decide(baseline(&e, Requirement::ImageMeasurements)),
            ib.decide(baseline(&e, Requirement::ImageMeasurements))
        );
        assert_eq!(pi.image_consensus(c), il.image_consensus(c));
        if let Some(g) = bind(&e, pi.identity, pi.image_consensus(c)) {
            assert_eq!(g.evidence, e.identity());
            assert_eq!(g.readout, pi.identity);
        }
        assert_ne!(e.identity(), observe_image(c, [77; 32]).identity());
        check += 1;
    }
    for (_, c) in &videos {
        for f in c {
            assert_eq!(center(f), center_reference(f));
        }
        let e = video(c);
        assert_eq!(
            pvb.decide(baseline(&e, Requirement::TemporalMeasurements)),
            vb.decide(baseline(&e, Requirement::TemporalMeasurements))
        );
        assert_eq!(pt.decide(temporal_latent(c)), vl.decide(temporal_latent(c)));
        check += 1;
    }
    for (split, n) in [(0, 12), (1, 6)] {
        for i in 0..n {
            for k in 0..K {
                for f in &sequence(split, i, k) {
                    assert_eq!(center(f), center_reference(f));
                }
                check += 1;
            }
        }
    }
    println!(
        "EXACT replay parity {check}; packed image bytes={} temporal bytes={}",
        pi.centers.iter().map(|r| r.len() * 2).sum::<usize>() + 16,
        pt.centers.iter().map(|r| r.len() * 2).sum::<usize>() + 16
    );
    let reference_id = Identity::of(b"controlled-direction-reference-v1:32-grid:axis-consensus");
    let mut times: [Vec<f64>; 5] = std::array::from_fn(|_| Vec::new());
    for rep in 0..9 {
        for opt in if rep % 2 == 0 {
            [0, 1, 2, 3, 4]
        } else {
            [1, 0, 4, 3, 2]
        } {
            let t = Instant::now();
            let count = if opt < 2 { 900 } else { 600 };
            for i in 0..count {
                if opt < 2 {
                    let j = i % images.len();
                    let c = &images[j].1;
                    let e = black_box(observe_image(c, sources[j]));
                    let q = if opt == 0 {
                        bind(
                            &e,
                            pb.identity,
                            pb.decide(baseline(&e, Requirement::ImageMeasurements)),
                        )
                    } else {
                        bind(&e, pi.identity, pi.image_consensus(c))
                    };
                    black_box(q);
                } else {
                    let c = &videos[i % videos.len()].1;
                    let e = black_box(video(c));
                    let q = if opt == 2 {
                        bind(
                            &e,
                            pvb.identity,
                            pvb.decide(baseline(&e, Requirement::TemporalMeasurements)),
                        )
                    } else if opt == 3 {
                        bind(&e, pt.identity, pt.decide(temporal_latent(c)))
                    } else {
                        bind(&e, reference_id, reference_motion(c))
                    };
                    black_box(q);
                }
            }
            times[opt].push(t.elapsed().as_secs_f64() * 1e6 / count as f64);
        }
    }
    for (i, n) in [
        "image-base",
        "image-latent-packed",
        "video-base",
        "video-latent-packed",
        "video-reference-direction",
    ]
    .iter()
    .enumerate()
    {
        println!(
            "TIMING {n} median_us={:.3} reps={:?}",
            median(times[i].clone()),
            times[i]
        );
    }
}
