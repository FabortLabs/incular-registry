//! A card that opens like a folder: drag its cover aside, or press it.

use super::super::{
    drawing::{drawing, fade, stroke},
    motion::glide,
    pressable::Pressable,
    theme::Theme,
};
use incular::{
    config::Clip,
    painting::{GradientStops, LinearGradient},
    prelude::*,
    rendering::FillRule,
    widgets::OverflowBox,
};
use std::{f32::consts::PI, sync::Arc, time::Duration};

/// Whether it is open is a signal you own. It takes twice the width of a page,
/// so that nothing moves when it opens.
#[derive(Clone)]
pub struct Foldable {
    label: String,
    open: Signal<bool>,
    page: Size,
    cover: Widget,
    left: Widget,
    right: Widget,
}

/// The cover while it is held.
#[derive(Clone)]
struct Held {
    /// From 0, closed, to 1, open. Nobody holds it without one.
    at: Signal<Option<f32>>,
}

impl Foldable {
    /// The `cover` is outside. Open, the `left` and the `right` page show.
    /// Each is made as large as a page.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        open: Signal<bool>,
        cover: impl Into<Widget>,
        left: impl Into<Widget>,
        right: impl Into<Widget>,
    ) -> Self {
        Self {
            label: label.into(),
            open,
            page: Size::new(200.0, 280.0),
            cover: cover.into(),
            left: left.into(),
            right: right.into(),
        }
    }

    /// The size of a page. Defaults to 200 by 280.
    #[must_use]
    pub const fn page(mut self, page: Size) -> Self {
        self.page = page;
        self
    }

    fn rest(&self) -> f32 {
        if self.open.get_untracked() { 1.0 } else { 0.0 }
    }

    /// The whole at a moment of the opening.
    fn moment(&self, open: f32, theme: &Theme) -> Widget {
        /// How dark the inside is while closed.
        const DARK: f32 = 0.75;
        let Size { width, height } = self.page;
        // The closed card is in the middle, and so is the open one.
        let hinge = width * open.mul_add(0.5, 0.5);
        let turn = Turn::at(open);
        let edge = turn.reach * width;
        let shade = DARK * ((1.0 - open) / 0.64).clamp(0.0, 1.0);
        let upright = 4.0 * open * (1.0 - open);
        let face = |child: &Widget, dark: f32, left: bool| {
            let shadow = drawing(self.page, Shadow { dark, left }, shade_face);
            let round = Radius::circular(CORNER);
            let round = if left {
                BorderRadius::only(round, Radius::ZERO, Radius::ZERO, round)
            } else {
                BorderRadius::only(Radius::ZERO, round, round, Radius::ZERO)
            };
            let face = Container::new()
                .width(width)
                .height(height)
                .color(theme.card)
                .child(Stack::new([child.clone(), shadow]));
            // Over the page, or the round corners would cut it.
            let edge = BoxDecoration::new()
                .border(Border::new(1.0, theme.border))
                .border_radius(round);
            let edge = Container::new()
                .width(width)
                .height(height)
                .decoration(edge);
            let face = Stack::new([Widget::from(ClipRRect::new(round, face)), edge.into()]);
            Widget::from(face)
        };
        let mut layers: Vec<Widget> = vec![];
        if open > 0.0 {
            // What the cover has uncovered so far.
            let from = edge.max(0.0);
            let right =
                Transform::translation(Offset::new(-from, 0.0), face(&self.right, shade, false));
            let shown = SizedBox::new()
                .width((width - from).max(0.0))
                .height(height)
                .child(ClipRect::new(
                    OverflowBox::new(right)
                        .alignment(Alignment::TOP_LEFT)
                        .max_width(width),
                ));
            layers.push(Positioned::new(shown).left(hinge + from).top(RISE).into());
        }
        if open > 0.0 && open < 1.0 {
            let sheet = Sheet {
                hinge,
                edge,
                rise: turn.rise * height,
                line: theme.border,
            };
            let room = self.room();
            layers.push(
                Positioned::new(drawing(room, sheet, draw))
                    .left(0.0)
                    .top(0.0)
                    .into(),
            );
        }
        let outside = open < 0.5;
        let far = edge.abs().min(width);
        let shown = if outside {
            face(&self.cover, upright * 0.8, false)
        } else {
            face(&self.left, (upright * 0.8).max(shade), true)
        };
        // The print stays flat, and the sheet frames it.
        let side = if outside {
            Alignment::TOP_LEFT
        } else {
            Alignment::TOP_RIGHT
        };
        let shown = OverflowBox::new(shown).alignment(side).max_width(width);
        let shown = SizedBox::new()
            .width(far)
            .height(height)
            .child(ClipRect::new(shown));
        let left = if outside { hinge } else { hinge - far };
        layers.push(Positioned::new(shown).left(left).top(RISE).into());
        let Size { width, height } = self.room();
        SizedBox::new()
            .width(width)
            .height(height)
            .child(Stack::new(layers).clip_behavior(Clip::None))
            .into()
    }

    /// The room for both pages, and for the cover as it comes closer.
    fn room(&self) -> Size {
        Size::new(self.page.width * 2.0, RISE.mul_add(2.0, self.page.height))
    }

    fn build(&self, held: &Held, theme: &Theme) -> Widget {
        let open = self.open.get();
        let rest = if open { 1.0 } else { 0.0 };
        let (at, quick) = held.at.get().map_or((rest, 450), |at| (at, 0));
        let (card, theme) = (self.clone(), *theme);
        let press = self.open.clone();
        let button = Pressable::new(self.label.clone(), move |_, _| {
            let card = card.clone();
            glide(at, at, Duration::from_millis(quick), move |at: f32| {
                card.moment(at.clamp(0.0, 1.0), &theme)
            })
        })
        .radius(CORNER)
        .semantics(move |semantics| semantics.expanded(open))
        .on_press(move || {
            press.set(!open);
        });
        let (grab, moved) = (held.clone(), held.clone());
        let (let_go, lost) = (held.clone(), held.clone());
        let (from, to, width) = (self.clone(), self.open.clone(), self.page.width);
        GestureDetector::new(button)
            .exclude_from_semantics(true)
            .on_horizontal_drag_start(move |_| {
                grab.at.set(Some(from.rest()));
            })
            .on_horizontal_drag_update(move |event| {
                let Some(at) = moved.at.get_untracked() else {
                    return;
                };
                let at = at - event.delta.x / (width * 1.5);
                moved.at.set(Some(at.clamp(0.0, 1.0)));
            })
            .on_horizontal_drag_end(move |_| {
                if let Some(at) = let_go.at.get_untracked() {
                    to.set(at > 0.5);
                }
                let_go.at.set(None);
            })
            .on_horizontal_drag_cancel(move || {
                lost.at.set(None);
            })
            .into()
    }
}

