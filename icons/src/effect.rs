//! SVG filters as drawings. A drawing has no pixels to filter, so a blur is
//! a mask of nested outlines that fade from the inside of a shape to well
//! outside it, and the rest is colours, masks and moves. What is left out,
//! like blending other than normal, shows when icons are compared.

use crate::{
    convert::real,
    icon::{Clip, Fill, Join, Layer, Linear, Mask, Paint, Part, Radial, Stroke, Tint},
    number::Precision,
    path,
};
use resvg::{
    tiny_skia::{Path, Transform},
    usvg::{
        Group,
        filter::Filter,
        filtra_types::{
            Color, ColorInterpolation, ColorMatrix, CompositeOperator, Input, MorphologyOperator,
            Primitive, TransferFunction,
        },
    },
};

/// Outlines on each side of an edge that a blur fades across.
const STEPS: u8 = 8;
/// How many standard deviations a blur reaches.
const REACH: f32 = 2.4;

const WHITE: Tint = Tint::Color(0xffff_ffff);
const BLACK: Tint = Tint::Color(0x0000_00ff);

/// Where a filter works.
#[derive(Clone, Debug)]
struct Area {
    /// All that a filter can change, as a shape.
    shape: Path,
    precision: Precision,
}

impl Area {
    fn filled(&self, tint: Tint) -> Part {
        Part::Fill(Fill {
            path: path::write(&self.shape, self.precision),
            even_odd: false,
            paint: Paint::Tint(tint),
        })
    }
}

/// `parts` through `filter`.
#[must_use]
pub fn filtered(
    parts: Vec<Part>,
    filter: &Filter,
    transform: Transform,
    precision: Precision,
) -> Vec<Part> {
    let rect = filter.rect();
    let Some(shape) = resvg::tiny_skia::PathBuilder::from_rect(rect.to_rect()).transform(transform)
    else {
        return parts;
    };
    let mut effects = Effects {
        area: Area { shape, precision },
        transform,
        scale: transform
            .sx
            .mul_add(transform.sy, -(transform.kx * transform.ky))
            .abs()
            .sqrt(),
        results: Vec::new(),
        sharp: None,
    };
    for node in filter.nodes() {
        let inputs = node
            .inputs
            .iter()
            .map(|input| match input {
                Input::SourceGraphic => parts.clone(),
                Input::SourceAlpha => tinted(parts.clone(), &|tint| flat(tint, [0.0; 3])),
                Input::Result(index) => effects.results.get(*index).cloned().unwrap_or_default(),
            })
            .collect();
        let result = effects.primitive(&node.primitive, inputs, node.color_interpolation);
        effects.results.push(result);
    }
    effects.results.pop().unwrap_or(parts)
}

struct Effects {
    area: Area,
    transform: Transform,
    scale: f32,
    results: Vec<Vec<Part>>,
    /// What was blurred last.
    sharp: Option<Vec<Part>>,
}

impl Effects {
    fn primitive(
        &mut self,
        primitive: &Primitive<Group>,
        inputs: Vec<Vec<Part>>,
        space: ColorInterpolation,
    ) -> Vec<Part> {
        let mut inputs = inputs.into_iter();
        let mut input = || inputs.next().unwrap_or_default();
        match primitive {
            Primitive::Flood(flood) => {
                vec![
                    self.area
                        .filled(color(flood.color.with_opacity(flood.opacity))),
                ]
            }
            Primitive::Offset(offset) => self.moved(input(), offset.dx, offset.dy),
            Primitive::GaussianBlur(blur) => {
                let deviation = blur.std_dev_x.midpoint(blur.std_dev_y) * self.scale;
                let source = input();
                self.sharp = Some(source.clone());
                blurred(source, deviation, &self.area)
            }
            Primitive::DropShadow(shadow) => {
                let source = input();
                let deviation = shadow.std_dev_x.midpoint(shadow.std_dev_y) * self.scale;
                let Color { r, g, b, a } = shadow.color;
                let shade = tinted(source.clone(), &|tint| {
                    faded(flat(tint, [r, g, b]), a * shadow.opacity)
                });
                let shade = self.moved(shade, shadow.dx, shadow.dy);
                over(source, blurred(shade, deviation, &self.area))
            }
            // What is nearly opaque becomes opaque and the rest nothing, which
            // sharpens a blur again.
            Primitive::ColorMatrix(ColorMatrix::Matrix(matrix)) if matrix[19] < -1.0 => {
                self.sharp.clone().unwrap_or_else(input)
            }
            Primitive::ColorMatrix(ColorMatrix::Matrix(matrix)) => {
                let linear = space != ColorInterpolation::Srgb;
                tinted(input(), &|tint| matrixed(tint, matrix, linear))
            }
            Primitive::ComponentTransfer(transfer) => {
                let channels = [
                    &transfer.red,
                    &transfer.green,
                    &transfer.blue,
                    &transfer.alpha,
                ];
                let mut matrix = [0.0; 20];
                for (index, channel) in channels.into_iter().enumerate() {
                    let (slope, intercept) = match channel {
                        TransferFunction::Linear { slope, intercept } => (*slope, *intercept),
                        _ => (1.0, 0.0),
                    };
                    matrix[index * 6] = slope;
                    matrix[index * 5 + 4] = intercept;
                }
                let linear = space != ColorInterpolation::Srgb;
                tinted(input(), &|tint| matrixed(tint, &matrix, linear))
            }
            Primitive::Merge(_) => inputs.flatten().collect(),
            Primitive::Blend(_) => {
                let top = input();
                over(top, input())
            }
            Primitive::Composite(composite) => {
                let first = input();
                self.composite(composite.operator, first, input())
            }
            Primitive::Morphology(morphology) => {
                let radius = morphology.radius_x.midpoint(morphology.radius_y) * self.scale;
                let grow = match morphology.operator {
                    MorphologyOperator::Dilate => radius,
                    MorphologyOperator::Erode => -radius,
                };
                input()
                    .into_iter()
                    .map(|part| grown(part, grow, &self.area))
                    .collect()
            }
            _ => input(),
        }
    }

