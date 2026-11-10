//! Schematic line-art: a frontal bust with one hand in a few handshapes.
//!
//! This is starter artwork, not sign-language illustration. It is drawn to test layout and
//! movement, and every frame still needs a Deaf signer's review.

use rune::Color;
use rune::shape::{LineCap, Path, Shape};
use rune::tok;

pub const VIEW_W: f32 = 300.0;
pub const VIEW_H: f32 = 320.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HandShape {
    Flat,
    Fist,
    Open,
}

#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub hand: HandShape,
    /// Offset in canvas points from the resting position at the belly.
    pub at: [f32; 2],
}

pub fn bust(t: &tok::Theme, pose: Pose) -> Shape {
    add_hand(torso(t), t, pose, 1.0)
}

/// One body with the hand caught along the path, the active pose at full strength.
pub fn trail(t: &tok::Theme, frames: &[Pose], active: usize) -> Shape {
    let mut shape = torso(t);
    let returns = frames.len() > 2 && frames[0].at == frames[frames.len() - 1].at;
    let face = frames.iter().any(|pose| is_face(pose.at[1]));
    let mut path: Vec<Pose> = Vec::new();
    for (i, pose) in frames.iter().enumerate() {
        if i > 0 && !returns && !face {
            let from = frames[i - 1];
            let mid = 0.5;
            path.push(Pose {
                hand: pose.hand,
                at: [
                    from.at[0] + (pose.at[0] - from.at[0]) * mid,
                    from.at[1] + (pose.at[1] - from.at[1]) * mid,
                ],
            });
        }
        path.push(*pose);
    }

    for pose in &path {
        shape = add_hand(shape, t, *pose, 0.18);
    }
    if let Some(pose) = frames.get(active) {
        shape = add_hand(shape, t, *pose, 1.0);
    }
    shape.view_box(VIEW_W, VIEW_H)
}

/// Hands at the face are drawn smaller so they do not cover the head.
fn hand_scale(dy: f32) -> f32 {
    if dy <= -150.0 {
        0.62
    } else if dy <= -90.0 {
        0.8
    } else {
        1.0
    }
}

fn is_face(dy: f32) -> bool {
    dy <= -150.0
}

fn torso(t: &tok::Theme) -> Shape {
    let body = t.text_secondary;
    let head = ellipse([150.0, 74.0], 36.0, 42.0, 64);
    let torso = Path::new()
        .move_to([14.0, 312.0])
        .line_to([18.0, 232.0])
        .quad_to([22.0, 198.0], [46.0, 184.0])
        .line_to([122.0, 148.0])
        .line_to([178.0, 148.0])
        .line_to([254.0, 184.0])
        .quad_to([278.0, 198.0], [282.0, 232.0])
        .line_to([286.0, 312.0]);
    let collar = Path::new()
        .move_to([112.0, 150.0])
        .quad_to([150.0, 178.0], [188.0, 150.0]);

    Shape::new()
        .stroke_with(head, true, 2.5, LineCap::Round, body)
        .stroke_path(&torso, 2.5, LineCap::Round, body)
        .stroke_path(&collar, 1.5, LineCap::Round, t.separator)
        .stroke([[136.0, 114.0], [134.0, 134.0]], 2.5, body)
        .stroke([[164.0, 114.0], [166.0, 134.0]], 2.5, body)
        .line([136.0, 70.0], [143.0, 70.0], 2.0, LineCap::Round, body)
        .line([157.0, 70.0], [164.0, 70.0], 2.0, LineCap::Round, body)
        .line([141.0, 94.0], [159.0, 94.0], 2.0, LineCap::Round, body)
}

fn add_hand(mut shape: Shape, t: &tok::Theme, pose: Pose, alpha: f32) -> Shape {
    let ink = t.text.alpha(alpha);
    let separator = t.text_secondary.alpha(alpha * 0.5);
    let [dx, dy] = pose.at;
    let s = hand_scale(dy);
    shape = match pose.hand {
        HandShape::Flat => flat_hand(shape, dx, dy, s, ink, separator, false),
        HandShape::Open => flat_hand(shape, dx, dy, s, ink, separator, true),
        HandShape::Fist => fist(shape, dx, dy, s, ink),
    };
    shape.view_box(VIEW_W, VIEW_H)
}

