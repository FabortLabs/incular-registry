//! A code that saves money, with a button that copies it.

use super::{
    super::{
        clipboard::Clipboard,
        countdown::countdown,
        icon::{Glyph, icon},
        pressable::Pressable,
        theme::Theme,
    },
    tile::{Shape, digits, line, tile},
};
use incular::prelude::*;
use std::time::Duration;

#[derive(Clone, Debug)]
pub struct Coupon {
    offer: String,
    text: String,
    code: String,
    ends: Option<String>,
}

impl Coupon {
    /// `offer` is large, such as "20 %".
    #[must_use]
    pub fn new(offer: impl Into<String>, text: impl Into<String>, code: impl Into<String>) -> Self {
        Self {
            offer: offer.into(),
            text: text.into(),
            code: code.into(),
            ends: None,
        }
    }

    /// How long it lasts, such as "1:59:59 left". Give a new one each second
    /// for a clock that runs.
    #[must_use]
    pub fn ends(mut self, ends: impl Into<String>) -> Self {
        self.ends = Some(ends.into());
        self
    }

    fn code(&self, copied: &Signal<bool>, clipboard: Clipboard) -> Widget {
        let (own, code, shown) = (copied.clone(), self.code.clone(), self.code.clone());
        let done = copied.get();
        let label = if done { "Copied" } else { "Copy the code" };
        let button = Pressable::new(label, move |theme, state| {
            let color = theme.card_foreground;
            let sign = if done {
                icon(Glyph::Check, 14.0, color)
            } else {
                Text::new("Copy")
                    .style(Theme::small(theme.muted_foreground))
                    .into()
            };
            let fill = if state.hovered {
                theme.accent
            } else {
                theme.muted
            };
            let words = Text::new(shown.clone()).style(Theme::label(color).letter_spacing(1.5));
            Container::new()
                .height(36.0)
                .alignment(Alignment::CENTER)
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border(Border::new(1.0, theme.border))
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .padding(EdgeInsets::symmetric(10.0, 0.0))
                .child(
                    FittedBox::new(
                        Row::new([words.into(), sign])
                            .main_axis_size(MainAxisSize::Min)
                            .spacing(8.0),
                    )
                    .fit(BoxFit::ScaleDown),
                )
                .into()
        })
        .semantics({
            let code = self.code.clone();
            move |semantics| semantics.description(code.clone())
        })
        .on_press(move || {
            if clipboard.write(&code) {
                own.set(true);
            }
        });
        if !done {
            return button.into();
        }
        let own = copied.clone();
        let end = move || {
            own.set(false);
        };
        countdown(Duration::from_secs(2), end, move |_| button.clone().into())
    }

    fn build(&self, theme: &Theme, code: Widget) -> Widget {
        let ends = self.ends.as_ref();
        let ends = ends.map(|ends| line(ends, Theme::small(theme.destructive_text())));
        let words = [
            line(&self.offer, digits(theme.card_foreground, 36.0)),
            line(&self.text, Theme::text(theme.muted_foreground)),
        ];
        let words = Column::new(words.into_iter().chain(ends))
            .main_axis_size(MainAxisSize::Min)
            .spacing(4.0);
        let content = Column::new([words.into(), code])
            .main_axis_alignment(MainAxisAlignment::SpaceBetween)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        tile(theme, Shape::Square, content)
    }
}

impl From<Coupon> for Widget {
    fn from(value: Coupon) -> Self {
        Self::with_mounted_value(
            || Signal::new(false),
            move |copied, context| {
                let code = value.code(copied, Clipboard::of(context));
                value.build(&Theme::of(context), code)
            },
        )
    }
}

// Adapted from Wigggle UI, <https://github.com/wigggle-ui/ui>, under the MIT License:
//
// Copyright (c) 2025 wigggle-ui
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
