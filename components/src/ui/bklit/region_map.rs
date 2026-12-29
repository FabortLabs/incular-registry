//! Regions shaded by their values, on a flat map or on a globe.

use super::super::{
    drawing::{center, fade, filling, stroke},
    evilcharts::{
        chart::{HEIGHT, color, float, number},
        frame::{Detail, tooltip},
    },
    theme::Theme,
};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
    rendering::FillRule,
    widgets::{ExcludeSemantics, MouseRegion},
};
use std::{rc::Rc, sync::Arc};

/// A longitude and a latitude, in degrees.
pub type Point = [f32; 2];

/// A region and what is known about it.
#[derive(Clone, Debug, PartialEq)]
pub struct Region {
    pub name: String,
    /// `None` when it is not known.
    pub value: Option<f32>,
    /// One for each part of it, such as islands.
    pub outlines: Vec<Vec<Point>>,
}

impl Region {
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        value: impl Into<Option<f32>>,
        outlines: impl IntoIterator<Item = Vec<Point>>,
    ) -> Self {
        Self {
            name: name.into(),
            value: value.into(),
            outlines: outlines.into_iter().collect(),
        }
    }
}

/// Bring the outlines yourself, such as from a `GeoJSON` file: a map of the
/// whole world is larger than most apps.
#[derive(Clone)]
pub struct RegionMap {
    label: String,
    regions: Rc<[Region]>,
    unit: String,
    globe: bool,
    legend: bool,
    color: Option<Color>,
    hovered: Option<Signal<Option<usize>>>,
}

impl RegionMap {
    /// `label` says what the map shows, for assistive technology.
    #[must_use]
    pub fn new(label: impl Into<String>, regions: impl IntoIterator<Item = Region>) -> Self {
        Self {
            label: label.into(),
            regions: regions.into_iter().collect(),
            unit: String::new(),
            globe: false,
            legend: true,
            color: None,
            hovered: None,
        }
    }

    /// Draws the regions on a globe, which is turned by dragging it.
    #[must_use]
    pub const fn globe(mut self) -> Self {
        self.globe = true;
        self
    }

