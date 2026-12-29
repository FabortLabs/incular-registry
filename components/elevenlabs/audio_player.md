# Audio player

Plays recordings: a list to pick from, and a bar for the one that plays.

```sh
cargo incular add elevenlabs/audio_player
```

- Works with incular 0.1.6
- Also adds: button, elevenlabs/scrub_bar, icon, letters, popover, pressable, roving, roving_group, theme

## Usage

```rust
use crate::ui::{
    elevenlabs::audio_player::{AudioPlayer, Playback, Track},
    timer::every,
};
use incular::prelude::*;
use std::time::Duration;

fn example(tracks: &[(&'static str, u64)]) -> Widget {
    let tracks: Vec<_> = tracks
        .iter()
        .map(|(title, seconds)| Track::new(*title, Duration::from_secs(*seconds)))
        .collect();
    Widget::with_mounted_value(Playback::default, move |playback, _| {
        let player = AudioPlayer::new(tracks.clone(), playback.clone());
        let (own, tracks) = (playback.clone(), tracks.clone());
        let tick = Duration::from_millis(250);
        let play = move || {
            if let Some(track) = tracks.get(own.track.get_untracked()) {
                own.advance(tick, track.length);
            }
        };
        let player = every(tick, playback.playing.clone(), play, player);
        SizedBox::new().width(440.0).child(player).into()
    })
}

pub fn preview() -> Widget {
    example(&[
        ("Morning on the harbor", 184),
        ("Paper lanterns", 211),
        ("Slow train north", 156),
        ("The last warm evening", 242),
    ])
}
```

## Examples

### One track

```rust
use crate::ui::{
    elevenlabs::audio_player::{AudioPlayer, Playback, Track},
    timer::every,
};
use incular::prelude::*;
use std::time::Duration;

fn example(tracks: &[(&'static str, u64)]) -> Widget {
    let tracks: Vec<_> = tracks
        .iter()
        .map(|(title, seconds)| Track::new(*title, Duration::from_secs(*seconds)))
        .collect();
    Widget::with_mounted_value(Playback::default, move |playback, _| {
        let player = AudioPlayer::new(tracks.clone(), playback.clone());
        let (own, tracks) = (playback.clone(), tracks.clone());
        let tick = Duration::from_millis(250);
        let play = move || {
            if let Some(track) = tracks.get(own.track.get_untracked()) {
                own.advance(tick, track.length);
            }
        };
        let player = every(tick, playback.playing.clone(), play, player);
        SizedBox::new().width(440.0).child(player).into()
    })
}

pub fn one() -> Widget {
    example(&[("Voice message from Maya", 47)])
}
```

## ui/elevenlabs/audio_player.rs

