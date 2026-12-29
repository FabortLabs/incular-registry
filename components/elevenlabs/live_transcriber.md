# Live transcriber

Shows what you say while you say it.

```sh
cargo incular add elevenlabs/live_transcriber
```

- Works with incular 0.1.6
- Also adds: button, drawing, elevenlabs/conversation_bar, elevenlabs/copy_text, elevenlabs/speech_input, motion, motionprimitives/text_shimmer, promptkit/chat_container, select, theme

## Usage

```rust
use crate::ui::{
    elevenlabs::{
        conversation_bar::{BarAction, Call},
        live_transcriber::LiveTranscriber, speech_input::Heard,
    },
    timer::every,
};
use incular::prelude::*;
use std::time::Duration;

const SPEECH: &str = "The tide comes in twice a day here. In the morning the boats leave \
    with it, and by the evening they are back with whatever the sea was willing to give.";

/// What is heard of the first words. The last few may still change.
fn heard(count: usize) -> Heard {
    let words: Vec<_> = SPEECH.split_whitespace().take(count).collect();
    let (certain, maybe) = words.split_at(count.saturating_sub(3).min(words.len()));
    Heard {
        certain: certain.join(" "),
        maybe: maybe.join(" "),
    }
}

fn example(start: Call, words: usize) -> Widget {
    Widget::with_mounted_value(
        move || {
            let on = Signal::new(start != Call::Ended);
            let language = Signal::new(None);
            (Signal::new(start), Signal::new(words), on, language)
        },
        move |(call, count, on, language), _| {
            let (act, run, zero) = (call.clone(), on.clone(), count.clone());
            let languages = ["English", "French", "German", "Japanese", "Spanish"];
            let page = LiveTranscriber::new(
                call.clone(),
                Signal::new(heard(count.get())),
                language.clone(),
                languages,
                move |action| {
                    let starts = action == BarAction::Start;
                    zero.set(0);
                    act.set(if starts {
                        Call::Connecting
                    } else {
                        Call::Ended
                    });
                    run.set(starts);
                },
            );
            let (call, count) = (call.clone(), count.clone());
            let hear = move || {
                let most = SPEECH.split_whitespace().count() + 4;
                call.set(Call::Connected);
                count.update(|count| *count = (*count + 1).min(most));
            };
            let page = every(Duration::from_millis(350), on.clone(), hear, page);
            SizedBox::new()
                .width(480.0)
                .height(360.0)
                .child(page)
                .into()
        },
    )
}

pub fn preview() -> Widget {
    example(Call::Ended, 0)
}
```

## Examples

### Listening

```rust
use crate::ui::{
    elevenlabs::{
        conversation_bar::{BarAction, Call},
        live_transcriber::LiveTranscriber, speech_input::Heard,
    },
    timer::every,
};
use incular::prelude::*;
use std::time::Duration;

const SPEECH: &str = "The tide comes in twice a day here. In the morning the boats leave \
    with it, and by the evening they are back with whatever the sea was willing to give.";

/// What is heard of the first words. The last few may still change.
fn heard(count: usize) -> Heard {
    let words: Vec<_> = SPEECH.split_whitespace().take(count).collect();
    let (certain, maybe) = words.split_at(count.saturating_sub(3).min(words.len()));
    Heard {
        certain: certain.join(" "),
        maybe: maybe.join(" "),
    }
}

fn example(start: Call, words: usize) -> Widget {
    Widget::with_mounted_value(
        move || {
            let on = Signal::new(start != Call::Ended);
            let language = Signal::new(None);
            (Signal::new(start), Signal::new(words), on, language)
        },
        move |(call, count, on, language), _| {
            let (act, run, zero) = (call.clone(), on.clone(), count.clone());
            let languages = ["English", "French", "German", "Japanese", "Spanish"];
            let page = LiveTranscriber::new(
                call.clone(),
                Signal::new(heard(count.get())),
                language.clone(),
                languages,
                move |action| {
                    let starts = action == BarAction::Start;
                    zero.set(0);
                    act.set(if starts {
                        Call::Connecting
                    } else {
                        Call::Ended
                    });
                    run.set(starts);
                },
            );
            let (call, count) = (call.clone(), count.clone());
            let hear = move || {
                let most = SPEECH.split_whitespace().count() + 4;
                call.set(Call::Connected);
                count.update(|count| *count = (*count + 1).min(most));
            };
            let page = every(Duration::from_millis(350), on.clone(), hear, page);
            SizedBox::new()
                .width(480.0)
                .height(360.0)
                .child(page)
                .into()
        },
    )
}

pub fn listening() -> Widget {
    example(Call::Connected, 19)
}
```

## ui/elevenlabs/live_transcriber.rs

