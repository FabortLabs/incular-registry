//! A vase, a bowl or a cup in three dimensions, made of a few numbers.

use super::super::{
    drawing::{center, fade, filling, scatter, stroke},
    letters::{position, run},
    motion::{Looping, glide},
    theme::Theme,
};
use incular::{
    core::Lerp,
    painting::{GradientStops, RadialGradient},
    prelude::*,
    rendering::{VertexMode, Vertices},
};
use std::{f32::consts::TAU, time::Duration};

/// What the object looks like. Lengths are in centimetres.
#[derive(Clone, Debug, PartialEq)]
pub struct ModelSpec {
    pub height: f32,
    /// How far the wall is from the middle, at even steps from foot to rim.
    pub profile: Vec<f32>,
    pub ribs: u8,
    /// How deep the ribs are, as a part of the radius, up to 0.2.
    pub rib_depth: f32,
    /// How often the ribs go around from foot to rim.
    pub twist: f32,
    pub glaze: Color,
}

/// How many parts of the wall there are over each other, and around.
const TALL: usize = 36;
const AROUND: usize = 72;
/// How thick the wall is.
const WALL: f32 = 0.45;

type Point = [f32; 3];

/// The numbers the surface is made of, as they glide between two objects.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Form {
    height: f32,
    profile: [f32; TALL + 1],
    ribs: f32,
    depth: f32,
    twist: f32,
    /// The new glaze runs down over the old one.
    glaze: [Color; 2],
    poured: f32,
}

impl From<&ModelSpec> for Form {
    fn from(spec: &ModelSpec) -> Self {
        let mut profile = [0.5; TALL + 1];
        for (step, radius) in profile.iter_mut().enumerate() {
            *radius = smooth(&spec.profile, position(step) / position(TALL));
        }
        Self {
            height: spec.height.max(1.0),
            profile,
            ribs: f32::from(spec.ribs),
            depth: if spec.ribs == 0 {
                0.0
            } else {
                spec.rib_depth.clamp(0.0, 0.2)
            },
            twist: spec.twist,
            glaze: [spec.glaze; 2],
            poured: 1.0,
        }
    }
}

impl Lerp for Form {
    fn lerp(&self, other: &Self, t: f32) -> Self {
        let between = |from: f32, to: f32| (to - from).mul_add(t, from);
        let mut profile = other.profile;
        for (radius, from) in profile.iter_mut().zip(&self.profile) {
            *radius = between(*from, *radius);
        }
        // Another number of ribs starts from a smooth wall, or they would
        // tear.
        let same = (self.ribs - other.ribs).abs() < 0.5;
        let (ribs, depth) = if same {
            (other.ribs, between(self.depth, other.depth))
        } else if t < 0.5 {
            (self.ribs, t.mul_add(-2.0, 1.0) * self.depth)
        } else {
            (other.ribs, t.mul_add(2.0, -1.0) * other.depth)
        };
        let (from, to) = (self.glaze[1], other.glaze[1]);
        Self {
            height: between(self.height, other.height),
            profile,
            ribs,
            depth,
            twist: between(self.twist, other.twist),
            glaze: [from, to],
            poured: if from == to { 1.0 } else { t },
        }
    }
}

/// A smooth curve through all of the values, at `along` from 0 to 1.
fn smooth(values: &[f32], along: f32) -> f32 {
    let Some(last) = values.len().checked_sub(1) else {
        return 0.5;
    };
    let along = along.clamp(0.0, 1.0) * position(last);
    let first = (0..last).rfind(|at| position(*at) <= along).unwrap_or(0);
    let part = along - position(first);
    let at = |index: usize| values[index.min(last)];
    let (a, b) = (at(first.saturating_sub(1)), at(first));
    let (c, d) = (at(first + 1), at(first + 2));
    let cubic = part.mul_add(3.0_f32.mul_add(b - c, d - a), 0.0);
    let square = d.mul_add(-1.0, 4.0_f32.mul_add(c, 2.0_f32.mul_add(a, b * -5.0)));
    let slope = part.mul_add(cubic + square, c - a);
    (0.5 * part).mul_add(slope, b).max(0.5)
}

