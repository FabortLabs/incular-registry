# Scrub bar

Where a recording is, to drag to another moment.

```sh
cargo incular add elevenlabs/scrub_bar
```

- Works with incular 0.1.6
- Also adds: bare_slider, elapsed, slider, theme

## Usage

```rust
use crate::ui::elevenlabs::scrub_bar::ScrubBar;
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(72.0),
        |position, _| {
            let bar = ScrubBar::new("Interview", position.clone(), Duration::from_secs(184));
            SizedBox::new().width(380.0).child(bar).into()
        },
    )
}
```

## ui/elevenlabs/scrub_bar.rs

```rust
//! Where a recording is, to drag to another moment.

use super::super::{bare_slider::BareSlider, elapsed::elapsed, slider::Scale, theme::Theme};
use incular::prelude::*;
use std::time::Duration;

const THUMB: f32 = 16.0;
const TRACK: f32 = 8.0;

/// The position, in seconds, is a signal you own. As wide as its parent.
#[derive(Clone)]
pub struct ScrubBar {
    label: String,
    position: Signal<f64>,
    length: Duration,
    times: bool,
}

/// Seconds, as a length of time. What is no such number is none.
#[must_use]
pub fn seconds(seconds: f64) -> Duration {
    Duration::try_from_secs_f64(seconds).unwrap_or_default()
}

impl ScrubBar {
    /// `label` is the accessible name, such as what is playing.
    #[must_use]
    pub fn new(label: impl Into<String>, position: Signal<f64>, length: Duration) -> Self {
        Self {
            label: label.into(),
            position,
            length,
            times: true,
        }
    }

    /// Without the time that is past and the time that is left.
    #[must_use]
    pub const fn bare(mut self) -> Self {
        self.times = false;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let length = self.length;
        let slider = BareSlider::new(
            self.label.clone(),
            self.position.clone(),
            THUMB,
            |theme, share| {
                let theme = *theme;
                LayoutBuilder::new(move |_, room| track(&theme, share, room.max_width())).into()
            },
        )
        .scale(Scale::new(0.0, length.as_secs_f64(), 1.0))
        .enabled(!length.is_zero())
        .say(move |at| format!("{} of {}", elapsed(seconds(at)), elapsed(length)));
        let slider = SizedBox::new().height(24.0).child(slider);
        if !self.times {
            return slider.into();
        }
        let at = seconds(self.position.get());
        let time = |time| {
            let style = Theme::small(theme.muted_foreground);
            Widget::from(Text::new(elapsed(time)).style(style))
        };
        let times = Row::new([time(at), time(length.saturating_sub(at))])
            .main_axis_alignment(MainAxisAlignment::SpaceBetween);
        Column::new([Widget::from(slider), times.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .into()
    }
}

fn track(theme: &Theme, share: f32, width: f32) -> Widget {
    let along = (width - THUMB).max(0.0) * share;
    let line = |width: f32, color| {
        let line = Container::new().width(width).height(TRACK).decoration(
            BoxDecoration::new()
                .color(color)
                .border_radius(BorderRadius::circular(TRACK / 2.0)),
        );
        Positioned::new(line).left(0.0).top((24.0 - TRACK) / 2.0)
    };
    let thumb = Container::new().width(THUMB).height(THUMB).decoration(
        BoxDecoration::new()
            .color(theme.primary)
            .border_radius(BorderRadius::circular(THUMB / 2.0)),
    );
    let thumb = Positioned::new(thumb).left(along).top((24.0 - THUMB) / 2.0);
    Stack::new([
        line(width, theme.secondary),
        line(along + THUMB / 2.0, theme.primary),
        thumb,
    ])
    .into()
}

impl From<ScrubBar> for Widget {
    fn from(value: ScrubBar) -> Self {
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