    fn moved(&self, parts: Vec<Part>, dx: f32, dy: f32) -> Vec<Part> {
        let Transform { sx, kx, ky, sy, .. } = self.transform;
        let real = |value| real(self.area.precision, value);
        let dx = (real(sx.mul_add(dx, kx * dy)), real(ky.mul_add(dx, sy * dy)));
        if dx == (0.0, 0.0) || parts.is_empty() {
            return parts;
        }
        vec![Part::Layer(Layer {
            parts,
            transform: Some([1.0, 0.0, 0.0, 1.0, dx.0, dx.1]),
            ..Layer::default()
        })]
    }

    fn composite(
        &self,
        operator: CompositeOperator,
        first: Vec<Part>,
        second: Vec<Part>,
    ) -> Vec<Part> {
        match operator {
            CompositeOperator::Over | CompositeOperator::Lighter => over(first, second),
            CompositeOperator::In => within(first, second),
            CompositeOperator::Out => self.without(first, second),
            CompositeOperator::Atop => {
                let top = within(first, second.clone());
                over(top, second)
            }
            CompositeOperator::Xor => {
                let top = self.without(first.clone(), second.clone());
                over(top, self.without(second, first))
            }
            CompositeOperator::Arithmetic { k1, k2, k3, k4 } => {
                let factors = [k1, k2, k3, k4].map(|factor| (factor * 100.0).round());
                match factors {
                    [100.0, 0.0, 0.0, 0.0] => within(first, second),
                    [0.0, 100.0, 100.0, 0.0] => over(first, second),
                    [0.0, 100.0, -100.0, 0.0] => self.without(first, second),
                    [0.0, -100.0, 100.0, 0.0] => self.without(second, first),
                    _ => over(first, second),
                }
            }
        }
    }

    /// `parts` where `hole` is not.
    fn without(&self, parts: Vec<Part>, hole: Vec<Part>) -> Vec<Part> {
        let mut mask = vec![self.area.filled(WHITE)];
        mask.extend(tinted(hole, &|tint| flat(tint, [0.0; 3])));
        masked(parts, mask, true)
    }
}

fn over(top: Vec<Part>, mut below: Vec<Part>) -> Vec<Part> {
    below.extend(top);
    below
}

fn within(parts: Vec<Part>, mask: Vec<Part>) -> Vec<Part> {
    masked(parts, mask, false)
}

fn masked(parts: Vec<Part>, mask: Vec<Part>, luminance: bool) -> Vec<Part> {
    if parts.is_empty() || mask.is_empty() {
        return Vec::new();
    }
    vec![Part::Layer(Layer {
        parts,
        mask: Some(Mask {
            parts: mask,
            luminance,
        }),
        ..Layer::default()
    })]
}

/// `parts` with every colour changed.
fn tinted(parts: Vec<Part>, change: &dyn Fn(Tint) -> Tint) -> Vec<Part> {
    let paint = |mut paint: Paint| {
        match &mut paint {
            Paint::Tint(tint) => *tint = change(*tint),
            Paint::Linear(Linear { stops, .. }) | Paint::Radial(Radial { stops, .. }) => {
                for (_, tint) in stops {
                    *tint = change(*tint);
                }
            }
        }
        paint
    };
    parts
        .into_iter()
        .map(|part| match part {
            Part::Fill(fill) => Part::Fill(Fill {
                paint: paint(fill.paint),
                ..fill
            }),
            Part::Stroke(stroke) => Part::Stroke(Stroke {
                paint: paint(stroke.paint),
                ..stroke
            }),
            Part::Layer(layer) => Part::Layer(Layer {
                parts: tinted(layer.parts, change),
                ..layer
            }),
        })
        .collect()
}

