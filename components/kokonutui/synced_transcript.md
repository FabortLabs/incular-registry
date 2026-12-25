# Synced transcript

A transcript that follows a recording, word by word.

```sh
cargo incular add kokonutui/synced_transcript
```

- Works with incular 0.1.6
- Also adds: button, icon, letters, pressable, theme

## Usage

```rust
use crate::ui::{
    kokonutui::synced_transcript::{Said, SyncedTranscript},
    timer::every,
};
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || (Signal::new(Duration::from_millis(5600)), Signal::new(false)),
        |(time, playing), _| {
            let second = Duration::from_secs;
            let said = [
                Said::new(
                    "Mara",
                    "So you walked the whole coast in one summer?",
                    second(0),
                    second(4),
                ),
                Said::new(
                    "Jonas",
                    "Nearly. I left out the harbour, because the bridge was closed.",
                    second(4),
                    second(9),
                ),
                Said::new("Mara", "And would you do it again?", second(9), second(11)),
            ];
            let transcript = SyncedTranscript::new(said, time.clone(), playing.clone());
            // Stands in for the recording.
            let (clock, stop) = (time.clone(), playing.clone());
            let step = Duration::from_millis(100);
            let tick = move || {
                let next = clock.get_untracked() + step;
                if next >= second(11) {
                    stop.set(false);
                    clock.set(Duration::ZERO);
                } else {
                    clock.set(next);
                }
            };
            let transcript = SizedBox::new().width(400.0).child(transcript);
            every(step, playing.clone(), tick, transcript)
        },
    )
}
```

## ui/kokonutui/synced_transcript.rs

```rust
//! A transcript that follows a recording, word by word.

use super::super::{
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    letters::position,
    pressable::Pressable,
    theme::Theme,
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{rc::Rc, time::Duration};

/// What someone says, from one time to another.
#[derive(Clone, Debug)]
pub struct Said {
    who: String,
    text: String,
    from: Duration,
    to: Duration,
}

impl Said {
    #[must_use]
    pub fn new(
        who: impl Into<String>,
        text: impl Into<String>,
        from: Duration,
        to: Duration,
    ) -> Self {
        Self {
            who: who.into(),
            text: text.into(),
            from,
            to,
        }
    }

    /// How many words are said by `time`. Long words take longer.
    #[must_use]
    pub fn words_by(&self, time: Duration) -> usize {
        let all = self.to.saturating_sub(self.from).as_secs_f32();
        let part = time.saturating_sub(self.from).as_secs_f32() / all.max(f32::EPSILON);
        let letters = position(self.text.len()).max(1.0);
        let words = self.text.split_whitespace();
        let starts = words.scan(0, |at, word| {
            let start = *at;
            *at += word.len() + 1;
            Some(position(start) / letters)
        });
        if time < self.from {
            return 0;
        }
        starts.take_while(|start| *start <= part).count()
    }
}

/// Set `time` as the recording plays. A press on a line goes there.
#[derive(Clone)]
pub struct SyncedTranscript {
    said: Rc<[Said]>,
    time: Signal<Duration>,
    playing: Signal<bool>,
}

impl SyncedTranscript {
    #[must_use]
    pub fn new(
        said: impl IntoIterator<Item = Said>,
        time: Signal<Duration>,
        playing: Signal<bool>,
    ) -> Self {
        Self {
            said: said.into_iter().collect(),
            time,
            playing,
        }
    }

    fn line(&self, index: usize) -> Widget {
        let said = self.said[index].clone();
        let now = self.time.get();
        let current = (said.from..said.to).contains(&now);
        let heard = said.words_by(now);
        let (go, from) = (self.time.clone(), said.from);
        let label = format!("{}: {}", said.who, said.text);
        Pressable::new(label, move |theme, state| {
            let words = said.text.split_whitespace().enumerate().map(|(at, word)| {
                let color = if at < heard {
                    theme.foreground
                } else {
                    theme.muted_foreground
                };
                let last = current && at + 1 == heard;
                let fill = if last {
                    theme.accent
                } else {
                    Color::TRANSPARENT
                };
                Container::new()
                    .padding(EdgeInsets::symmetric(2.0, 0.0))
                    .decoration(
                        BoxDecoration::new()
                            .color(fill)
                            .border_radius(BorderRadius::circular(4.0)),
                    )
                    .child(Text::new(word).style(Theme::text(color)))
            });
            let words = Wrap::new(words).run_spacing(2.0).spacing(1.0);
            let who = Text::new(said.who.clone()).style(Theme::small(theme.muted_foreground));
            let who = Padding::new(EdgeInsets::symmetric(2.0, 0.0), who);
            let words = Column::new([Widget::from(who), words.into()])
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .spacing(2.0);
            let fill = if state.hovered {
                theme.muted
            } else {
                Color::TRANSPARENT
            };
            let edge = if current {
                theme.primary
            } else {
                Color::TRANSPARENT
            };
            let words = Container::new()
                .padding(EdgeInsets::symmetric(12.0, 6.0))
                .decoration(BoxDecoration::new().color(fill).border(Border {
                    left: BorderSide::solid(edge, 2.0),
                    ..Border::default()
                }))
                .child(words);
            ExcludeSemantics::new(words).into()
        })
        .semantics(move |semantics| semantics.selected(current))
        .on_press(move || {
            go.set(from);
        })
        .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let playing = self.playing.get();
        let (label, glyph) = if playing {
            ("Pause", Glyph::Pause)
        } else {
            ("Play", Glyph::Play)
        };
        let toggle = self.playing.clone();
        let button = Button::icon(label, move |color| icon(glyph, 16.0, color))
            .variant(ButtonVariant::Outline)
            .on_press(move || {
                toggle.set(!playing);
            });
        let end = self
            .said
            .iter()
            .map(|said| said.to)
            .max()
            .unwrap_or_default();
        let time = |time: Duration| {
            let seconds = time.as_secs();
            format!("{}:{:02}", seconds / 60, seconds % 60)
        };
        let time = format!("{} / {}", time(self.time.get().min(end)), time(end));
        let time = Text::new(time).style(Theme::small(theme.muted_foreground));
        let head = Row::new([Widget::from(button), time.into()]).spacing(10.0);
        let lines = (0..self.said.len()).map(|index| self.line(index));
        Column::new(std::iter::once(Widget::from(head)).chain(lines))
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(8.0)
            .into()
    }
}

impl From<SyncedTranscript> for Widget {
    fn from(value: SyncedTranscript) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
