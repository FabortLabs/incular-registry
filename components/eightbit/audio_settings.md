# Audio settings

How loud a game is, sound by sound.

```sh
cargo incular add eightbit/audio_settings
```

- Works with incular 0.1.6
- Also adds: eightbit/pixel, eightbit/slider, eightbit/switch, slider, theme

## Usage

```rust
use crate::ui::eightbit::audio_settings::AudioSettings;
use incular::prelude::*;

pub fn preview() -> Widget {
    AudioSettings::new("Sound", Signal::new(false))
        .volume("Music", Signal::new(60.0))
        .volume("Effects", Signal::new(85.0))
        .volume("Voices", Signal::new(45.0))
        .into()
}
```

## ui/eightbit/audio_settings.rs

```rust
//! How loud a game is, sound by sound.

use super::{
    super::{slider::Scale, theme::Theme},
    pixel::{frame, words},
    slider::Slider,
    switch::Switch,
};
use incular::prelude::*;

/// Each volume goes from 0 to 100, in a signal you own.
#[derive(Clone)]
pub struct AudioSettings {
    title: String,
    volumes: Vec<(String, Signal<f64>)>,
    muted: Signal<bool>,
}

impl AudioSettings {
    #[must_use]
    pub fn new(title: impl Into<String>, muted: Signal<bool>) -> Self {
        Self {
            title: title.into(),
            volumes: Vec::new(),
            muted,
        }
    }

    #[must_use]
    pub fn volume(mut self, name: impl Into<String>, volume: Signal<f64>) -> Self {
        self.volumes.push((name.into(), volume));
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let muted = self.muted.get();
        let title = words(self.title.clone(), theme.card_foreground, 16.0);
        let mut parts = vec![Widget::from(Semantics::new(title).header(true))];
        parts.extend(self.volumes.iter().map(|(name, volume)| {
            let shown = format!("{:.0}", volume.get());
            let label = Row::new([
                Widget::from(Expanded::new(words(
                    name.clone(),
                    theme.card_foreground,
                    13.0,
                ))),
                words(shown, theme.muted_foreground, 13.0).into(),
            ]);
            let slider = Slider::new(name.clone(), volume.clone())
                .scale(Scale::new(0.0, 100.0, 5.0))
                .enabled(!muted);
            Column::new([Widget::from(label), slider.into()])
                .main_axis_size(MainAxisSize::Min)
                .spacing(4.0)
                .into()
        }));
        parts.push(Switch::new("Mute everything", self.muted.clone()).into());
        let all = Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(14.0);
        frame(
            Padding::new(EdgeInsets::all(18.0), all),
            theme.card,
            theme.foreground,
        )
    }
}

impl From<AudioSettings> for Widget {
    fn from(value: AudioSettings) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from 8bitcn, <https://github.com/TheOrcDev/8bitcn-ui>, under the MIT License:
//
// Copyright (c) 2025 8bitcn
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