    /// What follows the values, such as " people".
    #[must_use]
    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = unit.into();
        self
    }

    /// Without the scale of colours under the map.
    #[must_use]
    pub const fn bare(mut self) -> Self {
        self.legend = false;
        self
    }

    /// Of the highest value. Defaults to the first colour of the charts.
    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Is given the region under the pointer, by its place.
    #[must_use]
    pub fn hovered(mut self, hovered: Signal<Option<usize>>) -> Self {
        self.hovered = Some(hovered);
        self
    }

    #[must_use]
    pub fn regions(&self) -> &[Region] {
        &self.regions
    }

    /// The value of a region with its unit.
    #[must_use]
    pub fn written(&self, index: usize) -> String {
        let value = self.regions.get(index).and_then(|region| region.value);
        value.map_or_else(
            || "Not known".into(),
            |value| format!("{}{}", number(value), self.unit),
        )
    }

    /// The lowest and the highest value.
    fn range(&self) -> [f32; 2] {
        let values = || self.regions.iter().filter_map(|region| region.value);
        let least = values().reduce(f32::min).unwrap_or(0.0);
        [least, values().reduce(f32::max).unwrap_or(least)]
    }

    /// The place on the map that is in the middle at first.
    fn middle(&self) -> Point {
        let [least, most] = extent(&self.regions);
        halfway(least, most)
    }

    fn build(&self, theme: Theme, local: &Local) -> Widget {
        let hovered = self.hovered.as_ref().unwrap_or(&local.hovered);
        let [least, most] = self.range();
        let full = self.color.unwrap_or_else(|| color(&theme, 0));
        // Even the lowest value differs from one that is not known.
        let tones = [0.18, 1.0].map(|share| theme.background.lerp_unclamped(full, share));
        let tone = move |value: Option<f32>| {
            value.map_or(theme.muted, |value| {
                let share = (value - least) / (most - least).max(f32::MIN_POSITIVE);
                tones[0].lerp_unclamped(tones[1], share)
            })
        };
        let scene = Rc::new(Scene {
            regions: Rc::clone(&self.regions),
            colors: self
                .regions
                .iter()
                .map(|region| tone(region.value))
                .collect(),
            hovered: hovered.get(),
            turned: local.turned.get(),
            globe: self.globe,
            edge: theme.background,
            ink: theme.foreground,
            line: theme.border,
        });
        let map = self.pointed(&theme, scene, hovered, local);
        let mut parts: Vec<Widget> = vec![Expanded::new(map).into()];
        if self.legend {
            let small = Theme::small(theme.muted_foreground);
            let bar = filling(tones, |tones, canvas, size| {
                let across = Offset::new(size.width, 0.0);
                let paint = LinearGradient::new(Offset::ZERO, across, GradientStops::even(tones));
                let all = Rect::from_origin_size(Offset::ZERO, size);
                canvas.draw_rrect(RRect::uniform(all, 4.0), &Paint::new().brush(paint));
            });
            let end =
                |value| Text::new(format!("{}{}", number(value), self.unit)).style(small.clone());
            let scale = Row::new([
                Widget::from(end(least)),
                SizedBox::new().width(96.0).height(8.0).child(bar).into(),
                end(most).into(),
            ]);
            parts.push(
                scale
                    .main_axis_alignment(MainAxisAlignment::Center)
                    .spacing(8.0)
                    .into(),
            );
        }
        let values = self.regions.iter().enumerate();
        let values =
            values.map(|(index, region)| format!("{}: {}", region.name, self.written(index)));
        let map = Column::new(parts)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(8.0);
        let map = Semantics::new(ExcludeSemantics::new(map))
            .role(SemanticRole::Image)
            .label(self.label.clone())
            .value(values.collect::<Vec<_>>().join("; "));
        LimitedBox::new(map).max_height(HEIGHT).into()
    }

    /// The map with what the pointer does to it.
    fn pointed(
        &self,
        theme: &Theme,
        scene: Rc<Scene>,
        hovered: &Signal<Option<usize>>,
        local: &Local,
    ) -> Widget {
        let (own, theme, hovered, local) = (self.clone(), *theme, hovered.clone(), local.clone());
        LayoutBuilder::new(move |_, room| {
            let size = Size::new(room.max_width(), room.max_height());
            let (near, enter, leave) = (Rc::clone(&scene), hovered.clone(), hovered.clone());
            let at = local.at.clone();
            let map = filling(Rc::clone(&scene), |scene, canvas, size| {
                draw(scene, canvas, size);
            });
            let map = MouseRegion::new(map)
                .on_hover(move |event| {
                    at.set(event.local_position);
                    enter.set(near.region(event.local_position, size));
                })
                .on_exit(move |_| {
                    leave.set(None);
                });
            let map: Widget = if scene.globe {
                let turned = local.turned.clone();
                GestureDetector::new(map.cursor(MouseCursor::Grab))
                    .on_pan_update(move |drag| {
                        let by = 90.0 / (size.width.min(size.height) / 2.0).max(1.0);
                        turned.update(|[x, y]| {
                            *x = drag.delta.x.mul_add(-by, *x);
                            *y = drag.delta.y.mul_add(by, *y).clamp(-80.0, 80.0);
                        });
                    })
                    .into()
            } else {
                map.into()
            };
            let mut layers = vec![map];
            if let Some(index) = scene.hovered
                && let Some(region) = own.regions.get(index)
            {
                let value = Detail {
                    color: scene.colors.get(index).copied(),
                    name: "Value".into(),
                    value: own.written(index),
                };
                let told = tooltip(&theme, region.name.clone(), vec![value]);
                let told = Positioned::new(IgnorePointer::new(told));
                let at = local.at.get();
                let told = if at.x > size.width / 2.0 {
                    told.right(size.width - at.x + 12.0)
                } else {
                    told.left(at.x + 12.0)
                };
                let told = if at.y > size.height / 2.0 {
                    told.bottom(size.height - at.y + 12.0)
                } else {
                    told.top(at.y + 12.0)
                };
                layers.push(told.into());
            }
            Stack::new(layers).into()
        })
        .into()
    }
}

