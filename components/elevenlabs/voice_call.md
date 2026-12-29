# Voice call

A call with an agent: its orb, its name, and the button that calls it.

```sh
cargo incular add elevenlabs/voice_call
```

- Works with incular 0.1.6
- Also adds: button, elevenlabs/conversation_bar, elevenlabs/orb, elevenlabs/phone, motionprimitives/text_shimmer, theme

## Usage

```rust
use crate::ui::{
    drawing::scatter,
    elevenlabs::{
        conversation_bar::{BarAction, Call},
        voice_call::VoiceCall,
    },
    timer::every,
};
use incular::prelude::*;
use std::time::Duration;

fn example(start: Call) -> Widget {
    Widget::with_mounted_value(
        move || {
            let on = Signal::new(start != Call::Ended);
            (
                Signal::new(start),
                Signal::new(0.2_f32),
                on,
                Signal::new(0_u16),
            )
        },
        |(call, level, on, tick), _| {
            let (act, run) = (call.clone(), on.clone());
            let card = VoiceCall::new(
                "Customer care",
                "Ask about an order",
                call.clone(),
                level.clone(),
                move |action| {
                    let starts = action == BarAction::Start;
                    act.set(if starts {
                        Call::Connecting
                    } else {
                        Call::Ended
                    });
                    run.set(starts);
                },
            );
            let (call, level, tick) = (call.clone(), level.clone(), tick.clone());
            // Stands in for the agent, who answers after a while.
            let talk = move || {
                let now = tick.get_untracked().wrapping_add(1);
                tick.set(now);
                if now.is_multiple_of(12) && call.get_untracked() == Call::Connecting {
                    call.set(Call::Connected);
                }
                if call.get_untracked() == Call::Connected {
                    level.set(scatter(now));
                }
            };
            let card = every(Duration::from_millis(120), on.clone(), talk, card);
            SizedBox::new().width(340.0).child(card).into()
        },
    )
}

pub fn preview() -> Widget {
    example(Call::Ended)
}
```

## Examples

### Connected

```rust
use crate::ui::{
    drawing::scatter,
    elevenlabs::{
        conversation_bar::{BarAction, Call},
        voice_call::VoiceCall,
    },
    timer::every,
};
use incular::prelude::*;
use std::time::Duration;

fn example(start: Call) -> Widget {
    Widget::with_mounted_value(
        move || {
            let on = Signal::new(start != Call::Ended);
            (
                Signal::new(start),
                Signal::new(0.2_f32),
                on,
                Signal::new(0_u16),
            )
        },
        |(call, level, on, tick), _| {
            let (act, run) = (call.clone(), on.clone());
            let card = VoiceCall::new(
                "Customer care",
                "Ask about an order",
                call.clone(),
                level.clone(),
                move |action| {
                    let starts = action == BarAction::Start;
                    act.set(if starts {
                        Call::Connecting
                    } else {
                        Call::Ended
                    });
                    run.set(starts);
                },
            );
            let (call, level, tick) = (call.clone(), level.clone(), tick.clone());
            // Stands in for the agent, who answers after a while.
            let talk = move || {
                let now = tick.get_untracked().wrapping_add(1);
                tick.set(now);
                if now.is_multiple_of(12) && call.get_untracked() == Call::Connecting {
                    call.set(Call::Connected);
                }
                if call.get_untracked() == Call::Connected {
                    level.set(scatter(now));
                }
            };
            let card = every(Duration::from_millis(120), on.clone(), talk, card);
            SizedBox::new().width(340.0).child(card).into()
        },
    )
}

pub fn connected() -> Widget {
    example(Call::Connected)
}
```

## ui/elevenlabs/voice_call.rs

```rust
//! A call with an agent: its orb, its name, and the button that calls it.

use super::{
    super::{
        button::{Button, ButtonVariant},
        motionprimitives::text_shimmer::TextShimmer,
        theme::{Theme, hex},
    },
    conversation_bar::{BarAction, Call},
    orb::Orb,
    phone::phone,
};
use incular::prelude::*;
use std::rc::Rc;

/// How far the call is and how loud it is are signals you own.
#[derive(Clone)]
pub struct VoiceCall {
    name: String,
    about: String,
    call: Signal<Call>,
    level: Signal<f32>,
    error: Option<String>,
    on_action: Rc<dyn Fn(BarAction)>,
}

/// How far a call is, in words. `ended` is shown when there is none.
pub(super) fn status(call: Call, ended: &str, error: Option<&str>, theme: &Theme) -> Widget {
    let style = Theme::text(theme.muted_foreground);
    let text: Widget = match (error, call) {
        (Some(error), _) => {
            let style = style.color(theme.destructive_text());
            Text::new(error).style(style).into()
        }
        (None, Call::Ended) => Text::new(ended).style(style).into(),
        (None, Call::Connecting) => TextShimmer::new("Connecting").style(style).into(),
        (None, Call::Connected) => {
            let dot = Container::new().width(8.0).height(8.0).decoration(
                BoxDecoration::new()
                    .color(hex(0x22_c5_5e))
                    .border_radius(BorderRadius::circular(4.0)),
            );
            let text = Text::new("Connected").style(style.color(theme.foreground));
            Row::new([Widget::from(dot), text.into()])
                .main_axis_size(MainAxisSize::Min)
                .spacing(8.0)
                .into()
        }
    };
    Semantics::new(text).live_region(true).into()
}

impl VoiceCall {
    /// `on_action` is told when to start and when to end.
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        about: impl Into<String>,
        call: Signal<Call>,
        level: Signal<f32>,
        on_action: impl Fn(BarAction) + 'static,
    ) -> Self {
        Self {
            name: name.into(),
            about: about.into(),
            call,
            level,
            error: None,
            on_action: Rc::new(on_action),
        }
    }

    /// Why the call failed.
    #[must_use]
    pub fn error(mut self, error: Option<String>) -> Self {
        self.error = error;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        const ORB: f32 = 128.0;
        let orb = Orb::new(self.name.clone(), self.level.clone());
        let orb = Container::new()
            .width(ORB)
            .height(ORB)
            .padding(EdgeInsets::all(6.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.muted)
                    .border_radius(BorderRadius::circular(ORB / 2.0)),
            )
            .child(orb);
        let call = self.call.get();
        let name = Text::new(self.name.clone()).style(Theme::title(theme.foreground));
        let words = Column::new([
            Widget::from(name),
            status(call, &self.about, self.error.as_deref(), theme),
        ])
        .main_axis_size(MainAxisSize::Min)
        .spacing(6.0);
        let ends = call == Call::Connected;
        let label = if ends { "End call" } else { "Start call" };
        let tell = self.on_action.clone();
        let button = Button::icon(label, move |color| phone(20.0, color, ends))
            .variant(if ends {
                ButtonVariant::Secondary
            } else {
                ButtonVariant::Primary
            })
            .enabled(call != Call::Connecting)
            .on_press(move || {
                tell(if ends {
                    BarAction::End
                } else {
                    BarAction::Start
                });
            });
        let all = Column::new([Widget::from(orb), words.into(), button.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(24.0);
        Container::new()
            .padding(EdgeInsets::all(32.0))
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

impl From<VoiceCall> for Widget {
    fn from(value: VoiceCall) -> Self {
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
