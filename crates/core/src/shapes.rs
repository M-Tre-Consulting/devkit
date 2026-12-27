// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

//! Material 3 Expressive shapes and the shape-morphing loading indicator.
//!
//! The polygons are the ones in AndroidX `MaterialShapes.kt`. Each is sampled as a radius per
//! angle, which makes morphing between any two a plain interpolation.

use std::f32::consts::{PI, TAU};
use std::fmt::Write;
use std::sync::OnceLock;

const SAMPLES: usize = 96;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    SoftBurst,
    Cookie9,
    Pentagon,
    Pill,
    Sunny,
    Cookie4,
    Oval,
    Clover4,
    Gem,
    Cookie6,
}

impl Shape {
    pub const ALL: [Shape; 10] = [
        Shape::SoftBurst,
        Shape::Cookie9,
        Shape::Pentagon,
        Shape::Pill,
        Shape::Sunny,
        Shape::Cookie4,
        Shape::Oval,
        Shape::Clover4,
        Shape::Gem,
        Shape::Cookie6,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Shape::SoftBurst => "soft_burst",
            Shape::Cookie9 => "cookie_9",
            Shape::Pentagon => "pentagon",
            Shape::Pill => "pill",
            Shape::Sunny => "sunny",
            Shape::Cookie4 => "cookie_4",
            Shape::Oval => "oval",
            Shape::Clover4 => "clover_4",
            Shape::Gem => "gem",
            Shape::Cookie6 => "cookie_6",
        }
    }

    /// Polygon as `(x, y, corner radius)`.
    fn polygon(self) -> Vec<[f32; 3]> {
        match self {
            Shape::SoftBurst => repeat(&[[0.193, 0.277, 0.053], [0.176, 0.055, 0.053]], 10, false),
            Shape::Cookie9 => star(9, 0.8, 0.5),
            Shape::Pentagon => {
                repeat(&[[0.5, -0.009, 0.172], [1.03, 0.365, 0.164], [0.828, 0.97, 0.169]], 1, true)
            }
            Shape::Pill => repeat(&[[0.961, 0.039, 0.426], [1.001, 0.428, 0.0], [1.0, 0.609, 1.0]], 2, true),
            Shape::Sunny => star(8, 0.8, 0.15),
            Shape::Cookie4 => repeat(&[[1.237, 1.236, 0.258], [0.5, 0.918, 0.233]], 4, false),
            Shape::Oval => (0..60)
                .map(|i| {
                    let (s, c) = (i as f32 / 60.0 * TAU).sin_cos();
                    let (x, y) = (c, s * 0.64);
                    let (rs, rc) = (-PI / 4.0).sin_cos();
                    [x * rc - y * rs, x * rs + y * rc, 0.0]
                })
                .collect(),
            Shape::Clover4 => repeat(&[[0.5, 0.074, 0.0], [0.725, -0.099, 0.476]], 4, true),
            Shape::Gem => repeat(
                &[[0.499, 1.023, 0.241], [-0.005, 0.792, 0.208], [0.073, 0.258, 0.228], [0.433, 0.0, 0.491]],
                1,
                true,
            ),
            Shape::Cookie6 => repeat(&[[0.723, 0.884, 0.394], [0.5, 1.099, 0.398]], 6, false),
        }
    }

    /// Radius per angle (clockwise from +x), scaled so the shape spans one unit.
    fn radii(self) -> &'static [f32; SAMPLES] {
        static CACHE: OnceLock<Vec<[f32; SAMPLES]>> = OnceLock::new();
        &CACHE.get_or_init(|| Shape::ALL.iter().map(|s| sample(&rounded(&s.polygon()))).collect())[self as usize]
    }

    /// The shape as a standalone SVG document.
    pub fn svg(self) -> String {
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"96\" height=\"96\" viewBox=\"0 0 100 100\"><path d=\"{}\"/></svg>\n",
            path(self.radii(), 0.0)
        )
    }
}

fn star(points: usize, inner: f32, rounding: f32) -> Vec<[f32; 3]> {
    (0..points * 2)
        .map(|i| {
            let r = if i % 2 == 0 { 1.0 } else { inner };
            let (s, c) = (PI / points as f32 * i as f32 - PI / 2.0).sin_cos();
            [r * c, r * s, rounding]
        })
        .collect()
}

