//! A pocket with two cards in it, which peek out under the pointer and can be
//! pulled up. They slip back when let go.

use super::super::{
    drawing::{behind, dashes, drawing, fade, stroke},
    motion::glide,
    path_data::path,
    theme::Theme,
};
use incular::{config::Clip, prelude::*, rendering::FillRule, widgets::ExcludeSemantics};
use std::{sync::Arc, time::Duration};

/// The cards are decoration: what they show should also be reachable in
/// another way.
#[derive(Clone)]
pub struct PicturePocket {
    label: String,
    cards: [Widget; 2],
    kind: String,
    width: f32,
}

#[derive(Clone)]
struct Local {
    peeking: Signal<bool>,
    /// Which card is held, and how far it is from its place along its tilt.
    held: Signal<Option<(usize, f32)>>,
}

impl PicturePocket {
    /// `kind` is the short word on the pocket, such as "JPG". The first card
    /// is behind the second. Each fills its place.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        kind: impl Into<String>,
        cards: [impl Into<Widget>; 2],
    ) -> Self {
        Self {
            label: label.into(),
            cards: cards.map(Into::into),
            kind: kind.into(),
            width: 200.0,
        }
    }

    /// Of the pocket. Defaults to 200.
    #[must_use]
    pub const fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    fn card(&self, index: usize, local: &Local, theme: &Theme) -> Widget {
        /// Where a card is on the pocket, and its tilt in degrees.
        const PLACES: [(f32, f32, f32); 2] = [(80.0, -72.0, 6.0), (120.0, -54.0, 14.0)];
        let scale = self.width / ROOM.width;
        let (left, top, tilt) = PLACES[index];
        let tilt = tilt.to_radians();
        let held = local.held.get().filter(|(card, _)| *card == index);
        let peek = if local.peeking.get() { -14.0 } else { 0.0 };
        let (at, quick) = held.map_or((peek, 320), |(_, at)| (at + peek, 0));
        let card = Container::new()
            .width(240.0 * scale)
            .height(380.0 * scale)
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(12.0 * scale)),
            )
            .child(ClipRRect::new(12.0 * scale, self.cards[index].clone()));
        let card = Transform::rotation(tilt, card).alignment(Alignment::TOP_LEFT);
        let (grab, moved) = (local.held.clone(), local.held.clone());
        let (let_go, lost) = (local.held.clone(), local.held.clone());
        let card = GestureDetector::new(card)
            .exclude_from_semantics(true)
            .on_pan_start(move |_| {
                grab.set(Some((index, 0.0)));
            })
            .on_pan_update(move |event| {
                let Some((_, at)) = moved.get_untracked() else {
                    return;
                };
                // Only along the tilt.
                let along = event
                    .delta
                    .y
                    .mul_add(tilt.cos(), -event.delta.x * tilt.sin());
                moved.set(Some((index, resist(at + along / scale))));
            })
            .on_pan_end(move |_| {
                let_go.set(None);
            })
            .on_pan_cancel(move || {
                lost.set(None);
            });
        let card = Widget::from(card);
        let card = glide(at, at, Duration::from_millis(quick), move |at: f32| {
            let at = at * scale;
            let at = Offset::new(-at * tilt.sin(), at * tilt.cos());
            Transform::translation(at, card.clone()).into()
        });
        let top = (top + ABOVE) * scale;
        Positioned::new(card).left(left * scale).top(top).into()
    }

    fn pocket(&self, lifted: bool, theme: &Theme) -> Widget {
        let scale = self.width / ROOM.width;
        let size = Size::new(self.width, ROOM.height * scale);
        let colors = [theme.card, theme.border, theme.foreground];
        let word = Text::new(self.kind.clone())
            .style(
                Theme::title(fade(theme.foreground, 0.45))
                    .font_size(56.0 * scale)
                    .line_height_multiplier(1.0)
                    .font_weight(FontWeight::MEDIUM),
            )
            .max_lines(Some(1));
        let word = Padding::new(
            EdgeInsets::only(0.0, 0.0, 0.0, 42.0 * scale),
            Align::new(Alignment::BOTTOM_CENTER, word),
        );
        let word = SizedBox::new()
            .width(size.width)
            .height(size.height)
            .child(word);
        let goal = if lifted { 1.0 } else { 0.0 };
        let flap = glide(goal, goal, Duration::from_millis(300), move |lift: f32| {
            let flap = Flap {
                lift,
                scale,
                colors,
            };
            drawing(Size::new(120.0 * scale, 120.0 * scale), flap, draw_flap)
        });
        let pocket = behind(word, Pocket { scale, colors }, draw_pocket);
        let flap = Positioned::new(flap).right(0.0).top(0.0);
        // The cards are held above it.
        let layers = Stack::new([pocket, flap.into()]).clip_behavior(Clip::None);
        IgnorePointer::new(layers).into()
    }

    fn build(&self, local: &Local, theme: &Theme) -> Widget {
        let scale = self.width / ROOM.width;
        let lifted = local.peeking.get() || local.held.get().is_some();
        let pocket = Positioned::new(self.pocket(lifted, theme));
        let layers = [
            self.card(0, local, theme),
            self.card(1, local, theme),
            pocket.left(0.0).top(ABOVE * scale).into(),
        ];
        let all = SizedBox::new()
            .width((ROOM.width + 110.0) * scale)
            .height((ROOM.height + ABOVE) * scale)
            .child(Stack::new(layers).clip_behavior(Clip::None));
        let (enter, exit) = (local.peeking.clone(), local.peeking.clone());
        let all = MouseRegion::new(ExcludeSemantics::new(all))
            .on_enter(move |_| {
                enter.set(true);
            })
            .on_exit(move |_| {
                exit.set(false);
            });
        Semantics::new(all)
            .role(SemanticRole::Image)
            .label(self.label.clone())
            .into()
    }
}

