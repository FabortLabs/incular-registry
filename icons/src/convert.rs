//! Turning SVG into a drawing: paths with their transforms applied, painted
//! in order, and layers where parts are faded, clipped or masked together.

use crate::{
    effect,
    icon::{
        Cap, Clip, Fill, Icon, Join, Layer, Linear, Mask, Paint, Part, Radial, Spread, Stroke, Tint,
    },
    number::Precision,
    path,
    svg::CURRENT,
};
use resvg::{
    tiny_skia::{Path, PathSegment, Point, Rect, StrokeDash, Transform},
    usvg::{self, Group, Node, PaintOrder, SpreadMethod, Tree},
};
use std::iter::successors;
use thiserror::Error;

/// What a drawing cannot have.
#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum Unsupported {
    #[error("it has a picture in it")]
    Image,
    #[error("it has text in it")]
    Text,
    #[error("it blends its colours")]
    Blend,
    #[error("it has a mask of a mask")]
    NestedMask,
    #[error("it has a pattern that is not of plain shapes")]
    Pattern,
    #[error("it has a transform that flattens it")]
    Transform,
}

/// # Errors
///
/// Fails when the document has something that no drawing can show.
pub fn convert(tree: &Tree) -> Result<Icon, Unsupported> {
    let size = tree.size();
    let converter = Converter {
        precision: Precision::of(size.width(), size.height()),
    };
    let mut parts = converter.group(tree.root(), Transform::identity())?;
    if overflows(tree) {
        // As a browser does not show what is outside an icon.
        let clip = Clip {
            path: format!(
                "M0 0h{}v{}H0z",
                converter.precision.write(size.width().into()),
                converter.precision.write(size.height().into())
            ),
            even_odd: false,
        };
        parts = vec![Part::Layer(Layer {
            parts,
            clip: Some(clip),
            ..Layer::default()
        })];
    }
    Ok(Icon {
        width: size.width(),
        height: size.height(),
        parts,
    })
}

/// Whether anything is drawn outside the icon, more than a hair.
fn overflows(tree: &Tree) -> bool {
    let size = tree.size();
    let margin = size.width().max(size.height()) / 200.0;
    tree.root().abs_stroke_bounding_box().is_some_and(|drawn| {
        drawn.left() < -margin
            || drawn.top() < -margin
            || drawn.right() > size.width() + margin
            || drawn.bottom() > size.height() + margin
    })
}

struct Converter {
    precision: Precision,
}

impl Converter {
    fn group(&self, group: &Group, parent: Transform) -> Result<Vec<Part>, Unsupported> {
        let transform = parent.pre_concat(group.transform());
        if group.blend_mode() != usvg::BlendMode::Normal {
            return Err(Unsupported::Blend);
        }
        let mut parts = Vec::new();
        for node in group.children() {
            match node {
                Node::Group(child) => parts.extend(self.group(child, transform)?),
                Node::Path(path) if path.is_visible() => {
                    parts.extend(self.shape(path, transform)?);
                }
                Node::Path(_) => {}
                Node::Image(_) => return Err(Unsupported::Image),
                Node::Text(_) => return Err(Unsupported::Text),
            }
        }
        if parts.is_empty() {
            return Ok(parts);
        }
        for filter in group.filters() {
            parts = effect::filtered(parts, filter, transform, self.precision);
        }
        parts = faded(parts, group.opacity().get());
        if let Some(clip) = group.clip_path() {
            let shown = drawn_bounds(group, transform);
            parts = self.clipped(parts, clip, transform, shown)?;
        }
        if let Some(mask) = group.mask() {
            parts = self.masked(parts, mask, transform)?;
        }
        Ok(parts)
    }