```rust
//! Plays recordings: a list to pick from, and a bar for the one that plays.

use super::{
    super::{
        button::{Button, ButtonVariant},
        icon::{Glyph, icon},
        letters::position,
        popover::Popover,
        pressable::Pressable,
        roving::Direction,
        roving_group::{Choice, RovingGroup},
        theme::Theme,
    },
    scrub_bar::ScrubBar,
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{rc::Rc, time::Duration};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Track {
    pub title: String,
    pub length: Duration,
}

impl Track {
    #[must_use]
    pub fn new(title: impl Into<String>, length: Duration) -> Self {
        Self {
            title: title.into(),
            length,
        }
    }
}

/// What plays. Clones share it.
///
/// Your app plays the sound: move `position` with it, and do as `playing`,
/// `track` and `speed` say.
#[derive(Clone)]
pub struct Playback {
    pub track: Signal<usize>,
    pub playing: Signal<bool>,
    /// In seconds.
    pub position: Signal<f64>,
    /// 1 is as it was recorded.
    pub speed: Signal<f64>,
}

impl Default for Playback {
    fn default() -> Self {
        Self {
            track: Signal::new(0),
            playing: Signal::new(false),
            position: Signal::new(0.0),
            speed: Signal::new(1.0),
        }
    }
}

impl Playback {
    /// Plays a track from its start, or holds or goes on with it if it is the
    /// current one.
    pub fn toggle(&self, track: usize) {
        if self.track.get_untracked() == track {
            self.playing.set(!self.playing.get_untracked());
        } else {
            self.track.set(track);
            self.position.set(0.0);
            self.playing.set(true);
        }
    }

    /// Moves on by `time` as heard, and stops at the end of `length`.
    pub fn advance(&self, time: Duration, length: Duration) {
        let speed = self.speed.get_untracked();
        let next = time
            .as_secs_f64()
            .mul_add(speed, self.position.get_untracked());
        if next < length.as_secs_f64() {
            self.position.set(next);
        } else {
            self.playing.set(false);
            self.position.set(0.0);
        }
    }
}

/// The bar, under the list if there are several tracks.
#[derive(Clone)]
pub struct AudioPlayer {
    tracks: Rc<[Track]>,
    playback: Playback,
}

const SPEEDS: [f64; 6] = [0.5, 0.75, 1.0, 1.25, 1.5, 2.0];

impl AudioPlayer {
    #[must_use]
    pub fn new(tracks: impl IntoIterator<Item = Track>, playback: Playback) -> Self {
        Self {
            tracks: tracks.into_iter().collect(),
            playback,
        }
    }

    fn row(&self, index: usize, track: &Track) -> Widget {
        let current = self.playback.track.get() == index;
        let playing = current && self.playback.playing.get();
        let title = track.title.clone();
        let playback = self.playback.clone();
        let row = Pressable::new(title.clone(), move |theme, state| {
            let fill = if current {
                theme.secondary
            } else if state.hovered {
                theme.muted
            } else {
                Color::TRANSPARENT
            };
            let mark = if playing {
                icon(Glyph::Pause, 14.0, theme.foreground)
            } else if current || state.hovered || state.focus_visible {
                icon(Glyph::Play, 14.0, theme.foreground)
            } else {
                let number = (position(index) + 1.0).to_string();
                let number = Text::new(number)
                    .style(Theme::small(theme.muted_foreground))
                    .max_lines(Some(1));
                Center::new(number).into()
            };
            let mark = SizedBox::new().width(20.0).height(20.0).child(mark);
            let title = Text::new(title.clone())
                .style(Theme::text(theme.foreground))
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis);
            let row = Row::new([Widget::from(mark), Expanded::new(title).into()]).spacing(10.0);
            let row = Container::new()
                .height(38.0)
                .padding(EdgeInsets::symmetric(10.0, 0.0))
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(row);
            ExcludeSemantics::new(row).into()
        })
        .semantics(move |semantics| {
            semantics
                .selected(current)
                .value(if playing { "Playing" } else { "" })
        })
        .on_press(move || playback.toggle(index));
        Semantics::new(row).container(true).into()
    }

    /// The button that picks how fast it goes.
    fn speed(&self) -> Popover {
        let speed = self.playback.speed.clone();
        let label = format!("Speed: {}×", speed.get());
        let shown = format!("{}×", speed.get());
        let trigger = Button::icon(label, move |color| {
            Text::new(shown.clone()).style(Theme::label(color)).into()
        })
        .variant(ButtonVariant::Ghost);
        Popover::new(trigger, move |_, _| {
            let now = speed.get();
            let choices = SPEEDS.map(|value| {
                let own = speed.clone();
                let name = if (value - 1.0).abs() < f64::EPSILON {
                    "Normal".to_owned()
                } else {
                    format!("{value}×")
                };
                Choice {
                    enabled: true,
                    control: Rc::new(move |picked| choice(name.clone(), picked)),
                    on_select: Rc::new(move || {
                        own.set(value);
                    }),
                }
            });
            let picked = SPEEDS
                .iter()
                .position(|value| (value - now).abs() < f64::EPSILON);
            let choices = RovingGroup::new(Direction::Vertical, choices, picked, |choices| {
                let choices = Column::new(choices)
                    .main_axis_size(MainAxisSize::Min)
                    .cross_axis_alignment(CrossAxisAlignment::Stretch);
                SizedBox::new().width(120.0).child(choices).into()
            });
            choices.into()
        })
    }

    fn bar(&self, theme: &Theme) -> Widget {
        let track = self.playback.track.get();
        let current = self.tracks.get(track);
        let playing = self.playback.playing.get();
        let (label, glyph) = if playing {
            ("Pause", Glyph::Pause)
        } else {
            ("Play", Glyph::Play)
        };
        let playback = self.playback.clone();
        let play = Button::icon(label, move |color| icon(glyph, 18.0, color))
            .variant(ButtonVariant::Outline)
            .enabled(current.is_some())
            .on_press(move || playback.toggle(track));
        let title = current.map_or("Nothing to play", |track| &track.title);
        let title = Text::new(title)
            .style(Theme::label(theme.foreground))
            .max_lines(Some(1))
            .overflow(TextOverflow::Ellipsis);
        let length = current.map_or(Duration::ZERO, |track| track.length);
        let scrub = ScrubBar::new("Position", self.playback.position.clone(), length);
        let middle = Column::new([Widget::from(title), scrub.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(2.0);
        Row::new([
            Widget::from(play),
            Expanded::new(middle).into(),
            self.speed().into(),
        ])
        .spacing(14.0)
        .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let bar = Padding::new(EdgeInsets::all(14.0), self.bar(theme));
        let mut parts = vec![Widget::from(bar)];
        if self.tracks.len() > 1 {
            let rows = self.tracks.iter().enumerate();
            let rows = Column::new(rows.map(|(index, track)| self.row(index, track)))
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .spacing(2.0);
            let line = Container::new().height(1.0).color(theme.border);
            parts.insert(0, line.into());
            parts.insert(0, Padding::new(EdgeInsets::all(8.0), rows).into());
        }
        let all = Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        Container::new()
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

fn choice(name: String, picked: bool) -> Pressable {
    Pressable::new(name.clone(), move |theme, state| {
        let fill = if state.hovered {
            theme.accent
        } else {
            Color::TRANSPARENT
        };
        let text = Text::new(name.clone()).style(Theme::text(theme.popover_foreground));
        let mut row = vec![Widget::from(Expanded::new(text))];
        if picked {
            row.push(icon(Glyph::Check, 16.0, theme.popover_foreground));
        }
        let row = Container::new()
            .height(32.0)
            .padding(EdgeInsets::symmetric(8.0, 0.0))
            .decoration(
                BoxDecoration::new()
                    .color(fill)
                    .border_radius(BorderRadius::circular(6.0)),
            )
            .child(Row::new(row));
        ExcludeSemantics::new(row).into()
    })
    .semantics(move |semantics| semantics.role(SemanticRole::Radio).checked(picked))
}

impl From<AudioPlayer> for Widget {
    fn from(value: AudioPlayer) -> Self {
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
