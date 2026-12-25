# Speech input

A button that listens and shows the words as they are heard.

```sh
cargo incular add elevenlabs/speech_input
```

- Works with incular 0.1.6
- Also adds: button, elevenlabs/microphone, icon, marks, theme

## Usage

```rust
use crate::ui::{
    elevenlabs::speech_input::{Heard, SpeechInput},
    timer::every,
};
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    let (listening, heard) = (Signal::new(true), Signal::new(said(3)));
    let input = SpeechInput::new(listening.clone(), heard.clone(), |_| {});
    // Your speech recognition sets the words; here, they are always the same.
    let listen = move || {
        if listening.get() {
            let count = heard.get().text().split_whitespace().count();
            heard.set(said(count + 1));
        }
    };
    every(Duration::from_millis(350), Signal::new(true), listen, input)
}

fn said(count: usize) -> Heard {
    let words = "Remind me to water the pears when I am back from the harbour";
    let words: Vec<&str> = words.split(' ').take(count).collect();
    let certain = words.len().saturating_sub(2);
    Heard {
        certain: words[..certain].join(" "),
        maybe: words[certain..].join(" "),
    }
}
```

## ui/elevenlabs/speech_input.rs

```rust
//! A button that listens and shows the words as they are heard.

use super::{
    super::{
        button::{Button, ButtonVariant},
        icon::{Glyph, icon},
        marks::{Mark, mark},
        theme::Theme,
    },
    microphone::microphone,
};
use incular::{prelude::*, widgets::AnimatedSize};
use std::{rc::Rc, time::Duration};

/// What was heard: the words that are certain, and those that may change.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Heard {
    pub certain: String,
    pub maybe: String,
}

impl Heard {
    /// All of it.
    #[must_use]
    pub fn text(&self) -> String {
        let text = format!("{} {}", self.certain.trim(), self.maybe.trim());
        text.trim().to_string()
    }
}

/// Whether it listens, and what it heard, are signals you own. Set the words
/// from your speech recognition.
#[derive(Clone)]
pub struct SpeechInput {
    listening: Signal<bool>,
    heard: Signal<Heard>,
    on_done: Rc<dyn Fn(String)>,
}

impl SpeechInput {
    /// `on_done` is given the words when people accept them.
    #[must_use]
    pub fn new(
        listening: Signal<bool>,
        heard: Signal<Heard>,
        on_done: impl Fn(String) + 'static,
    ) -> Self {
        Self {
            listening,
            heard,
            on_done: Rc::new(on_done),
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        let on = self.listening.get();
        let mut parts: Vec<Widget> = Vec::new();
        let (listening, heard, done) = (
            self.listening.clone(),
            self.heard.clone(),
            self.on_done.clone(),
        );
        if on {
            let (stop, drop) = (self.listening.clone(), self.heard.clone());
            let cancel = Button::icon("Cancel", |color| icon(Glyph::Close, 16.0, color))
                .variant(ButtonVariant::Ghost)
                .on_press(move || {
                    stop.set(false);
                    drop.set(Heard::default());
                });
            let words = self.heard.get();
            let (certain, maybe) = (words.certain.trim(), words.maybe.trim());
            let words: Widget = if certain.is_empty() && maybe.is_empty() {
                Text::new("Listening")
                    .style(Theme::text(theme.muted_foreground))
                    .into()
            } else {
                // The end is what was just said.
                let word = |text: &str, color| {
                    Text::new(text.to_string()).style(Theme::text(color)).into()
                };
                let mut words: Vec<Widget> = Vec::new();
                if !certain.is_empty() {
                    words.push(word(certain, theme.foreground));
                }
                if !maybe.is_empty() {
                    words.push(word(maybe, theme.muted_foreground));
                }
                Wrap::new(words).spacing(4.0).into()
            };
            let words = Semantics::new(words).live_region(true);
            let words =
                ConstrainedBox::new(Constraints::new(60.0, 260.0, 0.0, f32::INFINITY), words);
            parts.push(cancel.into());
            parts.push(Flexible::new(words).into());
        }
        let label = if on { "Use these words" } else { "Speak" };
        let main = Button::icon(label, move |color| {
            if on {
                mark(Mark::Stop, 14.0, color)
            } else {
                microphone(18.0, color, false)
            }
        })
        .on_press(move || {
            if on {
                listening.set(false);
                let words = heard.get_untracked().text();
                heard.set(Heard::default());
                if !words.is_empty() {
                    done(words);
                }
            } else {
                heard.set(Heard::default());
                listening.set(true);
            }
        });
        parts.push(main.into());
        let row = Row::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .spacing(8.0);
        let row = Container::new()
            .padding(EdgeInsets::all(4.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.background)
                    .border(Border::new(
                        1.0,
                        if on { theme.input } else { theme.background },
                    ))
                    .border_radius(BorderRadius::circular(theme.radius * 1.5)),
            )
            .child(row);
        AnimatedSize::new(Duration::from_millis(200), row).into()
    }
}

impl From<SpeechInput> for Widget {
    fn from(value: SpeechInput) -> Self {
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
```