impl Form {
    fn radius(&self, up: f32) -> f32 {
        let along = up.clamp(0.0, 1.0) * position(TALL);
        let first = (0..TALL).rfind(|at| position(*at) <= along).unwrap_or(0);
        let (from, to) = (self.profile[first], self.profile[first + 1]);
        (to - from).mul_add(along - position(first), from)
    }

    /// With ribs, which fade at the foot and the rim.
    fn outside(&self, up: f32, angle: f32) -> f32 {
        let fade = (up * 10.0).min(1.0) * ((1.0 - up) * 9.0).min(1.0);
        let rib = (self.ribs * (self.twist * TAU).mul_add(up, angle)).cos();
        self.radius(up) * (self.depth * fade).mul_add(rib, 1.0)
    }

    /// Rings of points: up the outside, over the rim, and down inside.
    fn rings(&self) -> Vec<[Point; AROUND]> {
        const RIM: usize = 4;
        const INSIDE: usize = 14;
        let ring = |at: &dyn Fn(f32) -> (f32, f32)| {
            let mut ring = [[0.0; 3]; AROUND];
            for (step, point) in ring.iter_mut().enumerate() {
                let angle = position(step) / position(AROUND) * TAU;
                let ((sin, cos), (radius, y)) = (angle.sin_cos(), at(angle));
                *point = [cos * radius, y, sin * radius];
            }
            ring
        };
        let mut rings = vec![ring(&|_| (0.0, 0.0))];
        for step in 0..=TALL {
            let up = position(step) / position(TALL);
            rings.push(ring(&|angle| (self.outside(up, angle), up * self.height)));
        }
        let rim = self.radius(1.0);
        for step in 1..=RIM {
            let (sin, cos) = (position(step) / position(RIM) * TAU / 2.0).sin_cos();
            let radius = (WALL / 2.0).mul_add(cos - 1.0, rim);
            let y = (WALL * 0.55).mul_add(sin, self.height);
            rings.push(ring(&|_| (radius, y)));
        }
        let floor = WALL * 1.6 / self.height;
        for step in 1..=INSIDE {
            let up = (position(step) / position(INSIDE)).mul_add(floor - 1.0, 1.0);
            let radius = (self.radius(up) - WALL).max(0.2);
            rings.push(ring(&|_| (radius, up * self.height)));
        }
        rings.push(ring(&|_| (0.0, WALL * 1.6)));
        rings
    }

    /// The colour of the glaze at a point.
    fn color(&self, [x, y, z]: Point) -> Color {
        let [old, new] = self.glaze;
        if self.poured >= 1.0 {
            return new;
        }
        let turn = z.atan2(x);
        // Thin runs hurry ahead, each at its own pace.
        let runs = (turn.mul_add(11.0, (turn * 3.0).sin() * 1.6).sin()).midpoint(1.0);
        let pace = turn.mul_add(4.0, 0.8).sin() * (turn * 2.0).sin();
        let ahead = runs.powi(5) * pace.mul_add(0.55, 0.45) * 0.24;
        let level = self.poured.mul_add(-1.4, 1.1) - ahead;
        let new_part = ((y / self.height - level) * 40.0).clamp(0.0, 1.0);
        old.lerp_unclamped(new, new_part)
    }
}

/// The triangles of the object, as a binary STL file for a 3D printer: in
/// millimetres, with Z up.
#[must_use]
pub fn stl(spec: &ModelSpec) -> Vec<u8> {
    let rings = Form::from(spec).rings();
    let mut triangles: Vec<[Point; 3]> = Vec::new();
    for pair in rings.windows(2) {
        for step in 0..AROUND {
            let next = (step + 1) % AROUND;
            let [a, b] = [pair[0][step], pair[0][next]];
            let [c, d] = [pair[1][step], pair[1][next]];
            triangles.extend([[a, c, b], [b, c, d]]);
        }
    }
    // The rings around the two middles are points, whose triangles are flat.
    triangles.retain(|corners| length(normal(*corners)) > f32::EPSILON);
    let mut file = vec![0; 80];
    let count = u32::try_from(triangles.len()).unwrap_or(u32::MAX);
    file.extend(count.to_le_bytes());
    for corners in triangles {
        let corners = corners.map(|[x, y, z]| [x * 10.0, z * -10.0, y * 10.0]);
        let across = normal(corners);
        let across = across.map(|side| side / length(across));
        for value in std::iter::once(across).chain(corners).flatten() {
            file.extend(value.to_le_bytes());
        }
        file.extend([0; 2]);
    }
    file
}