    fn clipped(
        &self,
        parts: Vec<Part>,
        clip: &usvg::ClipPath,
        transform: Transform,
        shown: Option<Rect>,
    ) -> Result<Vec<Part>, Unsupported> {
        let parts = match clip.clip_path() {
            Some(outer) => self.clipped(parts, outer, transform, shown)?,
            None => parts,
        };
        let transform = transform.pre_concat(clip.transform());
        let mut shapes = Vec::new();
        if !outlines(clip.root(), transform, &mut shapes) {
            // A clip whose shapes are clipped themselves shows what a
            // drawing of them covers.
            let mask = Mask {
                parts: self.group(clip.root(), transform)?,
                luminance: false,
            };
            return Ok(vec![Part::Layer(Layer {
                parts,
                mask: Some(mask),
                ..Layer::default()
            })]);
        }
        if let ([(shape, _)], Some(shown)) = (shapes.as_slice(), shown)
            && as_rect(shape).is_some_and(|clip| contains(clip, shown))
        {
            return Ok(parts);
        }
        if let [(shape, even_odd)] = shapes.as_slice() {
            let clip = Clip {
                path: path::write(shape, self.precision),
                even_odd: *even_odd,
            };
            return Ok(vec![Part::Layer(Layer {
                parts,
                clip: Some(clip),
                ..Layer::default()
            })]);
        }
        let mask = Mask {
            parts: shapes
                .iter()
                .map(|(shape, even_odd)| {
                    Part::Fill(Fill {
                        path: path::write(shape, self.precision),
                        even_odd: *even_odd,
                        paint: Paint::Tint(Tint::Color(0xffff_ffff)),
                    })
                })
                .collect(),
            luminance: false,
        };
        Ok(vec![Part::Layer(Layer {
            parts,
            mask: Some(mask),
            ..Layer::default()
        })])
    }

    fn masked(
        &self,
        parts: Vec<Part>,
        mask: &usvg::Mask,
        transform: Transform,
    ) -> Result<Vec<Part>, Unsupported> {
        if mask.mask().is_some() {
            return Err(Unsupported::NestedMask);
        }
        let drawing = self.group(mask.root(), transform)?;
        let area = Rect::from_ltrb(
            mask.rect().left(),
            mask.rect().top(),
            mask.rect().right(),
            mask.rect().bottom(),
        )
        .map(resvg::tiny_skia::PathBuilder::from_rect)
        .and_then(|area| area.transform(transform))
        .ok_or(Unsupported::Transform)?;
        // The area a mask covers matters only to a drawing that leaves it.
        let within = drawn_bounds(mask.root(), transform)
            .zip(as_rect(&area))
            .is_none_or(|(drawn, area)| contains(area, drawn));
        let drawing = if within {
            drawing
        } else {
            vec![Part::Layer(Layer {
                parts: drawing,
                clip: Some(Clip {
                    path: path::write(&area, self.precision),
                    even_odd: false,
                }),
                ..Layer::default()
            })]
        };
        Ok(vec![Part::Layer(Layer {
            parts,
            mask: Some(Mask {
                parts: drawing,
                luminance: mask.kind() == usvg::MaskType::Luminance,
            }),
            ..Layer::default()
        })])
    }

    fn shape(&self, shape: &usvg::Path, transform: Transform) -> Result<Vec<Part>, Unsupported> {
        let mut parts = Vec::new();
        if let Some(fill) = shape.fill()
            && let Some(outline) = shape.data().clone().transform(transform)
        {
            let even_odd = fill.rule() == usvg::FillRule::EvenOdd;
            parts.extend(self.fill(&outline, even_odd, fill.paint(), fill.opacity(), transform)?);
        }
        if let Some(stroke) = shape.stroke() {
            let line = self.line(shape, stroke, transform)?;
            if shape.paint_order() == PaintOrder::FillAndStroke {
                parts.extend(line);
            } else {
                parts.splice(0..0, line);
            }
        }
        Ok(parts)
    }

    /// `outline` is already transformed; the paint is not.
    fn fill(
        &self,
        outline: &Path,
        even_odd: bool,
        paint: &usvg::Paint,
        opacity: usvg::Opacity,
        transform: Transform,
    ) -> Result<Option<Part>, Unsupported> {
        let clip = || Clip {
            path: path::write(outline, self.precision),
            even_odd,
        };
        match self.paint(paint, opacity, transform)? {
            Painted::With(paint) => {
                let Clip { path, even_odd } = clip();
                Ok(Some(Part::Fill(Fill {
                    path,
                    even_odd,
                    paint,
                })))
            }
            // An oval gradient: a round one on a stretched grid.
            Painted::On(grid, gradient) => {
                let precision = Precision::of(gradient.radius, gradient.radius).finer();
                let shape = grid
                    .invert()
                    .and_then(|back| outline.clone().transform(back))
                    .ok_or(Unsupported::Transform)?;
                Ok(Some(Part::Layer(Layer {
                    parts: vec![Part::Fill(Fill {
                        path: path::write(&shape, precision),
                        even_odd,
                        paint: Paint::Radial(gradient),
                    })],
                    transform: Some([grid.sx, grid.ky, grid.kx, grid.sy, grid.tx, grid.ty]),
                    ..Layer::default()
                })))
            }
            Painted::Nothing => Ok(None),
            Painted::Pattern(pattern) => {
                let clip = clip();
                self.pattern(pattern, clip, outline.bounds(), opacity, transform)
            }
        }
    }