/// The lowest and the highest longitude and latitude.
fn extent(regions: &[Region]) -> [Point; 2] {
    let points = regions
        .iter()
        .flat_map(|region| region.outlines.iter().flatten());
    let whole = points.fold(None, |whole: Option<[Point; 2]>, point| {
        let [least, most] = whole.unwrap_or([*point; 2]);
        Some([
            [least[0].min(point[0]), least[1].min(point[1])],
            [most[0].max(point[0]), most[1].max(point[1])],
        ])
    });
    whole.unwrap_or([[-180.0, -90.0], [180.0, 90.0]])
}

fn halfway(least: Point, most: Point) -> Point {
    [
        f32::midpoint(least[0], most[0]),
        f32::midpoint(least[1], most[1]),
    ]
}

/// Whether `at` is within `outline`: a line from it to the side crosses the
/// outline an odd number of times.
#[must_use]
pub fn within(outline: &[Offset], at: Offset) -> bool {
    let ends = outline.iter().zip(outline.iter().cycle().skip(1));
    let crossed = ends.filter(|(from, to)| {
        let share = (at.y - from.y) / (to.y - from.y);
        (from.y > at.y) != (to.y > at.y) && at.x < share.mul_add(to.x - from.x, from.x)
    });
    crossed.count() % 2 == 1
}

#[derive(PartialEq)]
struct Scene {
    regions: Rc<[Region]>,
    colors: Vec<Color>,
    hovered: Option<usize>,
    /// What is in the middle of the globe.
    turned: Point,
    globe: bool,
    edge: Color,
    ink: Color,
    line: Color,
}

/// Space around the map.
const EDGE: f32 = 4.0;

impl Scene {
    /// Where a place is on a globe with a radius of 1, and how much it faces
    /// us, which is less than 0 on the other side.
    fn turned(&self, [longitude, latitude]: Point) -> ([f32; 2], f32) {
        let (up, out) = latitude.to_radians().sin_cos();
        let (side, front) = (longitude - self.turned[0]).to_radians().sin_cos();
        let (sin, cos) = self.turned[1].to_radians().sin_cos();
        let depth = out * front;
        let y = up.mul_add(cos, -depth * sin);
        ([out * side, -y], up.mul_add(sin, depth * cos))
    }

    /// Every outline of a region that can be seen, as it is drawn.
    fn outlines(&self, region: &Region, size: Size) -> Vec<Vec<Offset>> {
        let middle = center(size);
        if self.globe {
            let radius = size.width.min(size.height) / 2.0 - EDGE;
            let on_globe = |outline: &Vec<Point>| {
                let points: Vec<_> = close(outline).map(|point| self.turned(point)).collect();
                let seen = points.iter().any(|(_, facing)| *facing > 0.0);
                seen.then(|| {
                    let at = |([x, y], facing): &([f32; 2], f32)| {
                        // What is behind the edge is drawn along it.
                        let far = x.hypot(*y).max(f32::MIN_POSITIVE);
                        let reach = if *facing < 0.0 { radius / far } else { radius };
                        Offset::new(x.mul_add(reach, middle.x), y.mul_add(reach, middle.y))
                    };
                    points.iter().map(at).collect()
                })
            };
            return region.outlines.iter().filter_map(on_globe).collect();
        }
        let [least, most] = extent(&self.regions);
        let [middle_x, middle_y] = halfway(least, most);
        // A degree across is shorter the further it is from the equator.
        let narrow = middle_y.to_radians().cos();
        let wide = ((most[0] - least[0]) * narrow).max(f32::MIN_POSITIVE);
        let tall = (most[1] - least[1]).max(f32::MIN_POSITIVE);
        let room = [size.width, size.height].map(|side| 2.0f32.mul_add(-EDGE, side).max(0.0));
        let scale = (room[0] / wide).min(room[1] / tall);
        let on_map = |[longitude, latitude]: &Point| {
            let x = (longitude - middle_x) * narrow;
            let y = middle_y - latitude;
            Offset::new(x.mul_add(scale, middle.x), y.mul_add(scale, middle.y))
        };
        let outlines = region.outlines.iter();
        outlines
            .map(|outline| outline.iter().map(on_map).collect())
            .collect()
    }