fn blurred(parts: Vec<Part>, deviation: f32, area: &Area) -> Vec<Part> {
    // Less than can be seen.
    if deviation <= 0.0 {
        return parts;
    }
    // Shapes of one colour, like those of a shadow, blur into one.
    let mut shapes = Vec::new();
    if let Some(paint) = same_paint(&parts, &mut shapes) {
        let paint = paint.clone();
        return vec![painted(paint, haze(&shapes, deviation, area), area)];
    }
    parts
        .into_iter()
        .map(|part| match part {
            Part::Layer(layer) => Part::Layer(blurred_layer(layer, deviation, area)),
            Part::Fill(Fill { ref paint, .. }) | Part::Stroke(Stroke { ref paint, .. }) => {
                painted(paint.clone(), haze(&[&part], deviation, area), area)
            }
        })
        .collect()
}

/// The paint that all of `parts` have, which are all shapes then, or plain
/// layers of them.
fn same_paint<'a>(parts: &'a [Part], shapes: &mut Vec<&'a Part>) -> Option<&'a Paint> {
    let mut same = None;
    for part in parts {
        let paint = match part {
            Part::Fill(Fill { paint, .. }) | Part::Stroke(Stroke { paint, .. }) => {
                shapes.push(part);
                paint
            }
            Part::Layer(Layer {
                parts,
                opacity: 1.0..,
                transform: None,
                clip: None,
                mask: None,
            }) => same_paint(parts, shapes)?,
            Part::Layer(_) => return None,
        };
        if *same.get_or_insert(paint) != paint {
            return None;
        }
    }
    same
}

/// A mask that is light on `shapes` and fades across their edges: outlines
/// from the widest and darkest to the narrowest and lightest.
fn haze(shapes: &[&Part], deviation: f32, area: &Area) -> Vec<Part> {
    let step = deviation * REACH / f32::from(STEPS);
    // How much of a blurred edge there is this many steps outside it.
    let level = |steps: f32| 1.0 / (1.0 + (1.702 * steps * step / deviation).exp());
    let line = |path: &str, width: f32, level: f32| {
        Part::Stroke(Stroke {
            path: path.to_owned(),
            width: real(area.precision, width),
            join: Join::Round,
            paint: Paint::Tint(gray(level)),
            ..Stroke::default()
        })
    };
    let mut mask = Vec::new();
    for index in (0..STEPS).rev().map(f32::from) {
        mask.extend(shapes.iter().filter_map(|shape| {
            let (path, width) = match shape {
                Part::Fill(Fill { path, .. }) => (path, 0.0),
                Part::Stroke(Stroke { path, width, .. }) => (path, *width),
                Part::Layer(_) => return None,
            };
            let width = 2.0f32.mul_add((index + 1.0) * step, width);
            Some(line(path, width, level(index + 0.5)))
        }));
    }
    for shape in shapes {
        match shape {
            Part::Fill(Fill { path, even_odd, .. }) => {
                let mut inside = vec![Part::Fill(Fill {
                    path: path.clone(),
                    even_odd: *even_odd,
                    paint: Paint::Tint(WHITE),
                })];
                inside.extend(
                    (0..STEPS)
                        .rev()
                        .map(f32::from)
                        .map(|index| line(path, 2.0 * (index + 1.0) * step, level(-index - 0.5))),
                );
                mask.push(Part::Layer(Layer {
                    parts: inside,
                    clip: Some(Clip {
                        path: path.clone(),
                        even_odd: *even_odd,
                    }),
                    ..Layer::default()
                }));
            }
            Part::Stroke(Stroke { path, width, .. }) => mask.extend(
                (0..STEPS)
                    .map(f32::from)
                    .map(|index| (2.0f32.mul_add(-index * step, *width), index))
                    .take_while(|(width, _)| *width > 0.0)
                    .map(|(width, index)| line(path, width, level(-index - 0.5))),
            ),
            Part::Layer(_) => {}
        }
    }
    mask
}

fn blurred_layer(layer: Layer, deviation: f32, area: &Area) -> Layer {
    let Some([sx, ky, kx, sy, tx, ty]) = layer.transform else {
        return Layer {
            parts: blurred(layer.parts, deviation, area),
            ..layer
        };
    };
    // The parts are on a grid of their own, which the area is not.
    let grid = Transform::from_row(sx, ky, kx, sy, tx, ty);
    let scale = sx.mul_add(sy, -(kx * ky)).abs().sqrt();
    let Some(shape) = grid
        .invert()
        .and_then(|back| area.shape.clone().transform(back))
    else {
        return layer;
    };
    let bounds = shape.bounds();
    let area = Area {
        precision: Precision::of(bounds.width(), bounds.height()).finer(),
        shape,
    };
    Layer {
        parts: blurred(layer.parts, deviation / scale, &area),
        ..layer
    }
}