    /// The tiles of a pattern that `clip` shows.
    fn pattern(
        &self,
        pattern: &usvg::Pattern,
        clip: Clip,
        shown: Rect,
        opacity: usvg::Opacity,
        transform: Transform,
    ) -> Result<Option<Part>, Unsupported> {
        const MOST: usize = 400;
        let grid = transform.pre_concat(pattern.transform());
        let shown = grid
            .invert()
            .and_then(|back| shown.transform(back))
            .ok_or(Unsupported::Transform)?;
        let tile = pattern.rect();
        // How far the tiles that show are from the pattern's own.
        let steps = |from: f32, to: f32, start: f32, side: f32| -> Vec<f32> {
            let first = ((from - start) / side).floor();
            successors(Some(first), |step| Some(step + 1.0))
                .map(|step| step * side)
                .take_while(|step| start + step < to)
                .take(MOST + 1)
                .collect()
        };
        let across = steps(shown.left(), shown.right(), tile.x(), tile.width());
        let down = steps(shown.top(), shown.bottom(), tile.y(), tile.height());
        if across.len() * down.len() > MOST {
            return Err(Unsupported::Pattern);
        }
        let mut parts = Vec::new();
        for y in &down {
            for x in &across {
                parts.extend(self.group(pattern.root(), grid.pre_translate(*x, *y))?);
            }
        }
        Ok(Some(Part::Layer(Layer {
            parts,
            opacity: opacity.get(),
            clip: Some(clip),
            ..Layer::default()
        })))
    }

    fn line(
        &self,
        shape: &usvg::Path,
        stroke: &usvg::Stroke,
        transform: Transform,
    ) -> Result<Option<Part>, Unsupported> {
        let dash = stroke
            .dasharray()
            .and_then(|dashes| StrokeDash::new(dashes.to_vec(), stroke.dashoffset()));
        let dashed = match &dash {
            Some(dash) => match shape.data().dash(dash, 1.0) {
                Some(dashed) => dashed,
                None => return Ok(None),
            },
            None => shape.data().clone(),
        };
        let paint = match uniform_scale(transform) {
            Some(scale) => self
                .paint(stroke.paint(), stroke.opacity(), transform)
                .map(|paint| Some((scale, paint)))?,
            None => None,
        };
        if let Some((scale, Painted::With(paint))) = paint {
            let line = dashed.transform(transform).ok_or(Unsupported::Transform)?;
            return Ok(Some(Part::Stroke(Stroke {
                path: path::write(&line, self.precision),
                width: self.real(stroke.width().get() * scale),
                cap: match stroke.linecap() {
                    usvg::LineCap::Butt => Cap::Butt,
                    usvg::LineCap::Round => Cap::Round,
                    usvg::LineCap::Square => Cap::Square,
                },
                join: match stroke.linejoin() {
                    usvg::LineJoin::Miter | usvg::LineJoin::MiterClip => {
                        Join::Miter(self.real(stroke.miterlimit().get()))
                    }
                    usvg::LineJoin::Round => Join::Round,
                    usvg::LineJoin::Bevel => Join::Bevel,
                },
                paint,
            })));
        }
        // A pen that is not round, or paint that has a grid of its own: what
        // the line covers is a shape to fill.
        let mut pen = stroke.to_tiny_skia();
        pen.dash = None;
        let Some(outline) = dashed
            .stroke(&pen, FINE)
            .and_then(|outline| outline.transform(transform))
        else {
            return Ok(None);
        };
        self.fill(&outline, false, stroke.paint(), stroke.opacity(), transform)
    }