fn less(one: Point, other: Point) -> Point {
    [one[0] - other[0], one[1] - other[1], one[2] - other[2]]
}

fn cross(one: Point, other: Point) -> Point {
    [
        one[1].mul_add(other[2], -(one[2] * other[1])),
        one[2].mul_add(other[0], -(one[0] * other[2])),
        one[0].mul_add(other[1], -(one[1] * other[0])),
    ]
}

fn length([x, y, z]: Point) -> f32 {
    x.hypot(y).hypot(z)
}

fn normal([a, b, c]: [Point; 3]) -> Point {
    cross(less(b, a), less(c, a))
}

/// Shows an object that turns. It can be dragged around, and it glides to
/// another `spec`. As large as its parent.
#[derive(Clone, Debug)]
pub struct TurnedModel {
    label: String,
    spec: ModelSpec,
    ruler: bool,
}

impl TurnedModel {
    /// `label` says what it is, for assistive technology.
    #[must_use]
    pub fn new(label: impl Into<String>, spec: ModelSpec) -> Self {
        Self {
            label: label.into(),
            spec,
            ruler: false,
        }
    }

    /// Writes the height next to the object.
    #[must_use]
    pub const fn ruler(mut self, shown: bool) -> Self {
        self.ruler = shown;
        self
    }

    fn build(&self, dragged: &Signal<Offset>, theme: &Theme) -> Widget {
        /// How long it takes until the cloud has become an object.
        const BUILD: Duration = Duration::from_millis(3_200);
        const CHANGE: Duration = Duration::from_millis(1_200);
        let form = Form::from(&self.spec);
        let (ink, ruler) = (theme.foreground, self.ruler);
        let turned = dragged.clone();
        let model = run(1.0, BUILD, move |built| {
            let turned = turned.clone();
            glide(form, form, CHANGE, move |form| {
                let turned = turned.clone();
                Looping::new(Duration::from_secs(25), move |phase| {
                    let by = turned.get();
                    let view = View {
                        form,
                        spin: phase.mul_add(TAU, by.x),
                        tilt: by.y,
                        built,
                        ink,
                        ruler,
                    };
                    filling(view, draw)
                })
                .into()
            })
        });
        let dragged = dragged.clone();
        let model = GestureDetector::new(model)
            .on_pan_update(move |event| {
                dragged.update(|by| {
                    by.x = event.delta.x.mul_add(-0.011, by.x);
                    by.y = event.delta.y.mul_add(0.006, by.y).clamp(0.0, 0.9);
                });
            })
            .exclude_from_semantics(true);
        let height = format!("{:.0} cm tall", self.spec.height);
        let words = Text::new(format!("{:.0} cm", self.spec.height))
            .style(Theme::small(theme.muted_foreground));
        let words: Option<Widget> = self.ruler.then(|| {
            let words = Align::new(Alignment::CENTER_RIGHT, words);
            let words = Padding::new(EdgeInsets::only(0.0, 0.0, 28.0, 0.0), words);
            Positioned::fill(IgnorePointer::new(words)).into()
        });
        let layers = Stack::new(std::iter::once(Positioned::fill(model).into()).chain(words));
        Semantics::new(incular::widgets::ExcludeSemantics::new(layers))
            .role(SemanticRole::Image)
            .label(self.label.clone())
            .description(height)
            .into()
    }
}

impl From<TurnedModel> for Widget {
    fn from(value: TurnedModel) -> Self {
        // Seen a little from above.
        let start = || Signal::new(Offset::new(0.0, 0.3));
        Self::with_mounted_value(start, move |dragged, context| {
            value.build(dragged, &Theme::of(context))
        })
    }
}

#[derive(PartialEq)]
struct View {
    form: Form,
    spin: f32,
    tilt: f32,
    built: f32,
    ink: Color,
    ruler: bool,
}

/// From centimetres to the screen. The last number is how far away it is.
struct Camera {
    middle: Offset,
    half: f32,
    scale: f32,
    spin: (f32, f32),
    tilt: (f32, f32),
}

