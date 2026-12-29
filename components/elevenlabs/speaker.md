# Speaker

A speaker with its sound on a small screen, and a light at each side.

```sh
cargo incular add elevenlabs/speaker
```

- Works with incular 0.1.6
- Also adds: bare_slider, button, drawing, elapsed, elevenlabs/audio_player, elevenlabs/orb, elevenlabs/scrub_bar, icon, letters, slider, theme

## Usage

```rust
use crate::ui::{
    drawing::scatter,
    elevenlabs::{
        audio_player::{Playback, Track},
        speaker::{Record, Speaker},
    },
    timer::every,
};
use incular::prelude::*;
use std::time::Duration;

const SONGS: [(&str, &str, u64); 3] = [
    ("Morning on the harbor", "Northside Trio", 184),
    ("Paper lanterns", "Ines Okafor", 211),
    ("Slow train north", "The Quiet Hours", 156),
];

/// Made up loudnesses that swell and fade as music does.
fn levels(song: u16) -> impl Iterator<Item = f32> {
    (0_u16..240).map(move |at| {
        let place = f32::from(at) * 0.11;
        let swell = (place + f32::from(song)).sin().mul_add(0.3, 0.6);
        swell * scatter(at.wrapping_add(song * 300)).mul_add(0.6, 0.4)
    })
}

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || {
            let playback = Playback {
                position: Signal::new(38.0),
                ..Playback::default()
            };
            (
                playback,
                Signal::new(0.7),
                Signal::new(0.2_f32),
                Signal::new(0_u16),
            )
        },
        |(playback, volume, level, tick), _| {
            let records = SONGS.iter().zip(0_u16..);
            let records = records.map(|((title, artist, seconds), song)| {
                let track = Track::new(*title, Duration::from_secs(*seconds));
                Record::new(track, *artist, levels(song))
            });
            let speaker = Speaker::new(records, playback.clone(), volume.clone(), level.clone());
            let (own, volume) = (playback.clone(), volume.clone());
            let (level, tick) = (level.clone(), tick.clone());
            let play = move || {
                let now = tick.get_untracked().wrapping_add(1);
                tick.set(now);
                let loud = if volume.get_untracked() > 0.0 {
                    1.0
                } else {
                    0.0
                };
                level.set(scatter(now) * loud);
                if let Some((_, _, seconds)) = SONGS.get(own.track.get_untracked()) {
                    own.advance(Duration::from_millis(100), Duration::from_secs(*seconds));
                }
            };
            let period = Duration::from_millis(100);
            let speaker = every(period, playback.playing.clone(), play, speaker);
            SizedBox::new().width(420.0).child(speaker).into()
        },
    )
}
```

## ui/elevenlabs/speaker.rs

