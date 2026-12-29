# Now playing

The song that is playing, with buttons to pause and skip.

```sh
cargo incular add wigggle/now_playing
```

- Works with incular 0.1.6
- Also adds: elapsed, icon, pressable, progress, theme, wigggle/tile

## Usage

```rust
use crate::ui::{theme::hex, timer::every, wigggle::now_playing::{NowPlaying, Skip}};
use incular::prelude::*;
use std::time::Duration;

const SECOND: Duration = Duration::from_secs(1);

/// The titles, how long they are, and the colours of their covers.
const SONGS: [(&str, Duration, u32); 3] = [
    ("Harbour lights", Duration::from_secs(212), 0x7c_5c_d6),
    ("Paper boats", Duration::from_secs(187), 0xd6_7c_5c),
    ("Low tide", Duration::from_secs(241), 0x3c_82_9a),
];

pub fn preview() -> Widget {
    let (song, position) = (Signal::new(0_usize), Signal::new(74 * SECOND));
    let playing = Signal::new(true);
    let go = {
        let (song, position) = (song.clone(), position.clone());
        move |songs: usize| {
            song.update(|song| *song = (*song + songs) % SONGS.len());
            position.set(Duration::ZERO);
        }
    };
    let (skip, now, running) = (go.clone(), position.clone(), playing.clone());
    let player = Builder::new(move |_| {
        let (title, length, color) = SONGS[song.get()];
        // The cover of the album goes here.
        let cover = Container::new().color(hex(color));
        let go = skip.clone();
        NowPlaying::new(
            title,
            "The Tidewaters",
            cover,
            playing.clone(),
            move |skip| {
                go(match skip {
                    Skip::Next => 1,
                    Skip::Previous => SONGS.len() - 1,
                });
            },
        )
        .time(now.get(), length)
        .into()
    });
    // Your player says where it is; here, a timer stands in for it.
    let tick = move || {
        position.update(|position| *position += SECOND);
        if position.get_untracked() > SECOND * 180 {
            go(1);
        }
    };
    every(SECOND, running, tick, player)
}
```

## ui/wigggle/now_playing.rs

```rust
//! The song that is playing, with buttons to pause and skip.

use super::{
    super::{
        elapsed::elapsed,
        icon::{Glyph, icon},
        pressable::Pressable,
        progress::Progress,
        theme::Theme,
    },
    tile::{Shape, tile},
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{rc::Rc, time::Duration};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Skip {
    Previous,
    Next,
}

/// Shows and controls what your app plays: this plays nothing itself.
#[derive(Clone)]
pub struct NowPlaying {
    title: String,
    artist: String,
    cover: Widget,
    playing: Signal<bool>,
    position: Duration,
    length: Duration,
    on_skip: Rc<dyn Fn(Skip)>,
}

impl NowPlaying {
    /// `cover` is shown 48 wide and high.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        artist: impl Into<String>,
        cover: impl Into<Widget>,
        playing: Signal<bool>,
        on_skip: impl Fn(Skip) + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            artist: artist.into(),
            cover: cover.into(),
            playing,
            position: Duration::ZERO,
            length: Duration::ZERO,
            on_skip: Rc::new(on_skip),
        }
    }

    /// How far the song is.
    #[must_use]
    pub const fn time(mut self, position: Duration, length: Duration) -> Self {
        self.position = position;
        self.length = length;
        self
    }

    fn song(&self, theme: &Theme) -> Widget {
        const COVER: f32 = 48.0;
        let text = |text: &str, style: TextStyle| {
            Text::new(text)
                .style(style)
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis)
        };
        let names = Column::new([
            text(&self.title, Theme::label(theme.card_foreground)),
            text(&self.artist, Theme::text(theme.muted_foreground)),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start);
        let cover = SizedBox::new()
            .width(COVER)
            .height(COVER)
            .child(ClipRRect::new(theme.radius, self.cover.clone()));
        Row::new([Widget::from(cover), Expanded::new(names).into()])
            .spacing(12.0)
            .into()
    }

    fn times(&self, theme: &Theme) -> Widget {
        let fraction = if self.length.is_zero() {
            0.0
        } else {
            self.position.div_duration_f32(self.length)
        };
        let (position, length) = (elapsed(self.position), elapsed(self.length));
        let small = |text: &str| Text::new(text).style(Theme::small(theme.muted_foreground));
        let ends = Row::new([small(&position), small(&length)])
            .main_axis_alignment(MainAxisAlignment::SpaceBetween);
        Column::new([
            Widget::from(Progress::new(format!("{position} of {length}"), fraction)),
            ExcludeSemantics::new(ends).into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(4.0)
        .into()
    }

    fn buttons(&self) -> Widget {
        let skip = |label: &str, glyph: Glyph, skip: Skip| {
            let on_skip = self.on_skip.clone();
            round(label, glyph).on_press(move || on_skip(skip))
        };
        let (playing, signal) = (self.playing.get(), self.playing.clone());
        let (label, glyph) = if playing {
            ("Pause", Glyph::Pause)
        } else {
            ("Play", Glyph::Play)
        };
        Row::new([
            skip("Previous", Glyph::Previous, Skip::Previous),
            round(label, glyph).on_press(move || {
                signal.set(!playing);
            }),
            skip("Next", Glyph::Next, Skip::Next),
        ])
        .main_axis_alignment(MainAxisAlignment::Center)
        .spacing(20.0)
        .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let content = Column::new([self.song(theme), self.times(theme), self.buttons()])
            .main_axis_alignment(MainAxisAlignment::SpaceBetween)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        tile(theme, Shape::Wide, content)
    }
}

fn round(label: &str, glyph: Glyph) -> Pressable {
    const SIZE: f32 = 32.0;
    Pressable::new(label, move |theme, state| {
        let fill = if state.hovered {
            theme.accent
        } else {
            Color::TRANSPARENT
        };
        Container::new()
            .width(SIZE)
            .height(SIZE)
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(fill)
                    .border_radius(BorderRadius::circular(SIZE / 2.0)),
            )
            .child(icon(glyph, 18.0, theme.card_foreground))
            .into()
    })
    .radius(SIZE / 2.0)
}

impl From<NowPlaying> for Widget {
    fn from(value: NowPlaying) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Wigggle UI, <https://github.com/wigggle-ui/ui>, under the MIT License:
//
// Copyright (c) 2025 wigggle-ui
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