impl Camera {
    fn new(view: &View, size: Size) -> Self {
        let widest = view.form.profile.iter().copied().fold(1.0, f32::max);
        let widest = widest * (1.0 + view.form.depth);
        let scale = (size.height * 0.66 / view.form.height).min(size.width * 0.34 / widest);
        Self {
            middle: center(size),
            half: view.form.height / 2.0,
            scale,
            spin: view.spin.sin_cos(),
            tilt: view.tilt.sin_cos(),
        }
    }

    fn turn(&self, [x, y, z]: Point) -> Point {
        let ((sin, cos), (dip, level)) = (self.spin, self.tilt);
        let (x, z) = (x.mul_add(cos, -(z * sin)), x.mul_add(sin, z * cos));
        [x, y.mul_add(level, -(z * dip)), y.mul_add(dip, z * level)]
    }

    fn see(&self, [x, y, z]: Point) -> (Offset, f32) {
        /// How far away it is looked at from, in heights of the object.
        const FAR: f32 = 5.0;
        let [x, y, z] = self.turn([x, y - self.half, z]);
        let far = self.half * 2.0 * FAR;
        let near = self.scale * far / (far - z);
        (
            Offset::new(
                x.mul_add(near, self.middle.x),
                y.mul_add(-near, self.middle.y),
            ),
            z,
        )
    }
}

fn draw(view: &View, canvas: &mut Canvas, size: Size) {
    let camera = Camera::new(view, size);
    let built = ((view.built - 0.25) / 0.7).clamp(0.0, 1.0);
    let foot = camera.see([0.0; 3]).0;
    let wide = view.form.radius(0.15) * camera.scale * 1.9;
    let shadow = [0.3 * built, 0.0].map(|dark| fade(Color::BLACK, dark));
    canvas.save();
    canvas.translate(foot.x, foot.y);
    canvas.scale_non_uniform(1.0, view.tilt.sin().max(0.08));
    let shadow = RadialGradient::new(Offset::ZERO, wide, GradientStops::even(&shadow));
    canvas.draw_circle(Offset::ZERO, wide, &Paint::new().brush(shadow));
    canvas.restore();
    if built > 0.0
        && let Some(mesh) = mesh(view, &camera, built)
    {
        // It only fails for a mesh without colours.
        let drawn = canvas.draw_colored_vertices(&mesh, 1.0);
        debug_assert!(drawn.is_ok(), "the mesh has colours");
    }
    if view.built < 1.0 {
        cloud(view, &camera, canvas);
    }
    if view.ruler && view.built >= 1.0 {
        let x = size.width - 20.0;
        let (top, foot) = (camera.see([0.0, view.form.height, 0.0]).0.y, foot.y);
        let line = stroke(fade(view.ink, 0.3), 1.0);
        canvas.draw_line(Offset::new(x, top), Offset::new(x, foot), &line);
        for y in [top, foot] {
            canvas.draw_line(Offset::new(x - 5.0, y), Offset::new(x, y), &line);
        }
    }
}