/// `doRepeat` of MaterialShapes.kt, moved so that the centre is the origin.
fn repeat(points: &[[f32; 3]], reps: usize, mirror: bool) -> Vec<[f32; 3]> {
    let polar: Vec<(f32, f32, f32)> =
        points.iter().map(|p| ((p[1] - 0.5).atan2(p[0] - 0.5), (p[0] - 0.5).hypot(p[1] - 0.5), p[2])).collect();
    let place = |angle: f32, (_, distance, r): (f32, f32, f32)| [angle.cos() * distance, angle.sin() * distance, r];
    let mut out = Vec::new();
    let sections = if mirror { reps * 2 } else { reps };
    let section = TAU / sections as f32;
    for rep in 0..sections {
        let flipped = mirror && rep % 2 == 1;
        for index in 0..polar.len() {
            let i = if flipped { polar.len() - 1 - index } else { index };
            if flipped && i == 0 {
                continue;
            }
            let base = if flipped { section - polar[i].0 + 2.0 * polar[0].0 } else { polar[i].0 };
            out.push(place(section * rep as f32 + base, polar[i]));
        }
    }
    out
}

/// Replace corners with arcs, shrinking them where two would overlap on one side.
fn rounded(points: &[[f32; 3]]) -> Vec<[f32; 2]> {
    let n = points.len();
    let at = |i: usize| [points[i % n][0], points[i % n][1]];
    let direction = |a: [f32; 2], b: [f32; 2]| {
        let length = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-6);
        ([(b[0] - a[0]) / length, (b[1] - a[1]) / length], length)
    };
    // Distance from the corner at which a full-size arc would start.
    let cuts: Vec<f32> = (0..n)
        .map(|i| {
            let (d0, _) = direction(at(i), at(i + n - 1));
            let (d1, _) = direction(at(i), at(i + 1));
            let cos = d0[0] * d1[0] + d0[1] * d1[1];
            let sin = (1.0 - cos * cos).max(0.0).sqrt();
            if sin > 1e-3 { points[i][2] * (cos + 1.0) / sin } else { 0.0 }
        })
        .collect();
    let mut out = Vec::new();
    for i in 0..n {
        let p = at(i);
        let ratio = |other: usize, length: f32| (length / (cuts[i] + cuts[other % n]).max(1e-6)).min(1.0);
        let (d0, l0) = direction(p, at(i + n - 1));
        let (d1, l1) = direction(p, at(i + 1));
        let cut = cuts[i] * ratio(i + n - 1, l0).min(ratio(i + 1, l1));
        if cut < 1e-4 {
            out.push(p);
            continue;
        }
        let half = ((d0[0] * d1[0] + d0[1] * d1[1]).clamp(-1.0, 1.0).acos()) / 2.0;
        let bisector = direction([0.0; 2], [d0[0] + d1[0], d0[1] + d1[1]]).0;
        let radius = cut * half.tan();
        let center = [p[0] + bisector[0] * cut / half.cos(), p[1] + bisector[1] * cut / half.cos()];
        let start = (p[1] + d0[1] * cut - center[1]).atan2(p[0] + d0[0] * cut - center[0]);
        let end = (p[1] + d1[1] * cut - center[1]).atan2(p[0] + d1[0] * cut - center[0]);
        let sweep = (end - start + PI).rem_euclid(TAU) - PI;
        for k in 0..=12 {
            let (s, c) = (start + sweep * k as f32 / 12.0).sin_cos();
            out.push([center[0] + radius * c, center[1] + radius * s]);
        }
    }
    out
}

