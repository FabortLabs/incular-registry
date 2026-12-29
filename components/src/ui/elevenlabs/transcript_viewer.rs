//! A recording with its words, which light up as they are said.

use super::{
    super::{
        button::{Button, ButtonVariant},
        icon::{Glyph, icon},
        theme::Theme,
    },
    scrub_bar::{ScrubBar, seconds},
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{rc::Rc, time::Duration};

/// A word, and when it is said.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TimedWord {
    pub text: String,
    pub from: Duration,
    pub to: Duration,
}

/// Joins letters and their times, as speech services give them, to words.
#[must_use]
pub fn words(letters: impl IntoIterator<Item = (char, Duration, Duration)>) -> Vec<TimedWord> {
    let mut words: Vec<TimedWord> = Vec::new();
    let mut inside = false;
    for (letter, from, to) in letters {
        if letter.is_whitespace() {
            inside = false;
            continue;
        }
        match words.last_mut().filter(|_| inside) {
            Some(word) => {
                word.text.push(letter);
                word.to = to;
            }
            None => words.push(TimedWord {
                text: letter.into(),
                from,
                to,
            }),
        }
        inside = true;
    }
    words
}

/// The position, in seconds, and whether it plays are signals you own: move
/// the one while your app plays the sound.
#[derive(Clone)]
pub struct TranscriptViewer {
    words: Rc<[TimedWord]>,
    position: Signal<f64>,
    playing: Signal<bool>,
    length: Duration,
}

impl TranscriptViewer {
    #[must_use]
    pub fn new(
        words: impl IntoIterator<Item = TimedWord>,
        position: Signal<f64>,
        playing: Signal<bool>,
    ) -> Self {
        let words: Rc<[_]> = words.into_iter().collect();
        let length = words.iter().map(|word| word.to).max();
        Self {
            words,
            position,
            playing,
            length: length.unwrap_or_default(),
        }
    }

    /// How long the recording is, should it go on after the last word.
    #[must_use]
    pub const fn length(mut self, length: Duration) -> Self {
        self.length = length;
        self
    }

    fn text(&self, theme: &Theme) -> Widget {
        let now = seconds(self.position.get());
        // The word that is said now, or was last.
        let current = self.words.iter().rposition(|word| word.from <= now);
        let done = now >= self.length;
        let words = self.words.iter().enumerate().map(|(index, word)| {
            let is_current = !done && current == Some(index) && !now.is_zero();
            let (fill, color) = if is_current {
                (theme.primary, theme.primary_foreground)
            } else if done || current.is_some_and(|current| index < current) {
                (Color::TRANSPARENT, theme.foreground)
            } else {
                (Color::TRANSPARENT, theme.muted_foreground)
            };
            let style = Theme::text(color)
                .font_size(20.0)
                .line_height_absolute(30.0);
            Container::new()
                .padding(EdgeInsets::symmetric(3.0, 0.0))
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border_radius(BorderRadius::circular(4.0)),
                )
                .child(Text::new(word.text.clone()).style(style))
        });
        let text: Vec<_> = self.words.iter().map(|word| word.text.as_str()).collect();
        Semantics::new(ExcludeSemantics::new(Wrap::new(words).run_spacing(2.0)))
            .label(text.join(" "))
            .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let playing = self.playing.get();
        let (label, glyph) = if playing {
            ("Pause", Glyph::Pause)
        } else {
            ("Play", Glyph::Play)
        };
        let (toggle, position, length) = (
            self.playing.clone(),
            self.position.clone(),
            self.length.as_secs_f64(),
        );
        let button = Button::icon(label, move |color| icon(glyph, 18.0, color))
            .variant(ButtonVariant::Outline)
            .on_press(move || {
                if !playing && position.get_untracked() >= length {
                    position.set(0.0);
                }
                toggle.set(!playing);
            });
        let scrub = ScrubBar::new("Position", self.position.clone(), self.length);
        let controls = Row::new([Widget::from(button), Expanded::new(scrub).into()])
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(14.0);
        Column::new([self.text(theme), controls.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(18.0)
            .into()
    }
}

impl From<TranscriptViewer> for Widget {
    fn from(value: TranscriptViewer) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from ElevenLabs UI, <https://github.com/elevenlabs/ui>, under the MIT License:
//
// Copyright (c) 2025 Eleven Labs Inc.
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