    fn region(&self, at: Offset, size: Size) -> Option<usize> {
        let middle = center(size);
        let radius = size.width.min(size.height) / 2.0 - EDGE;
        if self.globe && (at.x - middle.x).hypot(at.y - middle.y) > radius {
            return None;
        }
        self.regions.iter().position(|region| {
            let outlines = self.outlines(region, size);
            outlines.iter().any(|outline| within(outline, at))
        })
    }
}

/// More points between those of an outline, for long sides are bent on a globe.
fn close(outline: &[Point]) -> impl Iterator<Item = Point> {
    let ends = outline.iter().zip(outline.iter().cycle().skip(1));
    ends.flat_map(|(from, to)| {
        let (x, y) = (to[0] - from[0], to[1] - from[1]);
        let parts = (1_u8..36).find(|parts| x.hypot(y) / f32::from(*parts) <= 5.0);
        let parts = parts.unwrap_or(36);
        (0..parts).map(move |part| {
            let share = f32::from(part) / f32::from(parts);
            [x.mul_add(share, from[0]), y.mul_add(share, from[1])]
        })
    })
}

fn draw(scene: &Scene, canvas: &mut Canvas, size: Size) {
    if scene.globe {
        let radius = size.width.min(size.height) / 2.0 - EDGE;
        canvas.draw_circle(
            center(size),
            radius,
            &Paint::new().color(fade(scene.line, 0.35)),
        );
        graticule(scene, canvas, size, radius);
        canvas.draw_circle(center(size), radius, &stroke(scene.line, 1.0));
    }
    let mut outlined = |index: usize, region: &Region, edge: &Paint| {
        let mut path = Path::builder();
        for outline in scene.outlines(region, size) {
            path.add_polygon(&outline, true);
        }
        let path = Arc::new(path.build());
        if let Some(color) = scene.colors.get(index) {
            canvas.draw_path(path.clone(), &Paint::new().color(*color), FillRule::NonZero);
        }
        canvas.draw_path(path, edge, FillRule::NonZero);
    };
    for (index, region) in scene.regions.iter().enumerate() {
        outlined(index, region, &stroke(scene.edge, 1.0));
    }
    // Over its neighbours.
    if let Some(index) = scene.hovered
        && let Some(region) = scene.regions.get(index)
    {
        outlined(index, region, &stroke(scene.ink, 1.5));
    }
}

/// A line for every 30 degrees.
fn graticule(scene: &Scene, canvas: &mut Canvas, size: Size, radius: f32) {
    let middle = center(size);
    let paint = stroke(scene.line, 0.75);
    let mut line = |points: &mut dyn Iterator<Item = Point>| {
        let points: Vec<_> = points.map(|point| scene.turned(point)).collect();
        for ends in points.windows(2) {
            if let [(from, near), (to, far)] = ends
                && *near > 0.0
                && *far > 0.0
            {
                let at = |[x, y]: &[f32; 2]| {
                    Offset::new(x.mul_add(radius, middle.x), y.mul_add(radius, middle.y))
                };
                canvas.draw_line(at(from), at(to), &paint);
            }
        }
    };
    for meridian in 0..12 {
        let longitude = float(meridian) * 30.0;
        line(&mut (0..=36).map(|step| [longitude, float(step).mul_add(5.0, -90.0)]));
    }
    for parallel in 1..6 {
        let latitude = float(parallel).mul_add(30.0, -90.0);
        line(&mut (0..=72).map(|step| [float(step) * 5.0, latitude]));
    }
}

#[derive(Clone)]
struct Local {
    hovered: Signal<Option<usize>>,
    at: Signal<Offset>,
    turned: Signal<Point>,
}

impl From<RegionMap> for Widget {
    fn from(value: RegionMap) -> Self {
        let middle = value.middle();
        Self::with_mounted_value(
            move || Local {
                hovered: Signal::new(None),
                at: Signal::new(Offset::ZERO),
                turned: Signal::new(middle),
            },
            move |local, context| value.build(Theme::of(context), local),
        )
    }
}

// Adapted from Bklit UI, <https://github.com/bklit/bklit-ui>, under the MIT License:
//
// Copyright (c) 2026 uixmat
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
