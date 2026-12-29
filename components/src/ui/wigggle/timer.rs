//! A timer to set by the minute, or for a round of work.

use super::{
    super::{
        button::{Button, ButtonVariant},
        elapsed::elapsed,
        icon::{Glyph, icon},
        marks::{Mark, mark},
        theme::Theme,
        timer::every,
    },
    tile::{Shape, digits, line, tile},
};
use incular::prelude::*;
use std::{rc::Rc, time::Duration};

/// One minute, the least that can be set.
const MINUTE: Duration = Duration::from_mins(1);
const SECOND: Duration = Duration::from_secs(1);

/// Counts down to nothing while it runs.
#[derive(Clone)]
pub struct Timer {
    left: Signal<Duration>,
    running: Signal<bool>,
    length: Duration,
    caption: Option<String>,
    on_end: Option<Rc<dyn Fn()>>,
}

impl Timer {
    /// `length` is what it starts from, and goes back to.
    #[must_use]
    pub const fn new(left: Signal<Duration>, running: Signal<bool>, length: Duration) -> Self {
        Self {
            left,
            running,
            length,
            caption: None,
            on_end: None,
        }
    }

    /// Says what the time is for, such as "Focus", in place of the buttons
    /// that change it.
    #[must_use]
    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    /// Called when the time is over.
    #[must_use]
    pub fn on_end(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_end = Some(Rc::new(callback));
        self
    }

    fn change(&self, theme: &Theme, running: bool, left: Duration) -> Widget {
        const MOST: Duration = Duration::from_mins(99);
        let button = |label: &str, glyph: Glyph| {
            Button::icon(label, move |color| icon(glyph, 14.0, color)).variant(ButtonVariant::Ghost)
        };
        let (less, more) = (self.left.clone(), self.left.clone());
        let minutes = format!("{} min", left.as_secs().div_ceil(60));
        let minutes = line(&minutes, Theme::small(theme.muted_foreground));
        Row::new([
            button("One minute less", Glyph::Minus)
                .enabled(!running && left > MINUTE)
                .on_press(move || less.update(|left| *left = left.saturating_sub(MINUTE)))
                .into(),
            Widget::from(Expanded::new(minutes)),
            button("One minute more", Glyph::Plus)
                .enabled(!running && left < MOST)
                .on_press(move || more.update(|left| *left += MINUTE))
                .into(),
        ])
        .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let (running, left) = (self.running.get(), self.left.get());
        let head = self.caption.as_ref().map_or_else(
            || self.change(theme, running, left),
            |caption| line(caption, Theme::label(theme.card_foreground)),
        );
        let time = line(&elapsed(left), digits(theme.card_foreground, 40.0));
        let time = Semantics::new(time)
            .role(SemanticRole::Status)
            .label(self.caption.clone().unwrap_or_else(|| "Time left".into()))
            .value(elapsed(left));
        let (reset, stop, start) = (
            self.left.clone(),
            self.running.clone(),
            self.running.clone(),
        );
        let length = self.length;
        let (label, glyph) = if running {
            ("Pause", Glyph::Pause)
        } else {
            ("Start", Glyph::Play)
        };
        let buttons = Row::new(
            [
                Button::icon("Start over", |color| mark(Mark::Retry, 14.0, color)).on_press(
                    move || {
                        stop.set(false);
                        reset.set(length);
                    },
                ),
                Button::icon(label, move |color| icon(glyph, 14.0, color))
                    .enabled(!left.is_zero())
                    .on_press(move || {
                        start.set(!running);
                    }),
            ]
            .map(|button| button.variant(ButtonVariant::Outline)),
        )
        .main_axis_alignment(MainAxisAlignment::SpaceBetween);
        let content = Column::new([head, time.into(), buttons.into()])
            .main_axis_alignment(MainAxisAlignment::SpaceBetween)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        tile(theme, Shape::Square, content)
    }
}

impl From<Timer> for Widget {
    fn from(value: Timer) -> Self {
        let (left, running) = (value.left.clone(), value.running.clone());
        let (going, on_end) = (value.running.clone(), value.on_end.clone());
        let tick = move || {
            left.update(|left| *left = left.saturating_sub(SECOND));
            if left.get_untracked().is_zero() {
                running.set(false);
                if let Some(on_end) = &on_end {
                    on_end();
                }
            }
        };
        let shown = Builder::new(move |context| value.build(&Theme::of(context)));
        every(SECOND, going, tick, shown)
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