fn sample(outline: &[[f32; 2]]) -> [f32; SAMPLES] {
    // Centre on the bounding box and scale the longer side to one unit.
    let bound = |axis: usize| {
        let values = outline.iter().map(|p| p[axis]);
        (values.clone().fold(f32::MAX, f32::min), values.fold(f32::MIN, f32::max))
    };
    let ((x0, x1), (y0, y1)) = (bound(0), bound(1));
    let scale = 1.0 / (x1 - x0).max(y1 - y0);
    let points: Vec<[f32; 2]> =
        outline.iter().map(|p| [(p[0] - (x0 + x1) / 2.0) * scale, (p[1] - (y0 + y1) / 2.0) * scale]).collect();
    std::array::from_fn(|i| {
        let (dy, dx) = (i as f32 / SAMPLES as f32 * TAU).sin_cos();
        let mut radius = 0.0f32;
        for k in 0..points.len() {
            let (a, b) = (points[k], points[(k + 1) % points.len()]);
            let e = [b[0] - a[0], b[1] - a[1]];
            let det = e[0] * dy - e[1] * dx;
            if det.abs() < 1e-9 {
                continue;
            }
            let along = (a[1] * dx - a[0] * dy) / det;
            if (-1e-4..=1.0001).contains(&along) {
                radius = radius.max((a[0] + e[0] * along) * dx + (a[1] + e[1] * along) * dy);
            }
        }
        radius
    })
}

/// Smooth closed path through the samples, in a 100 by 100 box.
fn path(radii: &[f32; SAMPLES], rotation: f32) -> String {
    let point = |i: usize| {
        let (s, c) = (i as f32 / SAMPLES as f32 * TAU + rotation).sin_cos();
        let r = radii[i % SAMPLES] * 100.0;
        (50.0 + r * c, 50.0 + r * s)
    };
    let middle = |a: (f32, f32), b: (f32, f32)| ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
    let start = middle(point(0), point(1));
    let mut out = String::with_capacity(SAMPLES * 26);
    let _ = write!(out, "M{:.2} {:.2}", start.0, start.1);
    for i in 1..=SAMPLES {
        let (p, m) = (point(i), middle(point(i), point(i + 1)));
        let _ = write!(out, "Q{:.2} {:.2} {:.2} {:.2}", p.0, p.1, m.0, m.1);
    }
    out.push('Z');
    out
}

/// Outline of the indeterminate `LoadingIndicator` after `ms` milliseconds: the seven shapes of
/// the Compose component, a morph every 650 ms on a spring (damping 0.6, stiffness 200), a
/// quarter turn per morph and one full turn every 4666 ms.
pub fn loading_indicator(ms: f32) -> String {
    const SEQUENCE: [Shape; 7] =
        [Shape::SoftBurst, Shape::Cookie9, Shape::Pentagon, Shape::Pill, Shape::Sunny, Shape::Cookie4, Shape::Oval];
    const INTERVAL: f32 = 650.0;
    let step = (ms / INTERVAL).floor();
    let t = (ms - step * INTERVAL) / 1000.0;
    let (omega, zeta) = (200f32.sqrt(), 0.6f32);
    let damped = omega * (1.0 - zeta * zeta).sqrt();
    let progress =
        1.0 - (-zeta * omega * t).exp() * ((damped * t).cos() + zeta * omega / damped * (damped * t).sin());
    let from = SEQUENCE[step as usize % SEQUENCE.len()].radii();
    let to = SEQUENCE[(step as usize + 1) % SEQUENCE.len()].radii();
    // Rotated with the outline itself, so corners travel instead of cross-fading.
    let radii = std::array::from_fn(|i| (from[i] + (to[i] - from[i]) * progress).max(0.05));
    path(&radii, (ms / 4666.0).fract() * TAU + (step + progress) * PI / 2.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shapes_fill_their_box() {
        for shape in Shape::ALL {
            let radii = shape.radii();
            assert!(radii.iter().all(|r| (0.2..=0.75).contains(r)), "{shape:?}: {radii:?}");
        }
        // Nine lobes repeat every 40 degrees; four every 90.
        let clover = Shape::Clover4.radii();
        for i in 0..SAMPLES {
            assert!((clover[i] - clover[(i + SAMPLES / 4) % SAMPLES]).abs() < 0.02);
        }
    }

    #[test]
    fn loading_indicator_is_continuous() {
        let numbers = |s: String| -> Vec<f32> {
            s.split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-')).filter_map(|n| n.parse().ok()).collect()
        };
        for ms in (0..9000).step_by(16) {
            let (a, b) = (numbers(loading_indicator(ms as f32)), numbers(loading_indicator(ms as f32 + 16.0)));
            assert_eq!(a.len(), b.len());
            let jump = a.iter().zip(&b).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
            assert!(jump < 16.0, "{jump} at {ms} ms");
        }
    }
}