    fn paint<'a>(
        &self,
        paint: &'a usvg::Paint,
        opacity: usvg::Opacity,
        transform: Transform,
    ) -> Result<Painted<'a>, Unsupported> {
        let painted = match paint {
            usvg::Paint::Color(color) => Painted::With(Paint::Tint(tint(*color, opacity.get()))),
            usvg::Paint::LinearGradient(gradient) => {
                let grid = transform.pre_concat(gradient.transform());
                let (from, to) = across(
                    (gradient.x1(), gradient.y1()),
                    (gradient.x2(), gradient.y2()),
                    grid,
                )
                .ok_or(Unsupported::Transform)?;
                Painted::With(Paint::Linear(Linear {
                    from: self.point(from),
                    to: self.point(to),
                    stops: stops(gradient.stops(), opacity.get()),
                    spread: spread(gradient.spread_method()),
                }))
            }
            usvg::Paint::RadialGradient(gradient) => {
                let grid = transform.pre_concat(gradient.transform());
                let round = uniform_scale(grid);
                let place = |x, y| {
                    let mut point = Point::from_xy(x, y);
                    if round.is_some() {
                        grid.map_point(&mut point);
                    }
                    (point.x, point.y)
                };
                let center = place(gradient.cx(), gradient.cy());
                let focus = place(gradient.fx(), gradient.fy());
                let precision = match round {
                    Some(_) => self.precision,
                    None => Precision::of(gradient.r().get(), gradient.r().get()).finer(),
                };
                let real = |value: f32| real(precision, value);
                let radial = Radial {
                    center: (real(center.0), real(center.1)),
                    radius: real(gradient.r().get() * round.unwrap_or(1.0)),
                    focus: Some((real(focus.0), real(focus.1)))
                        .filter(|focus| *focus != (real(center.0), real(center.1))),
                    stops: stops(gradient.stops(), opacity.get()),
                    spread: spread(gradient.spread_method()),
                };
                match round {
                    Some(_) => Painted::With(Paint::Radial(radial)),
                    // Too thin to see.
                    None if grid.invert().is_none() => Painted::Nothing,
                    None => Painted::On(grid, radial),
                }
            }
            usvg::Paint::Pattern(pattern) => Painted::Pattern(pattern),
        };
        Ok(painted)
    }

    fn point(&self, (x, y): (f32, f32)) -> (f32, f32) {
        (self.real(x), self.real(y))
    }

    fn real(&self, value: f32) -> f32 {
        real(self.precision, value)
    }
}

/// How finely curves become lines when a stroke is outlined.
const FINE: f32 = 64.0;

/// How a shape is painted.
enum Painted<'a> {
    With(Paint),
    /// With a round gradient on a grid that this transform places.
    On(Transform, Radial),
    Pattern(&'a usvg::Pattern),
    Nothing,
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "a rounded f32 is an f32 to its precision"
)]
pub(crate) fn real(precision: Precision, value: f32) -> f32 {
    precision.round(value.into()) as f32
}

/// `parts` at `opacity` as a whole.
fn faded(mut parts: Vec<Part>, opacity: f32) -> Vec<Part> {
    if opacity >= 1.0 {
        return parts;
    }
    // One part does not overlap itself.
    if let [part] = parts.as_mut_slice() {
        let paint = match part {
            Part::Fill(fill) => &mut fill.paint,
            Part::Stroke(stroke) => &mut stroke.paint,
            Part::Layer(layer) => {
                layer.opacity *= opacity;
                return parts;
            }
        };
        match paint {
            Paint::Tint(tint) => *tint = dimmed(*tint, opacity),
            Paint::Linear(Linear { stops, .. }) | Paint::Radial(Radial { stops, .. }) => {
                for (_, tint) in stops {
                    *tint = dimmed(*tint, opacity);
                }
            }
        }
        return parts;
    }
    vec![Part::Layer(Layer {
        parts,
        opacity,
        ..Layer::default()
    })]
}

pub(crate) fn dimmed(tint: Tint, opacity: f32) -> Tint {
    match tint {
        Tint::Current(current) => Tint::Current(hundredths(current * opacity)),
        Tint::Color(color) => {
            let [red, green, blue, alpha] = color.to_be_bytes();
            Tint::Color(u32::from_be_bytes([
                red,
                green,
                blue,
                byte(f32::from(alpha) / 255.0 * opacity),
            ]))
        }
    }
}

fn tint(color: usvg::Color, opacity: f32) -> Tint {
    if (color.red, color.green, color.blue) == CURRENT {
        Tint::Current(hundredths(opacity))
    } else {
        Tint::Color(u32::from_be_bytes([
            color.red,
            color.green,
            color.blue,
            byte(opacity),
        ]))
    }
}

fn hundredths(opacity: f32) -> f32 {
    (opacity * 1000.0).round() / 1000.0
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "it is clamped to a byte"
)]
pub(crate) fn byte(opacity: f32) -> u8 {
    (opacity * 255.0).round().clamp(0.0, 255.0) as u8
}

