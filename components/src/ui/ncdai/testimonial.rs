//! What somebody said, and who they are.

use super::super::{
    avatar::Avatar,
    drawing::{behind, bounds, fade},
    marks::{Mark, mark},
    pointer::following,
    theme::{Theme, hex},
};
use incular::{
    painting::{GradientStops, RadialGradient},
    prelude::*,
};

/// As wide as its parent.
#[derive(Clone)]
pub struct Testimonial {
    quote: String,
    name: String,
    about: String,
    avatar: Avatar,
    verified: bool,
    framed: bool,
    lit: bool,
}

impl Testimonial {
    /// `about` is what the person does, or where.
    #[must_use]
    pub fn new(
        quote: impl Into<String>,
        name: impl Into<String>,
        about: impl Into<String>,
    ) -> Self {
        let name = name.into();
        Self {
            quote: quote.into(),
            avatar: Avatar::new(name.clone()).size(32.0),
            name,
            about: about.into(),
            verified: false,
            framed: false,
            lit: false,
        }
    }

    /// Their picture. Defaults to the first letters of the name.
    #[must_use]
    pub fn avatar(mut self, avatar: Avatar) -> Self {
        self.avatar = avatar.size(32.0);
        self
    }

    /// Says that they are who they say.
    #[must_use]
    pub const fn verified(mut self) -> Self {
        self.verified = true;
        self
    }

    /// Draws a card around it.
    #[must_use]
    pub const fn framed(mut self) -> Self {
        self.framed = true;
        self
    }

    /// The card, with a light that follows the pointer.
    #[must_use]
    pub const fn lit(mut self) -> Self {
        self.lit = true;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let quote = Text::new(self.quote.clone())
            .style(Theme::text(theme.foreground).line_height_absolute(24.0));
        let name = Text::new(self.name.clone())
            .style(Theme::label(theme.foreground))
            .max_lines(Some(1))
            .overflow(TextOverflow::Ellipsis);
        let mut line = vec![Widget::from(Flexible::new(name))];
        if self.verified {
            let badge = mark(Mark::Done, 14.0, hex(0x38_84_ff));
            let badge = Semantics::new(badge).label("Verified");
            line.push(badge.into());
        }
        let line = Row::new(line)
            .main_axis_size(MainAxisSize::Min)
            .spacing(6.0);
        let about = Text::new(self.about.clone()).style(Theme::small(theme.muted_foreground));
        let words = Column::new([Widget::from(line), about.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(2.0);
        let author = Row::new([
            Widget::from(self.avatar.clone()),
            Expanded::new(words).into(),
        ])
        .spacing(12.0);
        let all = Column::new([Widget::from(quote), author.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(14.0);
        let all = Container::new().padding(EdgeInsets::all(16.0)).child(all);
        if self.lit {
            let theme = *theme;
            let all = Widget::from(Semantics::new(all).container(true));
            return following(move |pointer| {
                let light = Light {
                    pointer,
                    colors: [theme.card, theme.border, theme.foreground],
                };
                behind(all.clone(), light, draw)
            });
        }
        let all = if self.framed {
            all.decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(14.0)),
            )
        } else {
            all
        };
        Semantics::new(all).container(true).into()
    }
}

impl From<Testimonial> for Widget {
    fn from(value: Testimonial) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

#[derive(PartialEq)]
struct Light {
    pointer: Option<Offset>,
    /// The card, its border and the light.
    colors: [Color; 3],
}

fn draw(light: &Light, canvas: &mut Canvas, size: Size) {
    const REACH: f32 = 260.0;
    let [card, border, glow] = light.colors;
    let shape = |inset: f32| RRect::uniform(bounds(size, inset), 14.0 - inset);
    canvas.draw_rrect(shape(0.0), &Paint::new().color(border));
    canvas.draw_rrect(shape(1.0), &Paint::new().color(card));
    if let Some(at) = light.pointer {
        let stops = GradientStops::even(&[fade(glow, 0.12), fade(glow, 0.0)]);
        let paint = Paint::new().brush(RadialGradient::new(at, REACH, stops));
        canvas.draw_rrect(shape(1.0), &paint);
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
