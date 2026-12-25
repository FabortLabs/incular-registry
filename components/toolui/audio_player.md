# Audio player

A sound with its picture, which can be played and wound.

```sh
cargo incular add toolui/audio_player
```

- Works with incular 0.1.6
- Also adds: elapsed, icon, pressable, slider, theme, toolui/panel

## Usage

```rust
use crate::ui::{timer, toolui::audio_player::AudioPlayer};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};
use std::time::Duration;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || (Signal::new(42.0), Signal::new(false)),
        |(position, playing), _| {
            let dawn = LinearGradient::new(
                Offset::ZERO,
                Offset::new(56.0, 56.0),
                GradientStops::even(&[
                    Color::rgba(251, 191, 36, 255),
                    Color::rgba(219, 39, 119, 255),
                ]),
            );
            let player = AudioPlayer::new(
                "Why harbours sing",
                "Field notes, episode 12",
                Duration::from_mins(3),
                position.clone(),
                playing.clone(),
            )
            .picture(Container::new().background(dawn));
            // Your app plays the sound, and says how far it is.
            let (at, stop) = (position.clone(), playing.clone());
            let tick = move || {
                let next = (at.get_untracked() + 1.0).min(180.0);
                at.set(next);
                stop.set(next < 180.0);
            };
            timer::every(Duration::from_secs(1), playing.clone(), tick, player)
        },
    )
}
```

## ui/toolui/audio_player.rs

```rust
//! A sound with its picture, which can be played and wound.

use super::{
    super::{
        elapsed::elapsed,
        icon::{Glyph, icon},
        pressable::Pressable,
        slider::Slider,
        theme::Theme,
    },
    panel::{panel, stack},
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::time::Duration;

/// Shows and controls what your app plays: this plays nothing itself.
/// `position` is in seconds.
#[derive(Clone)]
pub struct AudioPlayer {
    title: String,
    about: String,
    picture: Option<Widget>,
    length: Duration,
    position: Signal<f64>,
    playing: Signal<bool>,
}

fn seconds(at: f64) -> String {
    elapsed(Duration::try_from_secs_f64(at).unwrap_or_default())
}

impl AudioPlayer {
    /// `about` is small below the title, such as who speaks.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        about: impl Into<String>,
        length: Duration,
        position: Signal<f64>,
        playing: Signal<bool>,
    ) -> Self {
        Self {
            title: title.into(),
            about: about.into(),
            picture: None,
            length,
            position,
            playing,
        }
    }

    /// Shown 56 wide and high.
    #[must_use]
    pub fn picture(mut self, picture: impl Into<Widget>) -> Self {
        self.picture = Some(picture.into());
        self
    }

    fn button(&self) -> Widget {
        const SIZE: f32 = 40.0;
        let (playing, signal) = (self.playing.get(), self.playing.clone());
        let (position, end) = (self.position.clone(), self.length.as_secs_f64());
        let (label, glyph) = if playing {
            ("Pause", Glyph::Pause)
        } else {
            ("Play", Glyph::Play)
        };
        Pressable::new(label, move |theme, state| {
            let light = if state.hovered { 0.85 } else { 1.0 };
            let round = Container::new()
                .width(SIZE)
                .height(SIZE)
                .alignment(Alignment::CENTER)
                .decoration(
                    BoxDecoration::new()
                        .color(theme.primary)
                        .border_radius(BorderRadius::circular(SIZE / 2.0)),
                )
                .child(icon(glyph, 18.0, theme.primary_foreground));
            Opacity::new(light, round).into()
        })
        .radius(SIZE / 2.0)
        .on_press(move || {
            // From the end, it starts again.
            if !playing && position.get_untracked() >= end {
                position.set(0.0);
            }
            signal.set(!playing);
        })
        .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        const PICTURE: f32 = 56.0;
        let one = |text: &String, style: TextStyle| {
            Text::new(text.clone())
                .style(style)
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis)
        };
        let names = Column::new([
            one(&self.title, Theme::label(theme.card_foreground)),
            one(&self.about, Theme::text(theme.muted_foreground)),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start);
        let picture = self.picture.clone().map(|picture| {
            SizedBox::new()
                .width(PICTURE)
                .height(PICTURE)
                .child(ClipRRect::new(theme.radius, picture))
        });
        let head = picture
            .map(Widget::from)
            .into_iter()
            .chain([Expanded::new(names).into(), self.button()]);
        let end = self.length.as_secs_f64();
        let small = |text: String| Text::new(text).style(Theme::small(theme.muted_foreground));
        let times = Row::new([
            small(seconds(self.position.get())),
            small(elapsed(self.length)),
        ])
        .main_axis_alignment(MainAxisAlignment::SpaceBetween);
        let place = Slider::new("Position", self.position.clone())
            .scale(0.0, end.max(1.0), 1.0)
            .say(seconds);
        let low = stack([place.into(), ExcludeSemantics::new(times).into()], 0.0);
        let parts = stack([Row::new(head).spacing(14.0).into(), low], 12.0);
        panel(theme, &self.title, parts)
    }
}

impl From<AudioPlayer> for Widget {
    fn from(value: AudioPlayer) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Tool UI, <https://github.com/assistant-ui/tool-ui>, under the MIT License:
//
// Copyright (c) 2025 AgentbaseAI Inc.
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
