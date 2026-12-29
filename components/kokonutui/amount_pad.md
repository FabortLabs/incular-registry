# Amount pad

A keypad for an amount of money, for the mouse and the keyboard.

```sh
cargo incular add kokonutui/amount_pad
```

- Works with incular 0.1.6
- Also adds: button, figures, icon, theme

## Usage

```rust
use crate::ui::kokonutui::amount_pad::AmountPad;
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(2_450),
        |amount, _| {
            let pad = AmountPad::new(amount.clone(), |_| {}).presets([1_000, 2_500, 5_000]);
            SizedBox::new().width(280.0).child(pad).into()
        },
    )
}
```

## ui/kokonutui/amount_pad.rs

```rust
//! A keypad for an amount of money, for the mouse and the keyboard.

use super::super::{
    button::{Button, ButtonSize, ButtonVariant},
    figures::grouped,
    icon::{Glyph, icon},
    theme::Theme,
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::rc::Rc;

/// Bound to a signal with the amount in the smallest unit, such as cents.
/// While one of its buttons has the focus, digits, the point and Backspace
/// can be typed.
#[derive(Clone)]
pub struct AmountPad {
    amount: Signal<u64>,
    sign: String,
    most: u64,
    presets: Vec<u64>,
    action: String,
    on_send: Rc<dyn Fn(u64)>,
}

/// One press of a key.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PadKey {
    Digit(u8),
    Point,
    Delete,
}

/// What has been typed, such as "12." or "0.5".
///
/// It returns `typed` unchanged when the key does not fit: more than two
/// digits after the point, a second point, or more than `most` cents.
#[must_use]
pub fn typed(typed: &str, key: PadKey, most: u64) -> String {
    let mut next = typed.to_owned();
    match key {
        PadKey::Digit(digit) => {
            if next == "0" {
                next.clear();
            }
            next.push_str(&digit.to_string());
        }
        PadKey::Point if next.is_empty() => next.push_str("0."),
        PadKey::Point => next.push('.'),
        PadKey::Delete => {
            next.pop();
        }
    }
    let fits = cents(&next).is_some_and(|cents| cents <= most);
    if fits { next } else { typed.to_owned() }
}

/// The cents in `text`, if it is an amount.
#[must_use]
pub fn cents(text: &str) -> Option<u64> {
    let (whole, part) = text.split_once('.').unwrap_or((text, ""));
    if part.len() > 2 || part.contains('.') {
        return None;
    }
    let whole: u64 = if whole.is_empty() {
        0
    } else {
        whole.parse().ok()?
    };
    let part: u64 = format!("{part:0<2}").parse().ok()?;
    whole.checked_mul(100)?.checked_add(part)
}

/// `cents` as a price: "12.50" or "12.00".
#[must_use]
pub fn priced(cents: u64) -> String {
    format!("{}.{:02}", cents / 100, cents % 100)
}

/// `cents` as it would be typed: "12.50", or "12" without a part.
#[must_use]
pub fn written(cents: u64) -> String {
    let (whole, part) = (cents / 100, cents % 100);
    match (whole, part) {
        (0, 0) => String::new(),
        (_, 0) => whole.to_string(),
        _ => format!("{whole}.{part:02}"),
    }
}

impl AmountPad {
    #[must_use]
    pub fn new(amount: Signal<u64>, on_send: impl Fn(u64) + 'static) -> Self {
        Self {
            amount,
            sign: "$".into(),
            most: 1_000_000,
            presets: Vec::new(),
            action: "Send".into(),
            on_send: Rc::new(on_send),
        }
    }

    /// The sign of the currency, before the amount.
    #[must_use]
    pub fn sign(mut self, sign: impl Into<String>) -> Self {
        self.sign = sign.into();
        self
    }

    /// The largest amount. The default is 1,000,000 cents.
    #[must_use]
    pub fn most(mut self, cents: u64) -> Self {
        self.most = cents;
        self
    }

    /// Amounts to choose with one press.
    #[must_use]
    pub fn presets(mut self, cents: impl IntoIterator<Item = u64>) -> Self {
        self.presets = cents.into_iter().collect();
        self
    }

    /// The name of the button at the bottom.
    #[must_use]
    pub fn action(mut self, label: impl Into<String>) -> Self {
        self.action = label.into();
        self
    }

    fn press(&self, draft: &Signal<String>, key: PadKey) {
        let next = typed(&self.text(draft), key, self.most);
        self.amount.set(cents(&next).unwrap_or(0));
        draft.set(next);
    }

    /// What has been typed, or the amount if the app has changed it since.
    fn text(&self, draft: &Signal<String>) -> String {
        let (draft, amount) = (draft.get(), self.amount.get());
        if cents(&draft) == Some(amount) {
            draft
        } else {
            written(amount)
        }
    }

    fn money(&self, text: &str) -> String {
        let (whole, part) = text
            .split_once('.')
            .map_or((text, None), |(whole, part)| (whole, Some(part)));
        let whole = grouped(whole.parse().unwrap_or(0.0), 0);
        let part = part.map_or_default(|part| format!(".{part}"));
        format!("{}{whole}{part}", self.sign)
    }

    fn build(&self, draft: &Signal<String>, theme: &Theme) -> Widget {
        let amount = self.amount.get();
        let shown = self.money(&self.text(draft));
        let ink = if amount == 0 {
            theme.muted_foreground
        } else {
            theme.foreground
        };
        let display = Semantics::new(ExcludeSemantics::new(FittedBox::new(
            Text::new(shown.clone())
                .style(
                    TextStyle::new()
                        .font_size(44.0)
                        .line_height_absolute(56.0)
                        .font_weight(FontWeight::SEMI_BOLD)
                        .color(ink),
                )
                .max_lines(Some(1)),
        )))
        .role(SemanticRole::Status)
        .label(shown)
        .live_region(true);
        let mut parts: Vec<Widget> = vec![
            SizedBox::new()
                .height(56.0)
                .child(Center::new(display))
                .into(),
        ];
        if !self.presets.is_empty() {
            let presets = self.presets.iter().map(|preset| {
                let (amount, preset) = (self.amount.clone(), *preset);
                let button = Button::new(self.money(&written(preset)))
                    .variant(ButtonVariant::Secondary)
                    .size(ButtonSize::Small)
                    .on_press(move || {
                        amount.set(preset);
                    });
                Expanded::new(button)
            });
            parts.push(Row::new(presets).spacing(8.0).into());
        }
        parts.push(self.keys(draft));
        let on_send = self.on_send.clone();
        let send = Button::new(self.action.clone())
            .size(ButtonSize::Large)
            .enabled(amount > 0)
            .on_press(move || on_send(amount));
        parts.push(send.into());
        let column = Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(12.0);
        let (typing, draft) = (self.clone(), draft.clone());
        Focus::new(column)
            .can_request_focus(false)
            .include_semantics(false)
            .on_key_event(move |_, event| {
                let key = event.state.is_down().then(|| key_of(&event)).flatten();
                key.map_or(KeyEventResult::Ignored, |key| {
                    typing.press(&draft, key);
                    KeyEventResult::Handled
                })
            })
            .into()
    }

    fn keys(&self, draft: &Signal<String>) -> Widget {
        let key = |key: PadKey| {
            let button = match key {
                PadKey::Digit(digit) => Button::new(digit.to_string()),
                PadKey::Point => Button::new("."),
                PadKey::Delete => {
                    Button::icon("Delete", |color| icon(Glyph::ChevronLeft, 18.0, color))
                }
            };
            let (pad, draft) = (self.clone(), draft.clone());
            Expanded::new(
                button
                    .variant(ButtonVariant::Ghost)
                    .on_press(move || pad.press(&draft, key)),
            )
        };
        let rows = [
            [1, 2, 3].map(PadKey::Digit),
            [4, 5, 6].map(PadKey::Digit),
            [7, 8, 9].map(PadKey::Digit),
            [PadKey::Point, PadKey::Digit(0), PadKey::Delete],
        ];
        let rows = rows.map(|row| Row::new(row.map(key)).spacing(8.0));
        // The keys are in the same place in every language.
        Directionality::new(
            TextDirection::Ltr,
            Column::new(rows)
                .main_axis_size(MainAxisSize::Min)
                .spacing(4.0),
        )
        .into()
    }
}

fn key_of(event: &KeyboardEvent) -> Option<PadKey> {
    let shortcut = Modifiers::CONTROL | Modifiers::ALT | Modifiers::META;
    if event.modifiers.intersects(shortcut) {
        return None;
    }
    if event.code == Code::Backspace {
        return Some(PadKey::Delete);
    }
    let KeyboardKey::Character(typed) = &event.key else {
        return None;
    };
    match typed.as_str() {
        "." | "," => Some(PadKey::Point),
        digit => digit
            .parse()
            .ok()
            .filter(|digit| *digit < 10)
            .map(PadKey::Digit),
    }
}

impl From<AmountPad> for Widget {
    fn from(value: AmountPad) -> Self {
        Self::with_mounted_value(
            || Signal::new(String::new()),
            move |draft, context| value.build(draft, &Theme::of(context)),
        )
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
```