/// The whole area in `paint`, where `mask` is light.
fn painted(paint: Paint, mask: Vec<Part>, area: &Area) -> Part {
    Part::Layer(Layer {
        parts: vec![Part::Fill(Fill {
            path: path::write(&area.shape, area.precision),
            even_odd: false,
            paint,
        })],
        mask: Some(Mask {
            parts: mask,
            luminance: true,
        }),
        ..Layer::default()
    })
}

/// A part that is `by` larger on every side, or smaller.
fn grown(part: Part, by: f32, area: &Area) -> Part {
    match part {
        Part::Fill(fill) => {
            let edge = |paint| {
                Part::Stroke(Stroke {
                    path: fill.path.clone(),
                    width: real(area.precision, by.abs() * 2.0),
                    paint,
                    ..Stroke::default()
                })
            };
            if by >= 0.0 {
                let edge = edge(fill.paint.clone());
                Part::Layer(Layer {
                    parts: vec![Part::Fill(fill), edge],
                    ..Layer::default()
                })
            } else {
                let mask = vec![area.filled(WHITE), edge(Paint::Tint(BLACK))];
                Part::Layer(Layer {
                    parts: vec![Part::Fill(fill)],
                    mask: Some(Mask {
                        parts: mask,
                        luminance: true,
                    }),
                    ..Layer::default()
                })
            }
        }
        Part::Stroke(stroke) => Part::Stroke(Stroke {
            width: real(area.precision, 2.0f32.mul_add(by, stroke.width).max(0.0)),
            ..stroke
        }),
        Part::Layer(layer) => Part::Layer(Layer {
            parts: layer
                .parts
                .into_iter()
                .map(|part| grown(part, by, area))
                .collect(),
            ..layer
        }),
    }
}

fn gray(level: f32) -> Tint {
    color(Color::new(level, level, level, 1.0))
}

/// `tint`'s opacity in another colour.
fn flat(tint: Tint, [r, g, b]: [f32; 3]) -> Tint {
    let a = match tint {
        Tint::Current(opacity) => opacity,
        Tint::Color(color) => {
            let [.., alpha] = color.to_be_bytes();
            f32::from(alpha) / 255.0
        }
    };
    color(Color::new(r, g, b, a))
}

fn faded(tint: Tint, opacity: f32) -> Tint {
    crate::convert::dimmed(tint, opacity)
}

fn color(Color { r, g, b, a }: Color) -> Tint {
    Tint::Color(u32::from_be_bytes([r, g, b, a].map(crate::convert::byte)))
}

/// `tint` through a colour matrix. The app's own colour can become another,
/// or fainter, but not be mixed.
fn matrixed(tint: Tint, matrix: &[f32; 20], linear: bool) -> Tint {
    let from = |value| if linear { to_linear(value) } else { value };
    let to = |value| if linear { to_srgb(value) } else { value };
    let [r, g, b, a] = match tint {
        Tint::Color(color) => color.to_be_bytes().map(|byte| f32::from(byte) / 255.0),
        Tint::Current(opacity) => {
            let is = |value: f32, wanted: f32| (value - wanted).abs() < f32::EPSILON;
            let mixes = |row: usize| matrix[row * 5..row * 5 + 3].iter().any(|v| *v != 0.0);
            let keeps = [0, 6, 12].iter().all(|index| is(matrix[*index], 1.0))
                && [1, 2, 3, 4, 5, 7, 8, 9, 10, 11, 13, 14]
                    .iter()
                    .all(|index| is(matrix[*index], 0.0));
            if keeps && !mixes(3) {
                let opacity = matrix[18].mul_add(opacity, matrix[19]).clamp(0.0, 1.0);
                return Tint::Current(opacity);
            }
            if (0..4).any(mixes) {
                return tint;
            }
            [0.0, 0.0, 0.0, opacity]
        }
    };
    let channels = [from(r), from(g), from(b), a, 1.0];
    let row = |index: usize| -> f32 {
        matrix[index * 5..index * 5 + 5]
            .iter()
            .zip(channels)
            .map(|(factor, channel)| factor * channel)
            .sum::<f32>()
            .clamp(0.0, 1.0)
    };
    color(Color::new(to(row(0)), to(row(1)), to(row(2)), row(3)))
}

fn to_linear(value: f32) -> f32 {
    if value <= 0.040_45 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

fn to_srgb(value: f32) -> f32 {
    if value <= 0.003_130_8 {
        value * 12.92
    } else {
        1.055f32.mul_add(value.powf(1.0 / 2.4), -0.055)
    }
}
