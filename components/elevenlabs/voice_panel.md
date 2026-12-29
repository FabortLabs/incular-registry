# Voice panel

Something that your voice fills in or steers, such as a form or a page.

```sh
cargo incular add elevenlabs/voice_panel
```

- Works with incular 0.1.6
- Also adds: elevenlabs/voice_button, theme

## Usage

```rust
use crate::ui::{
    elevenlabs::{
        voice_button::{VoiceButton, VoiceState},
        voice_panel::VoicePanel,
    },
    input::Input, timer::every,
};
use incular::prelude::*;
use std::{rc::Rc, time::Duration};

/// A button that listens for a while, and calls `done` with what it heard.
fn listening(
    state: &Signal<VoiceState>,
    done: impl Fn() + 'static,
    build: impl FnOnce(VoiceButton) -> VoicePanel,
) -> Widget {
    let now = state.get();
    let next = state.clone();
    let button = VoiceButton::new(
        if now == VoiceState::Idle {
            "Speak"
        } else {
            "Stop"
        },
        now,
    )
    .levels([0.3, 0.7, 0.5, 0.9, 0.4, 0.6, 0.8, 0.3, 0.5])
    .on_press(move || {
        next.set(match now {
            VoiceState::Recording => VoiceState::Processing,
            _ => VoiceState::Recording,
        });
    });
    let own = state.clone();
    let running = Signal::new(matches!(
        now,
        VoiceState::Recording | VoiceState::Processing
    ));
    let step = move || match own.get_untracked() {
        VoiceState::Recording => {
            own.set(VoiceState::Processing);
        }
        VoiceState::Processing => {
            done();
            own.set(VoiceState::Success);
        }
        _ => {}
    };
    let panel = every(Duration::from_millis(1400), running, step, build(button));
    SizedBox::new().width(460.0).child(panel).into()
}

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || {
            let fields = [(); 2].map(|()| TextEditingController::new());
            (Signal::new(VoiceState::Idle), Rc::new(fields))
        },
        |(state, fields), _| {
            let filled = fields.clone();
            let done = move || {
                filled[0].set_text("Maya");
                filled[1].set_text("Lindqvist");
            };
            let form = ["First name", "Last name"].into_iter().zip(fields.iter());
            let form = form.map(|(name, words)| {
                Expanded::new(Input::new(name, words.clone()).placeholder(name))
            });
            let form = Row::new(form).spacing(12.0);
            listening(state, done, |button| {
                VoicePanel::new(
                    "Your name",
                    "Say it, and check what was heard",
                    button,
                    form,
                )
            })
        },
    )
}
```

## Examples

### Goes to a page.

```rust
use crate::ui::{
    elevenlabs::{
        voice_button::{VoiceButton, VoiceState},
        voice_panel::VoicePanel,
    },
    theme::Theme, timer::every,
};
use incular::prelude::*;
use std::time::Duration;

/// A button that listens for a while, and calls `done` with what it heard.
fn listening(
    state: &Signal<VoiceState>,
    done: impl Fn() + 'static,
    build: impl FnOnce(VoiceButton) -> VoicePanel,
) -> Widget {
    let now = state.get();
    let next = state.clone();
    let button = VoiceButton::new(
        if now == VoiceState::Idle {
            "Speak"
        } else {
            "Stop"
        },
        now,
    )
    .levels([0.3, 0.7, 0.5, 0.9, 0.4, 0.6, 0.8, 0.3, 0.5])
    .on_press(move || {
        next.set(match now {
            VoiceState::Recording => VoiceState::Processing,
            _ => VoiceState::Recording,
        });
    });
    let own = state.clone();
    let running = Signal::new(matches!(
        now,
        VoiceState::Recording | VoiceState::Processing
    ));
    let step = move || match own.get_untracked() {
        VoiceState::Recording => {
            own.set(VoiceState::Processing);
        }
        VoiceState::Processing => {
            done();
            own.set(VoiceState::Success);
        }
        _ => {}
    };
    let panel = every(Duration::from_millis(1400), running, step, build(button));
    SizedBox::new().width(460.0).child(panel).into()
}

pub fn navigation() -> Widget {
    Widget::with_mounted_value(
        || (Signal::new(VoiceState::Idle), Signal::new(0_usize)),
        |(state, page), context| {
            let theme = Theme::of(context);
            let pages = [
                ("Home", "The newest things from everyone you follow."),
                (
                    "Settings",
                    "Your account, how it looks, and what it tells you.",
                ),
                ("Orders", "Three orders are on their way to you."),
            ];
            let (name, about) = pages[page.get() % pages.len()];
            let own = page.clone();
            let done = move || own.update(|page| *page += 1);
            let words = Column::new([
                Text::new(name).style(Theme::title(theme.foreground)),
                Text::new(about).style(Theme::text(theme.muted_foreground)),
            ])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(6.0);
            let content = Container::new()
                .height(130.0)
                .padding(EdgeInsets::all(20.0))
                .alignment(Alignment::TOP_LEFT)
                .decoration(
                    BoxDecoration::new()
                        .color(theme.muted)
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(words);
            listening(state, done, |button| {
                let about = "For example, “Take me to the settings”";
                VoicePanel::new("Go somewhere", about, button, content)
            })
        },
    )
}
```

## ui/elevenlabs/voice_panel.rs

```rust
//! Something that your voice fills in or steers, such as a form or a page.

use super::{super::theme::Theme, voice_button::VoiceButton};
use incular::prelude::*;

/// As wide as its parent.
#[derive(Clone)]
pub struct VoicePanel {
    title: String,
    about: String,
    button: VoiceButton,
    content: Widget,
    error: Option<String>,
}

impl VoicePanel {
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        about: impl Into<String>,
        button: VoiceButton,
        content: impl Into<Widget>,
    ) -> Self {
        Self {
            title: title.into(),
            about: about.into(),
            button,
            content: content.into(),
            error: None,
        }
    }

    /// Why nothing was understood.
    #[must_use]
    pub fn error(mut self, error: Option<String>) -> Self {
        self.error = error;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let title = Text::new(self.title.clone()).style(Theme::title(theme.foreground));
        let about = Text::new(self.about.clone()).style(Theme::text(theme.muted_foreground));
        let mut words = vec![Widget::from(title), about.into()];
        words.extend(self.error.clone().map(|error| {
            let error = Text::new(error).style(Theme::text(theme.destructive_text()));
            Widget::from(Semantics::new(error).live_region(true))
        }));
        let words = Column::new(words)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(4.0);
        let head = Row::new([
            Widget::from(Expanded::new(words)),
            self.button.clone().into(),
        ])
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(16.0);
        let all = Column::new([Widget::from(head), self.content.clone()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(24.0);
        Container::new()
            .padding(EdgeInsets::all(24.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(14.0)),
            )
            .child(all)
            .into()
    }
}

impl From<VoicePanel> for Widget {
    fn from(value: VoicePanel) -> Self {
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