/// The sides that face the eye, the farthest first. Up to `built` of the
/// height is there.
fn mesh(view: &View, camera: &Camera, built: f32) -> Option<Vertices> {
    /// Where the light comes from.
    const LIGHT: Point = [-0.43, 0.64, 0.64];
    let level = built * (view.form.height + WALL);
    let rings = view.form.rings();
    let last = rings.len().checked_sub(1)?;
    let corner = |row: usize, step: usize| {
        let step = step % AROUND;
        let (up, down) = ((row + 1).min(last), row.saturating_sub(1));
        let along = less(rings[up][step], rings[down][step]);
        let around = less(
            rings[row][(step + 1) % AROUND],
            rings[row][(step + AROUND - 1) % AROUND],
        );
        let mut across = camera.turn(cross(along, around));
        let long = length(across);
        if long <= f32::EPSILON {
            across = camera.turn([0.0, if row == 0 { -1.0 } else { 1.0 }, 0.0]);
        } else {
            across = across.map(|side| side / long);
        }
        let facing = across[0].mul_add(LIGHT[0], across[1].mul_add(LIGHT[1], across[2] * LIGHT[2]));
        // Halfway between the light and the eye.
        let shine = across[0].mul_add(-0.24, across[1].mul_add(0.35, across[2] * 0.905));
        let shine = shine.max(0.0).powi(40) * 0.5;
        let rim = (1.0 - across[2].abs()).powi(3) * 0.12;
        let inside = if row > TALL + 5 { 0.62 } else { 1.0 };
        let point = rings[row][step];
        let light = facing.max(0.0).mul_add(0.72, 0.34) * inside;
        let color = Color::BLACK.lerp_unclamped(view.form.color(point), light.min(1.0));
        let bright = shine.mul_add(inside, rim).clamp(0.0, 1.0);
        let color = color.lerp_unclamped(Color::WHITE, bright);
        // What is not there yet is as high as what is.
        let [x, y, z] = point;
        let (place, near) = camera.see([x, y.min(level), z]);
        (place, near, color)
    };
    let corners: Vec<Vec<(Offset, f32, Color)>> = (0..=last)
        .map(|row| (0..=AROUND).map(|step| corner(row, step)).collect())
        .collect();
    let mut sides = Vec::new();
    for row in 0..last {
        let lowest = rings[row][0][1].min(rings[row + 1][0][1]);
        if lowest > level {
            continue;
        }
        for step in 0..AROUND {
            let four = [
                corners[row][step],
                corners[row][step + 1],
                corners[row + 1][step + 1],
                corners[row + 1][step],
            ];
            let (one, two) = (four[2].0, four[3].0);
            let across = Offset::new(one.x - four[0].0.x, one.y - four[0].0.y);
            let along = Offset::new(two.x - four[1].0.x, two.y - four[1].0.y);
            let faces = across.x.mul_add(along.y, -(across.y * along.x));
            // While it grows the far wall is seen from inside.
            if faces < 0.0 && built >= 1.0 {
                continue;
            }
            let near: f32 = four.iter().map(|corner| corner.1).sum();
            sides.push((near, four));
        }
    }
    sides.sort_by(|one, other| one.0.total_cmp(&other.0));
    let corners = sides
        .iter()
        .flat_map(|(_, [a, b, c, d])| [a, b, c, a, c, d]);
    let (places, colors): (Vec<Offset>, Vec<Color>) =
        corners.map(|(place, _, color)| (*place, *color)).unzip();
    let mesh = Vertices::new(VertexMode::Triangles, &places, None).ok()?;
    mesh.with_colors(&colors).ok()
}

/// Points that fly in and settle where the wall is going to be.
fn cloud(view: &View, camera: &Camera, canvas: &mut Canvas) {
    const POINTS: u16 = 900;
    let shown = (view.built * 8.0).min(1.0) * 0.7;
    for index in 0..POINTS {
        let [a, b, c, d] = [0, 1, 2, 3].map(|part| scatter(index.wrapping_mul(4) + part));
        let up = a;
        let landed = (d.mul_add(-0.15, up.mul_add(-0.75, view.built * 1.5)) / 0.4).clamp(0.0, 1.0);
        let landed = landed * landed * landed.mul_add(-2.0, 3.0);
        let there = ((view.built - 0.25) / 0.7 - up) * 12.0;
        let light = shown * (1.0 - there.clamp(0.0, 1.0));
        if light < 0.02 {
            continue;
        }
        let angle = b.mul_add(TAU, (1.0 - landed) * 2.4);
        let far = view.form.height * c.sqrt().mul_add(0.5, 0.08);
        let radius = (view.form.outside(up, angle) - far).mul_add(landed, far);
        let high = (d - 0.5).mul_add(1.0 - landed, up) * view.form.height;
        let (sin, cos) = angle.sin_cos();
        let (place, _) = camera.see([cos * radius, high, sin * radius]);
        let paint = Paint::new().color(fade(view.ink, light));
        canvas.draw_circle(place, d.mul_add(0.5, 0.8), &paint);
    }
}

// Adapted from Kokonut UI, <https://github.com/kokonut-labs/kokonutui>, under the MIT License:
//
// Copyright (c) 2025 kokonutUI
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to
// deal in the Software without restriction, including without limitation the
// rights to use, copy, modify, merge, publish, distribute, sublicense, and/or
// sell copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in
// all copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
// FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS
// IN THE SOFTWARE.
