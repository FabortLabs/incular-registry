//! A card that lets some lines through and stops others.

use super::super::{
    drawing::{fade, filling},
    letters::position,
    motion::glide,
    theme::{Theme, hex},
};
use incular::{
    painting::{GradientStops, LinearGradient, RadialGradient},
    prelude::*,
    widgets::ExcludeSemantics,
};
use std::{rc::Rc, time::Duration};

/// What says that something is being checked. As wide as its parent.
#[derive(Clone, Debug)]
pub struct Checkpoint {
    name: String,
    message: String,
    lines: Rc<[bool]>,
    width: f32,
}

impl Checkpoint {
    #[must_use]
    pub fn new(name: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            message: message.into(),
            lines: Rc::new([true, false, true, false, true, false]),
            width: 300.0,
        }
    }

    /// Whether each line, from the top, is let through.
    #[must_use]
    pub fn lines(mut self, lines: impl IntoIterator<Item = bool>) -> Self {
        self.lines = lines.into_iter().collect();
        self
    }

    /// Of the card. Defaults to 300.
    #[must_use]
    pub const fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let dots = [1.0, 0.45, 0.25].map(|light| {
            Container::new().width(5.0).height(5.0).decoration(
                BoxDecoration::new()
                    .color(fade(theme.foreground, light))
                    .border_radius(BorderRadius::circular(3.0)),
            )
        });
        let accent = Container::new().width(3.0).height(20.0).decoration(
            BoxDecoration::new()
                .color(hex(PASSES))
                .border_radius(BorderRadius::circular(2.0)),
        );
        let name = Text::new(self.name.clone()).style(Theme::label(theme.foreground));
        let head = Row::new([
            Widget::from(accent),
            Expanded::new(name).into(),
            ExcludeSemantics::new(
                Row::new(dots)
                    .main_axis_size(MainAxisSize::Min)
                    .spacing(3.0),
            )
            .into(),
        ])
        .spacing(8.0);
        let side = BorderSide::new(theme.border, 1.0, BorderStyle::Solid);
        let none = BorderSide::NONE;
        let message = Container::new()
            .padding(EdgeInsets::only(14.0, 0.0, 0.0, 0.0))
            .decoration(
                BoxDecoration::new()
                    .directional_border(BorderDirectional::only(none, side, none, none)),
            )
            .child(Text::new(self.message.clone()).style(Theme::small(theme.muted_foreground)));
        let content = Column::new([Widget::from(head), message.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(12.0);
        let card = Container::new()
            .width(self.width)
            .padding(EdgeInsets::symmetric(20.0, 16.0))
            .decoration(theme.popover_decoration())
            .child(content);
        let (lines, width) = (Rc::clone(&self.lines), self.width);
        let lines = glide(0.0, 1.0, Duration::from_millis(1500), move |time| {
            filling((Rc::clone(&lines), width, time), draw)
        });
        let card = Padding::new(
            EdgeInsets::symmetric(0.0, 40.0),
            Center::new(card).height_factor(1.0),
        );
        ClipRect::new(Stack::new([
            Widget::from(Positioned::fill(IgnorePointer::new(lines))),
            card.into(),
        ]))
        .into()
    }
}

const PASSES: u32 = 0x25_63_eb;
const STOPS: u32 = 0xef_44_44;

fn draw((lines, card, time): &(Rc<[bool]>, f32, f32), canvas: &mut Canvas, size: Size) {
    /// Between two lines.
    const GAP: f32 = 20.0;
    let first = (position(lines.len().saturating_sub(1))).mul_add(-GAP / 2.0, size.height / 2.0);
    let edge = ((size.width - card) / 2.0).max(0.0);
    for (index, passes) in lines.iter().enumerate() {
        // Each starts a little after the one over it.
        let grown = position(index).mul_add(-0.06, *time) / 0.7;
        let grown = grown.clamp(0.0, 1.0);
        let y = position(index).mul_add(GAP, first);
        let far = if *passes { size.width } else { edge };
        let color = hex(if *passes { PASSES } else { STOPS });
        let light = [0.0, 0.35, 0.8, 0.8].map(|light| fade(color, light));
        let (from, to) = (Offset::new(0.0, y), Offset::new(far.max(1.0), y));
        let paint = LinearGradient::new(from, to, GradientStops::even(&light));
        let line = Rect::from_origin_size(Offset::new(0.0, y - 1.0), Size::new(far * grown, 2.0));
        canvas.draw_rect(line, &Paint::new().brush(paint));
        let there = ((grown - 0.85) / 0.15).clamp(0.0, 1.0);
        if !passes && there > 0.0 {
            let at = Offset::new(edge - 4.0, y);
            let glow = GradientStops::even(&[fade(color, 0.4 * there), fade(color, 0.0)]);
            let glow = Paint::new().brush(RadialGradient::new(at, 12.0, glow));
            canvas.draw_circle(at, 12.0, &glow);
            canvas.draw_circle(at, 3.5, &Paint::new().color(fade(color, there)));
        }
    }
}

impl From<Checkpoint> for Widget {
    fn from(value: Checkpoint) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Cult UI, <https://github.com/nolly-studio/cult-ui>, under the MIT License:
//
// Copyright (c) 2023 Jordan-Gilliam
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