/// The pocket is drawn in a room of this size.
const ROOM: Size = Size {
    width: 320.0,
    height: 424.0,
};
/// The room for the cards above it.
const ABOVE: f32 = 130.0;

/// Where a card is that was pulled to `at`: up it is free at first, down there
/// is the bottom of the pocket.
fn resist(at: f32) -> f32 {
    const MOST: f32 = 220.0;
    let beyond = |over: f32, room: f32| over * room * 0.55 / 0.55f32.mul_add(over, room);
    if at < -MOST {
        -MOST - beyond(-MOST - at, 80.0)
    } else if at > 0.0 {
        beyond(at, 24.0)
    } else {
        at
    }
}

/// The pocket, whose corner is cut off for the flap.
#[derive(PartialEq)]
struct Pocket {
    scale: f32,
    /// The fill, the edge and the ink.
    colors: [Color; 3],
}

fn draw_pocket(pocket: &Pocket, canvas: &mut Canvas, _: Size) {
    const SHAPE: &str = "M12 0H196.69A8 8 0 0 1 202.34 2.34L317.66 117.66A8 8 0 0 1 320 123.31\
        V408A16 16 0 0 1 304 424H16A16 16 0 0 1 0 408V12A12 12 0 0 1 12 0Z";
    const PICTURE: &str = "M15.5 0H134.5A15.5 15.5 0 0 1 150 15.5V104.5A15.5 15.5 0 0 1 134.5 120\
        H15.5A15.5 15.5 0 0 1 0 104.5V15.5A15.5 15.5 0 0 1 15.5 0Z\
        M7 95V15.5A8.5 8.5 0 0 1 15.5 7H134.5A8.5 8.5 0 0 1 143 15.5V98L101.03 57.37\
        Q96 52.5 90.45 56.76L59.34 80.63Q53 85.5 46.27 81.17L37.05 75.25Q32 72 27.58 76.06Z\
        M27 45A16.5 16.5 0 0 1 60 45A16.5 16.5 0 0 1 27 45Z";
    let [fill, edge, ink] = pocket.colors;
    canvas.save();
    canvas.scale(pocket.scale);
    let shape = Arc::new(path(SHAPE));
    let filled = Paint::new().color(fill);
    canvas.draw_path(Arc::clone(&shape), &filled, FillRule::NonZero);
    canvas.draw_path(shape, &stroke(edge, 1.5), FillRule::NonZero);
    // Stitches along the three closed sides.
    let thread = stroke(fade(ink, 0.35), 1.5);
    let sides = [[10.0, 8.0], [10.0, 414.0], [310.0, 414.0], [310.0, 328.0]];
    let sides = sides.map(|[x, y]| Offset::new(x, y));
    for [from, to] in dashes(&sides, 4.0, 10.0) {
        canvas.draw_line(from, to, &thread);
    }
    canvas.translate(83.0, 150.0);
    let faint = Paint::new().color(fade(ink, 0.45));
    canvas.draw_path(Arc::new(path(PICTURE)), &faint, FillRule::EvenOdd);
    canvas.restore();
}

/// The corner that is folded down onto the pocket.
#[derive(PartialEq)]
struct Flap {
    /// From lying, 0, to lifted, 1.
    lift: f32,
    scale: f32,
    colors: [Color; 3],
}

fn draw_flap(flap: &Flap, canvas: &mut Canvas, _: Size) {
    const SHAPE: &str = "M0 4.83V104A16 16 0 0 0 16 120H115.17A2 2 0 0 0 116.59 116.59\
        L3.41 3.41A2 2 0 0 0 0 4.83Z";
    let [fill, edge, _] = flap.colors;
    let shape = Arc::new(path(SHAPE));
    canvas.save();
    canvas.scale(flap.scale);
    let reach = 4.0f32.mul_add(flap.lift, 1.0);
    canvas.translate(-reach, reach);
    let shadow = Paint::new().color(fade(Color::BLACK, 0.12));
    canvas.draw_path(Arc::clone(&shape), &shadow, FillRule::NonZero);
    canvas.translate(reach * 0.8, -reach * 0.8);
    let filled = Paint::new().color(fill);
    canvas.draw_path(Arc::clone(&shape), &filled, FillRule::NonZero);
    canvas.draw_path(shape, &stroke(edge, 1.5), FillRule::NonZero);
    canvas.restore();
}

impl From<PicturePocket> for Widget {
    fn from(value: PicturePocket) -> Self {
        Self::with_mounted_value(
            || Local {
                peeking: Signal::new(false),
                held: Signal::new(None),
            },
            move |local, context| value.build(local, &Theme::of(context)),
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
