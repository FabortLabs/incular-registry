# Mic selector

Picks the microphone to listen with, and mutes it.

```sh
cargo incular add elevenlabs/mic_selector
```

- Works with incular 0.1.6
- Also adds: button, elevenlabs/microphone, elevenlabs/waveform, field_popover, icon, pressable, separator, theme

## Usage

```rust
use crate::ui::{elevenlabs::mic_selector::MicSelector, timer::every};
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    let levels = Signal::new(vec![0.4; 24]);
    let selector = MicSelector::new(
        ["Desk microphone", "Headset", "Webcam"],
        Signal::new(0),
        Signal::new(false),
        levels.clone(),
    );
    // Your audio code sets the levels; here, waves stand in for a voice.
    let time = Signal::new(0.0_f32);
    let listen = move || {
        time.update(|time| *time += 0.1);
        let time = time.get_untracked();
        let level = |bar: u8| {
            let bar = f32::from(bar);
            let wave = bar.mul_add(0.9, time * 7.0).sin() * bar.mul_add(-0.4, time * 3.0).cos();
            wave.mul_add(0.4, 0.45)
        };
        levels.set((0..24).map(level).collect());
    };
    every(
        Duration::from_millis(100),
        Signal::new(true),
        listen,
        selector,
    )
}
```

## ui/elevenlabs/mic_selector.rs

```rust
//! Picks the microphone to listen with, and mutes it.

use super::{
    super::{
        button::{Button, ButtonVariant},
        field_popover::FieldPopover,
        icon::{Glyph, icon},
        pressable::Pressable,
        separator::Separator,
        theme::Theme,
    },
    microphone::microphone,
    waveform::Waveform,
};
use incular::prelude::*;
use std::rc::Rc;

/// The chosen one, counted from 0, and whether it is muted are signals you
/// own. List the microphones with your audio code.
#[derive(Clone)]
pub struct MicSelector {
    devices: Rc<[String]>,
    chosen: Signal<usize>,
    muted: Signal<bool>,
    levels: Signal<Vec<f32>>,
}

impl MicSelector {
    /// `levels` are the latest loudnesses, from 0 to 1, of the chosen one.
    #[must_use]
    pub fn new(
        devices: impl IntoIterator<Item = impl Into<String>>,
        chosen: Signal<usize>,
        muted: Signal<bool>,
        levels: Signal<Vec<f32>>,
    ) -> Self {
        Self {
            devices: devices.into_iter().map(Into::into).collect(),
            chosen,
            muted,
            levels,
        }
    }

    fn device(&self, index: usize, name: &str) -> Widget {
        let on = index == self.chosen.get();
        let (name, chosen) = (name.to_string(), self.chosen.clone());
        Pressable::new(name.clone(), move |theme, state| {
            let back = if state.hovered {
                theme.accent
            } else {
                Color::TRANSPARENT
            };
            let color = theme.popover_foreground;
            let name = Text::new(name.clone())
                .style(Theme::text(color))
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis);
            let mark = if on {
                icon(Glyph::Check, 16.0, color)
            } else {
                SizedBox::new().width(16.0).into()
            };
            let row = Row::new([Widget::from(Expanded::new(name)), mark]).spacing(8.0);
            Container::new()
                .padding(EdgeInsets::symmetric(8.0, 7.0))
                .decoration(
                    BoxDecoration::new()
                        .color(back)
                        .border_radius(BorderRadius::circular(6.0)),
                )
                .child(row)
                .into()
        })
        .radius(6.0)
        .semantics(move |semantics| semantics.role(SemanticRole::Radio).checked(on))
        .on_press(move || {
            chosen.set(index);
        })
        .into()
    }

    fn panel(&self) -> Widget {
        let own = self.clone();
        Builder::new(move |_| {
            let muted = own.muted.get();
            let devices = own.devices.iter().enumerate();
            let mut parts: Vec<Widget> = devices
                .map(|(index, name)| own.device(index, name))
                .collect();
            parts.push(
                Padding::new(EdgeInsets::symmetric(0.0, 6.0), Separator::horizontal()).into(),
            );
            let word = if muted { "Unmute" } else { "Mute" };
            let signal = own.muted.clone();
            let mute = Button::new(word)
                .variant(ButtonVariant::Ghost)
                .leading(move |color| microphone(16.0, color, muted))
                .on_press(move || {
                    signal.set(!muted);
                });
            let levels = if muted { Vec::new() } else { own.levels.get() };
            let levels = SizedBox::new()
                .width(72.0)
                .height(20.0)
                .child(Waveform::new("What it hears", levels));
            parts.push(Row::new([Widget::from(mute), Spacer::new().into(), levels.into()]).into());
            let parts = Column::new(parts)
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch);
            SizedBox::new().width(240.0).child(parts).into()
        })
        .into()
    }

    fn build(&self) -> Widget {
        let own = self.clone();
        let name = self.devices.get(self.chosen.get()).cloned();
        let name = name.unwrap_or_else(|| "No microphone".into());
        let muted = self.muted.get();
        let sign =
            Builder::new(move |context| microphone(16.0, Theme::of(context).foreground, muted));
        let name = if muted {
            format!("{name} (muted)")
        } else {
            name
        };
        let field = FieldPopover::new("Microphone", Some(name), move |_, _| own.panel())
            .leading(Padding::new(EdgeInsets::only(0.0, 0.0, 8.0, 0.0), sign))
            .padding(4.0);
        SizedBox::new().width(248.0).child(field).into()
    }
}

impl From<MicSelector> for Widget {
    fn from(value: MicSelector) -> Self {
        Builder::new(move |_| value.build()).into()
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