/// A palm with four fingers held together, or spread when `open`.
fn flat_hand(
    mut shape: Shape,
    dx: f32,
    dy: f32,
    s: f32,
    ink: Color,
    separator: Color,
    open: bool,
) -> Shape {
    let x = |x: f32| 170.0 + (x - 170.0) * s + dx;
    let y = |y: f32| 330.0 + (y - 330.0) * s + dy;

    if open {
        // Four separate fingers, palm to the left.
        for (i, fy) in [236.0, 248.0, 260.0, 272.0].iter().enumerate() {
            let reach = if i == 1 || i == 2 { 136.0 } else { 130.0 };
            shape = shape.line(
                [x(104.0), y(*fy)],
                [x(reach), y(*fy)],
                9.0,
                LineCap::Round,
                ink,
            );
        }
        let palm = rounded(x(64.0), y(228.0), x(112.0), y(282.0), 10.0);
        shape = shape
            .stroke_path(&palm, 3.0, LineCap::Round, ink)
            .stroke_path(&thumb(x, y), 2.0, LineCap::Round, ink);
        return shape;
    }

    let palm = Path::new()
        .move_to([x(64.0), y(236.0)])
        .line_to([x(108.0), y(230.0)])
        .quad_to([x(130.0), y(226.0)], [x(130.0), y(234.0)])
        .quad_to([x(128.0), y(238.0)], [x(120.0), y(239.0)])
        .quad_to([x(135.0), y(239.0)], [x(135.0), y(247.0)])
        .quad_to([x(134.0), y(251.0)], [x(125.0), y(252.0)])
        .quad_to([x(135.0), y(253.0)], [x(135.0), y(260.0)])
        .quad_to([x(134.0), y(264.0)], [x(125.0), y(265.0)])
        .quad_to([x(132.0), y(265.0)], [x(132.0), y(272.0)])
        .quad_to([x(131.0), y(277.0)], [x(119.0), y(278.0)])
        .line_to([x(64.0), y(272.0)])
        .close();
    shape
        .stroke_path(&palm, 3.0, LineCap::Round, ink)
        .stroke_path(&thumb(x, y), 2.0, LineCap::Round, ink)
        .line(
            [x(120.0), y(239.0)],
            [x(100.0), y(238.0)],
            1.5,
            LineCap::Round,
            separator,
        )
        .line(
            [x(125.0), y(252.0)],
            [x(100.0), y(252.0)],
            1.5,
            LineCap::Round,
            separator,
        )
        .line(
            [x(125.0), y(265.0)],
            [x(100.0), y(265.0)],
            1.5,
            LineCap::Round,
            separator,
        )
}

/// A closed hand: knuckles on the right, thumb resting along the bottom.
fn fist(mut shape: Shape, dx: f32, dy: f32, s: f32, ink: Color) -> Shape {
    let x = |x: f32| 170.0 + (x - 170.0) * s + dx;
    let y = |y: f32| 330.0 + (y - 330.0) * s + dy;
    let palm = rounded(x(64.0), y(232.0), x(116.0), y(280.0), 12.0);
    shape = shape
        .stroke_path(&palm, 3.0, LineCap::Round, ink)
        .stroke_path(&thumb(x, y), 2.0, LineCap::Round, ink);
    for fy in [240.0, 252.0, 264.0] {
        shape = shape.line(
            [x(114.0), y(fy)],
            [x(124.0), y(fy)],
            2.0,
            LineCap::Round,
            ink,
        );
    }
    shape
}

fn thumb(x: impl Fn(f32) -> f32, y: impl Fn(f32) -> f32) -> Path {
    Path::new()
        .move_to([x(70.0), y(272.0)])
        .quad_to([x(72.0), y(286.0)], [x(88.0), y(284.0)])
        .quad_to([x(100.0), y(282.0)], [x(100.0), y(272.0)])
}

fn rounded(x0: f32, y0: f32, x1: f32, y1: f32, r: f32) -> Path {
    Path::new()
        .move_to([x0 + r, y0])
        .line_to([x1 - r, y0])
        .quad_to([x1, y0], [x1, y0 + r])
        .line_to([x1, y1 - r])
        .quad_to([x1, y1], [x1 - r, y1])
        .line_to([x0 + r, y1])
        .quad_to([x0, y1], [x0, y1 - r])
        .line_to([x0, y0 + r])
        .quad_to([x0, y0], [x0 + r, y0])
        .close()
}

pub fn ellipse(center: [f32; 2], rx: f32, ry: f32, n: usize) -> Vec<[f32; 2]> {
    (0..n)
        .map(|i| {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            [center[0] + rx * a.cos(), center[1] + ry * a.sin()]
        })
        .collect()
}