const CORNER: f32 = 14.0;
/// The room above and below for the cover as it comes closer.
const RISE: f32 = 40.0;

/// Where the free edge of the cover is.
struct Turn {
    /// How far from the hinge it looks, in pages. Below zero it is to the left.
    reach: f32,
    /// How much it rises above the page, in heights.
    rise: f32,
}

impl Turn {
    fn at(open: f32) -> Self {
        /// How far away the viewer is, in pages.
        const VIEWER: f32 = 4.7;
        let (sin, cos) = (PI * open).sin_cos();
        let closer = VIEWER / (VIEWER - sin);
        Self {
            reach: cos * closer,
            rise: (closer - 1.0) / 2.0,
        }
    }
}

#[derive(PartialEq)]
struct Shadow {
    dark: f32,
    left: bool,
}

/// Darker away from the hinge.
fn shade_face(shadow: &Shadow, canvas: &mut Canvas, size: Size) {
    if shadow.dark <= 0.0 {
        return;
    }
    let (near, far) = if shadow.left {
        (size.width, 0.0)
    } else {
        (0.0, size.width)
    };
    let colors = [0.35, 1.0].map(|part| fade(Color::BLACK, part * shadow.dark));
    let brush = LinearGradient::new(
        Offset::new(near, 0.0),
        Offset::new(far, 0.0),
        GradientStops::even(&colors),
    );
    let mut all = Path::builder();
    all.add_rect(Rect::from_origin_size(Offset::ZERO, size));
    let all = Arc::new(all.build());
    canvas.draw_path(all, &Paint::new().brush(brush), FillRule::NonZero);
}

/// The cover as a black sheet that leans towards the viewer.
#[derive(PartialEq)]
struct Sheet {
    hinge: f32,
    edge: f32,
    rise: f32,
    line: Color,
}

fn draw(sheet: &Sheet, canvas: &mut Canvas, size: Size) {
    let (top, bottom) = (RISE, size.height - RISE);
    let free = sheet.hinge + sheet.edge;
    let mut shape = Path::builder();
    shape.add_polygon(
        &[
            Offset::new(sheet.hinge, top),
            Offset::new(free, top - sheet.rise),
            Offset::new(free, bottom + sheet.rise),
            Offset::new(sheet.hinge, bottom),
        ],
        true,
    );
    let shape = Arc::new(shape.build());
    let black = Paint::new().color(Color::BLACK);
    canvas.draw_path(Arc::clone(&shape), &black, FillRule::NonZero);
    canvas.draw_path(shape, &stroke(sheet.line, 1.0), FillRule::NonZero);
}

impl From<Foldable> for Widget {
    fn from(value: Foldable) -> Self {
        Self::with_mounted_value(
            || Held {
                at: Signal::new(None),
            },
            move |held, context| value.build(held, &Theme::of(context)),
        )
    }
}

// Adapted from Chanhdai, <https://github.com/ncdai/chanhdai.com>, under the MIT License:
//
// Copyright (c) 2026 Chánh Đại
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