fn stops(stops: &[usvg::Stop], opacity: f32) -> Vec<(f32, Tint)> {
    stops
        .iter()
        .map(|stop| {
            (
                hundredths(stop.offset().get()),
                tint(stop.color(), stop.opacity().get() * opacity),
            )
        })
        .collect()
}

const fn spread(method: SpreadMethod) -> Spread {
    match method {
        SpreadMethod::Pad => Spread::Pad,
        SpreadMethod::Reflect => Spread::Reflect,
        SpreadMethod::Repeat => Spread::Repeat,
    }
}

/// How much `transform` enlarges, if that is the same in every direction.
fn uniform_scale(transform: Transform) -> Option<f32> {
    let Transform { sx, kx, ky, sy, .. } = transform;
    let (across, down) = (sx.hypot(ky), kx.hypot(sy));
    let largest = across.max(down);
    let square = sx.mul_add(kx, ky * sy).abs() <= largest * largest * 1e-3;
    (largest > 0.0 && square && (across - down).abs() <= largest * 1e-3).then_some(across)
}

/// Where a gradient from `from` to `to` goes on a grid. Its bands stay at
/// right angles to it, so on a skewed grid it is not between the same points.
fn across(from: (f32, f32), to: (f32, f32), grid: Transform) -> Option<((f32, f32), (f32, f32))> {
    let back = grid.invert()?;
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let length = dx.mul_add(dx, dy * dy);
    let mut start = Point::from_xy(from.0, from.1);
    grid.map_point(&mut start);
    if length <= 0.0 {
        return Some(((start.x, start.y), (start.x, start.y)));
    }
    // How fast the gradient advances to the right and down.
    let right = back.sx.mul_add(dx, back.ky * dy) / length;
    let down = back.kx.mul_add(dx, back.sy * dy) / length;
    let steepness = right.mul_add(right, down * down);
    Some((
        (start.x, start.y),
        (start.x + right / steepness, start.y + down / steepness),
    ))
}

/// The shapes a clip is made of, or false when they are not all plain.
fn outlines(group: &Group, parent: Transform, shapes: &mut Vec<(Path, bool)>) -> bool {
    let transform = parent.pre_concat(group.transform());
    group.clip_path().is_none()
        && group.mask().is_none()
        && group.children().iter().all(|node| match node {
            Node::Group(child) => outlines(child, transform, shapes),
            Node::Path(path) => {
                if let Some(fill) = path.fill()
                    && let Some(shape) = path.data().clone().transform(transform)
                {
                    shapes.push((shape, fill.rule() == usvg::FillRule::EvenOdd));
                }
                true
            }
            Node::Image(_) | Node::Text(_) => false,
        })
}

/// What a group draws on, with its lines.
fn drawn_bounds(group: &Group, transform: Transform) -> Option<Rect> {
    group.stroke_bounding_box()?.transform(transform)
}

/// The rectangle a path is, if it is one that is not turned.
fn as_rect(path: &Path) -> Option<Rect> {
    let bounds = path.bounds();
    let on_edge = |value: f32, low: f32, high: f32| {
        (value - low).abs() <= f32::EPSILON * high.abs().max(1.0) * 8.0
            || (value - high).abs() <= f32::EPSILON * high.abs().max(1.0) * 8.0
    };
    let mut corners = 0;
    let mut last: Option<Point> = None;
    for segment in path.segments() {
        match segment {
            PathSegment::MoveTo(point) | PathSegment::LineTo(point) => {
                if !on_edge(point.x, bounds.left(), bounds.right())
                    || !on_edge(point.y, bounds.top(), bounds.bottom())
                {
                    return None;
                }
                if last.is_some_and(|last| {
                    !on_edge(last.x, point.x, point.x) && !on_edge(last.y, point.y, point.y)
                }) {
                    return None;
                }
                corners += 1;
                last = Some(point);
            }
            PathSegment::Close => {}
            PathSegment::QuadTo(..) | PathSegment::CubicTo(..) => return None,
        }
    }
    (corners == 4 || corners == 5).then_some(bounds)
}

fn contains(outer: Rect, inner: Rect) -> bool {
    let hair = outer.width().max(outer.height()) / 1000.0;
    outer.left() <= inner.left() + hair
        && outer.top() <= inner.top() + hair
        && outer.right() + hair >= inner.right()
        && outer.bottom() + hair >= inner.bottom()
}