```rust
//! Shows what you say while you say it.

use super::{
    super::{
        button::Button,
        drawing::{fade, filling},
        motion::Looping,
        motionprimitives::text_shimmer::TextShimmer,
        promptkit::chat_container::ChatContainer,
        select::{Select, SelectOption},
        theme::{Theme, hex},
    },
    conversation_bar::{BarAction, Call},
    copy_text::copy_text,
    speech_input::Heard,
};
use incular::{
    painting::{GradientStop, GradientStops, RadialGradient},
    prelude::*,
    widgets::ExcludeSemantics,
};
use std::{f32::consts::TAU, rc::Rc, time::Duration};

/// How far it is, what was heard, and the language are signals you own.
/// Fills its parent, which must bound it.
#[derive(Clone)]
pub struct LiveTranscriber {
    call: Signal<Call>,
    heard: Signal<Heard>,
    language: Signal<Option<String>>,
    languages: Rc<[String]>,
    error: Option<String>,
    on_action: Rc<dyn Fn(BarAction)>,
}

impl LiveTranscriber {
    /// `on_action` is told when to start and when to end.
    #[must_use]
    pub fn new(
        call: Signal<Call>,
        heard: Signal<Heard>,
        language: Signal<Option<String>>,
        languages: impl IntoIterator<Item = impl Into<String>>,
        on_action: impl Fn(BarAction) + 'static,
    ) -> Self {
        Self {
            call,
            heard,
            language,
            languages: languages.into_iter().map(Into::into).collect(),
            error: None,
            on_action: Rc::new(on_action),
        }
    }

    /// Why it stopped.
    #[must_use]
    pub fn error(mut self, error: Option<String>) -> Self {
        self.error = error;
        self
    }

    fn start(&self, theme: &Theme) -> Widget {
        let title = Text::new("Live transcription").style(Theme::title(theme.foreground));
        let about = self.error.as_ref().map_or_else(
            || {
                let about = "Speak, and read along as you do";
                Text::new(about).style(Theme::text(theme.muted_foreground))
            },
            |error| Text::new(error.clone()).style(Theme::text(theme.destructive_text())),
        );
        let title = Column::new([title, about])
            .main_axis_size(MainAxisSize::Min)
            .spacing(6.0);
        let languages = self.languages.iter();
        let languages = languages.map(|name| SelectOption::new(name.clone(), name.clone()));
        let select = Select::new("Language", self.language.clone(), languages)
            .placeholder("Detect the language");
        let tell = self.on_action.clone();
        let start = Button::new("Start transcribing").on_press(move || tell(BarAction::Start));
        let all = Column::new([
            Widget::from(Center::new(title).height_factor(1.0)),
            select.into(),
            start.into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(20.0);
        let all = SizedBox::new().width(300.0).child(all);
        Center::new(all).into()
    }

    fn waiting(text: &str, theme: &Theme) -> Widget {
        let style = Theme::text(theme.muted_foreground)
            .font_size(24.0)
            .line_height_absolute(32.0);
        Center::new(TextShimmer::new(text).style(style)).into()
    }

    fn words(heard: &Heard, theme: &Theme) -> Widget {
        let style = |color| {
            Theme::text(color)
                .font_size(20.0)
                .line_height_absolute(32.0)
        };
        let part = |text: &str, color| {
            // Each part is its own text, for what may change to be pale.
            text.split_whitespace()
                .map(|word| Widget::from(Text::new(word).style(style(color))))
                .collect::<Vec<_>>()
        };
        let mut words = part(&heard.certain, theme.foreground);
        words.extend(part(&heard.maybe, theme.muted_foreground));
        let words = Wrap::new(words).spacing(6.0);
        let words = Semantics::new(ExcludeSemantics::new(words)).label(heard.text());
        let words = Padding::new(EdgeInsets::symmetric(24.0, 8.0), words);
        ChatContainer::new("Transcript", [words]).into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let call = self.call.get();
        let heard = self.heard.get();
        let text = heard.text();
        let inside = match call {
            Call::Ended => self.start(theme),
            Call::Connecting => Self::waiting("Connecting…", theme),
            Call::Connected if text.is_empty() => Self::waiting("Say something…", theme),
            Call::Connected => Self::words(&heard, theme),
        };
        let mut parts = vec![Widget::from(Expanded::new(inside))];
        if call != Call::Ended {
            let tell = self.on_action.clone();
            let stop = Button::new("Stop").on_press(move || tell(BarAction::End));
            let buttons = Row::new([Widget::from(stop), copy_text(text)])
                .main_axis_size(MainAxisSize::Min)
                .spacing(8.0);
            parts.push(Padding::new(EdgeInsets::all(20.0), buttons).into());
        }
        let parts = Column::new(parts);
        let mut layers: Vec<Widget> = Vec::new();
        if call != Call::Ended {
            let light = if call == Call::Connected { 0.5 } else { 0.2 };
            let color = fade(hex(0x5b_7f_b9), light);
            let glow = Looping::new(Duration::from_secs(8), move |phase| {
                filling(Glow { phase, color }, draw)
            });
            layers.push(Positioned::fill(glow).into());
        }
        layers.push(Positioned::fill(parts).into());
        ClipRect::new(Stack::new(layers)).into()
    }
}

#[derive(PartialEq)]
struct Glow {
    phase: f32,
    color: Color,
}

/// A light under the lower edge that sways.
fn draw(glow: &Glow, canvas: &mut Canvas, size: Size) {
    let turn = glow.phase * TAU;
    for (side, pace) in [(0.3, 1.0), (0.7, 2.0)] {
        let sway = (turn * pace).sin() * 0.12;
        let at = Offset::new((side + sway) * size.width, size.height * 1.1);
        let reach = size.width * (turn.cos() * pace).mul_add(0.02, 0.42);
        let stops = GradientStops::new(vec![
            GradientStop {
                offset: 0.0,
                color: glow.color,
            },
            GradientStop {
                offset: 1.0,
                color: fade(glow.color, 0.0),
            },
        ]);
        let paint = Paint::new().brush(RadialGradient::new(at, reach, stops));
        canvas.draw_circle(at, reach, &paint);
    }
}

impl From<LiveTranscriber> for Widget {
    fn from(value: LiveTranscriber) -> Self {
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