```rust
//! A speaker with its sound on a small screen, and a light at each side.

use super::{
    super::{
        bare_slider::BareSlider,
        button::{Button, ButtonVariant},
        drawing::{fade, filling},
        elapsed::elapsed,
        icon::{Glyph, icon},
        letters::position,
        slider::Scale,
        theme::Theme,
    },
    audio_player::{Playback, Track},
    orb::Orb,
    scrub_bar::seconds,
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::rc::Rc;

/// Something to play, with who it is by and how it looks.
#[derive(Clone, Debug)]
pub struct Record {
    track: Track,
    artist: String,
    /// The loudness of its moments, from 0 to 1.
    levels: Rc<[f32]>,
}

impl Record {
    #[must_use]
    pub fn new(
        track: Track,
        artist: impl Into<String>,
        levels: impl IntoIterator<Item = f32>,
    ) -> Self {
        Self {
            track,
            artist: artist.into(),
            levels: levels.into_iter().collect(),
        }
    }
}

const BAR: f32 = 3.0;
const STEP: f32 = 5.0;

/// The playback, the volume from 0 to 1, and how loud it is right now, which
/// stirs the lights, are signals you own.
#[derive(Clone)]
pub struct Speaker {
    records: Rc<[Record]>,
    playback: Playback,
    volume: Signal<f64>,
    level: Signal<f32>,
}

impl Speaker {
    #[must_use]
    pub fn new(
        records: impl IntoIterator<Item = Record>,
        playback: Playback,
        volume: Signal<f64>,
        level: Signal<f32>,
    ) -> Self {
        Self {
            records: records.into_iter().collect(),
            playback,
            volume,
            level,
        }
    }

    /// Goes to the next record, or the one before.
    fn turn(&self, on: bool) {
        let count = self.records.len();
        let at = self.playback.track.get_untracked();
        let by = if on { 1 } else { count.saturating_sub(1) };
        if let Some(next) = (at + by).checked_rem(count) {
            self.playback.track.set(next);
            self.playback.position.set(0.0);
        }
    }

    fn screen(&self, record: Option<&Record>, theme: &Theme) -> Widget {
        let line = |text: String, style| {
            let text = Text::new(text).style(style).max_lines(Some(1));
            text.overflow(TextOverflow::Ellipsis)
        };
        let title = record.map_or("No record", |record| &record.track.title);
        let artist = record.map_or("", |record| &record.artist);
        let words = Column::new([
            line(title.into(), Theme::label(theme.foreground)),
            line(artist.into(), Theme::small(theme.muted_foreground)),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start);
        let at = elapsed(seconds(self.playback.position.get()));
        let at = line(at, Theme::small(theme.muted_foreground));
        let head = Row::new([Widget::from(Expanded::new(words)), at.into()]).spacing(12.0);
        let mut parts = vec![Widget::from(head)];
        if let Some(record) = record {
            let length = record.track.length;
            let levels = record.levels.clone();
            let whole = position(levels.len()) * STEP;
            let tape = BareSlider::new(
                "Position",
                self.playback.position.clone(),
                0.0,
                move |theme, share| {
                    let tape = Tape {
                        levels: levels.clone(),
                        share,
                        colors: [theme.foreground, theme.primary],
                    };
                    filling(tape, draw)
                },
            )
            .scale(Scale::new(0.0, length.as_secs_f64(), 0.25))
            .pull(whole)
            .say(move |at| format!("{} of {}", elapsed(seconds(at)), elapsed(length)));
            let tape = Container::new()
                .height(56.0)
                .padding(EdgeInsets::symmetric(0.0, 8.0))
                .decoration(
                    BoxDecoration::new()
                        .color(theme.background)
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(tape);
            parts.push(tape.into());
        }
        let screen = Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(12.0);
        Container::new()
            .padding(EdgeInsets::all(14.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.muted)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(screen)
            .into()
    }

    fn buttons(&self) -> Widget {
        let enabled = !self.records.is_empty();
        let playing = self.playback.playing.get();
        let (label, glyph) = if playing {
            ("Pause", Glyph::Pause)
        } else {
            ("Play", Glyph::Play)
        };
        let toggle = self.playback.playing.clone();
        let play = Button::icon(label, move |color| icon(glyph, 18.0, color))
            .variant(ButtonVariant::Primary)
            .enabled(enabled)
            .on_press(move || {
                toggle.set(!playing);
            });
        let skip = |label, glyph, on| {
            let own = self.clone();
            Button::icon(label, move |color| icon(glyph, 16.0, color))
                .variant(ButtonVariant::Ghost)
                .enabled(enabled)
                .on_press(move || own.turn(on))
        };
        Row::new([
            skip("Previous", Glyph::Previous, false),
            play,
            skip("Next", Glyph::Next, true),
        ])
        .main_axis_size(MainAxisSize::Min)
        .spacing(10.0)
        .into()
    }

    fn volume(&self, theme: &Theme) -> Widget {
        let volume = self.volume.get();
        let glyph = if volume > 0.0 {
            Glyph::Volume
        } else {
            Glyph::VolumeOff
        };
        let slider = BareSlider::new("Volume", self.volume.clone(), 0.0, |theme, share| {
            let theme = *theme;
            LayoutBuilder::new(move |_, room| {
                let line = |width: f32, color| {
                    let line = Container::new().width(width).height(6.0);
                    let line = line.decoration(
                        BoxDecoration::new()
                            .color(color)
                            .border_radius(BorderRadius::circular(3.0)),
                    );
                    Positioned::new(line).left(0.0).top(9.0)
                };
                let wide = room.max_width();
                Stack::new([line(wide, theme.input), line(wide * share, theme.primary)]).into()
            })
            .into()
        })
        .scale(Scale::new(0.0, 1.0, 0.05))
        .say(|volume| format!("{:.0}%", volume * 100.0));
        let slider = SizedBox::new().width(140.0).height(24.0).child(slider);
        Row::new([icon(glyph, 16.0, theme.muted_foreground), slider.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(10.0)
            .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        const ORB: f32 = 84.0;
        let orb = || {
            let orb = Orb::new("", self.level.clone());
            let orb = Container::new()
                .width(ORB)
                .height(ORB)
                .padding(EdgeInsets::all(5.0))
                .decoration(
                    BoxDecoration::new()
                        .color(theme.muted)
                        .border(Border::new(1.0, theme.border))
                        .border_radius(BorderRadius::circular(ORB / 2.0)),
                )
                .child(orb);
            Widget::from(ExcludeSemantics::new(orb))
        };
        let record = self.records.get(self.playback.track.get());
        let middle = Column::new([self.buttons(), self.volume(theme)])
            .main_axis_size(MainAxisSize::Min)
            .spacing(14.0);
        let low = Row::new([orb(), Expanded::new(middle).into(), orb()]).spacing(12.0);
        let all = Column::new([self.screen(record, theme), low.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(20.0);
        Container::new()
            .padding(EdgeInsets::all(16.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(18.0))
                    .box_shadow(Theme::elevation()),
            )
            .child(all)
            .into()
    }
}

#[derive(PartialEq)]
struct Tape {
    levels: Rc<[f32]>,
    /// How much of it has passed the mark, from 0 to 1.
    share: f32,
    /// The bars, then the mark.
    colors: [Color; 2],
}

fn draw(tape: &Tape, canvas: &mut Canvas, size: Size) {
    let [bars, mark] = tape.colors;
    let middle = size.width / 2.0;
    let start = (position(tape.levels.len()) * STEP).mul_add(-tape.share, middle);
    canvas.save();
    canvas.clip_rect(
        Rect::from_origin_size(Offset::ZERO, size),
        ClipOp::Intersect,
        true,
    );
    for (index, level) in tape.levels.iter().enumerate() {
        let x = position(index).mul_add(STEP, start);
        if x < -BAR || x > size.width {
            continue;
        }
        let height = (level.clamp(0.0, 1.0) * size.height).max(BAR);
        let light = if x < middle { 0.9 } else { 0.35 };
        let bar = Rect::from_origin_size(
            Offset::new(x, (size.height - height) / 2.0),
            Size::new(BAR, height),
        );
        let paint = Paint::new().color(fade(bars, light));
        canvas.draw_rrect(RRect::uniform(bar, BAR / 2.0), &paint);
    }
    let line = Rect::from_origin_size(Offset::new(middle - 1.0, 0.0), Size::new(2.0, size.height));
    canvas.draw_rect(line, &Paint::new().color(mark));
    canvas.restore();
}

impl From<Speaker> for Widget {
    fn from(value: Speaker) -> Self {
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
