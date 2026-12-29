# Pocket player

A small music player with a wheel to turn.

```sh
cargo incular add ncdai/pocket_player
```

- Works with incular 0.1.6
- Also adds: elapsed, icon, pressable, theme

## Usage

```rust
use crate::ui::{
    ncdai::pocket_player::{PocketPlayer, PocketState, Track},
    timer,
};
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    Widget::with_mounted_value(PocketState::default, |state, _| {
        let song = |title: &str, artist: &str, seconds: u64| {
            Track::new(title, artist, Duration::from_secs(seconds))
        };
        let player = PocketPlayer::new(
            [
                song("Slow Ferry", "The Lanterns", 214),
                song("Paper Moon Motel", "Ada Quill", 187),
                song("Low Tide", "Ivo & Marsh", 243),
                song("Second Kettle", "The Lanterns", 158),
                song("Northern Line", "Ruth Oduya", 276),
                song("Moss", "Ivo & Marsh", 199),
                song("Goodnight, Harbour", "Ada Quill", 231),
            ],
            state.clone(),
        );
        // Your app plays the sound, and says how far it is.
        let position = state.position.clone();
        let tick = move || {
            position.update(|position| *position += Duration::from_secs(1));
        };
        timer::every(Duration::from_secs(1), state.playing.clone(), tick, player)
    })
}
```

## ui/ncdai/pocket_player.rs

```rust
//! A small music player with a wheel to turn.

use super::super::{
    elapsed::elapsed,
    icon::{Glyph, icon},
    pressable::Pressable,
    theme::{Theme, mix},
};
use incular::{
    prelude::*,
    widgets::{ExcludeSemantics, HitTestBehavior},
};
use std::{f32::consts::PI, rc::Rc, time::Duration};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Track {
    pub title: String,
    pub artist: String,
    pub length: Duration,
}

impl Track {
    #[must_use]
    pub fn new(title: impl Into<String>, artist: impl Into<String>, length: Duration) -> Self {
        Self {
            title: title.into(),
            artist: artist.into(),
            length,
        }
    }
}

/// What the player shows and does. Your app plays the sound.
#[derive(Clone)]
pub struct PocketState {
    /// The track that plays, or none while the list is all there is.
    pub track: Signal<Option<usize>>,
    pub playing: Signal<bool>,
    pub position: Signal<Duration>,
}

impl Default for PocketState {
    fn default() -> Self {
        Self {
            track: Signal::new(None),
            playing: Signal::new(false),
            position: Signal::new(Duration::ZERO),
        }
    }
}

impl PocketState {
    fn start(&self, track: usize) {
        self.track.set(Some(track));
        self.position.set(Duration::ZERO);
        self.playing.set(true);
    }
}

/// Turn the wheel, or press the arrow keys, to go through the list. Its
/// middle plays the marked one, and `Menu` goes back to the list.
#[derive(Clone)]
pub struct PocketPlayer {
    tracks: Rc<[Track]>,
    state: PocketState,
}

/// What only the player itself needs to know.
#[derive(Clone)]
struct Inside {
    marked: Signal<usize>,
    list: Signal<bool>,
    /// Where the finger is on the wheel, and how far it went since the last
    /// step, in radians.
    turned: Signal<(f32, f32)>,
    focus: FocusNode,
}

const WHEEL: f32 = 148.0;
const MIDDLE: f32 = 52.0;
const SHOWN: usize = 5;

impl PocketPlayer {
    #[must_use]
    pub fn new(tracks: impl IntoIterator<Item = Track>, state: PocketState) -> Self {
        Self {
            tracks: tracks.into_iter().collect(),
            state,
        }
    }

    fn list(&self, inside: &Inside, theme: &Theme) -> Widget {
        let marked = inside.marked.get();
        // The marked one stays in sight.
        let first = marked.saturating_sub(SHOWN - 1);
        let rows = self.tracks.iter().enumerate().skip(first).take(SHOWN);
        let rows = rows.map(|(index, track)| {
            let on = index == marked;
            let (fill, ink) = if on {
                (theme.primary, theme.primary_foreground)
            } else {
                (Color::TRANSPARENT, theme.card_foreground)
            };
            let title = Text::new(track.title.clone())
                .style(Theme::small(ink))
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis);
            let mut row = vec![Widget::from(Expanded::new(title))];
            row.extend(on.then(|| icon(Glyph::ChevronRight, 12.0, ink)));
            Container::new()
                .height(22.0)
                .padding(EdgeInsets::symmetric(8.0, 0.0))
                .color(fill)
                .child(Row::new(row))
                .into()
        });
        let title = Text::new("Songs").style(Theme::label(theme.card_foreground));
        let head = SizedBox::new().height(22.0).child(Center::new(title));
        Column::new(std::iter::once(Widget::from(head)).chain(rows))
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .into()
    }

    fn playing(&self, track: usize, theme: &Theme) -> Widget {
        let Some(song) = self.tracks.get(track) else {
            return SizedBox::shrink().into();
        };
        let at = self.state.position.get().min(song.length);
        let share = if song.length.is_zero() {
            0.0
        } else {
            at.div_duration_f32(song.length)
        };
        let small = |text: String| Text::new(text).style(Theme::small(theme.muted_foreground));
        let one = |text: &String, style: TextStyle| {
            Text::new(text.clone())
                .style(style)
                .align(TextAlign::Center)
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis)
        };
        let fill = FractionallySizedBox::new(Container::new().color(theme.primary))
            .width_factor(share)
            .height_factor(1.0)
            .alignment(Alignment::CENTER_LEFT);
        let bar = Container::new().height(6.0).color(theme.muted).child(fill);
        let times = Row::new([small(elapsed(at)), small(elapsed(song.length))])
            .main_axis_alignment(MainAxisAlignment::SpaceBetween);
        let number = small(format!("{} of {}", track + 1, self.tracks.len()));
        let glyph = if self.state.playing.get() {
            Glyph::Play
        } else {
            Glyph::Pause
        };
        let head = Row::new([number.into(), icon(glyph, 12.0, theme.muted_foreground)])
            .main_axis_alignment(MainAxisAlignment::SpaceBetween);
        let parts = Column::new([
            Widget::from(head),
            Spacer::new().into(),
            one(&song.title, Theme::label(theme.card_foreground)).into(),
            one(&song.artist, Theme::small(theme.muted_foreground)).into(),
            Spacer::new().into(),
            bar.into(),
            times.into(),
        ])
        .cross_axis_alignment(CrossAxisAlignment::Stretch);
        Padding::new(EdgeInsets::symmetric(10.0, 6.0), parts).into()
    }

    fn screen(&self, inside: &Inside, theme: &Theme) -> Widget {
        let track = self.state.track.get().filter(|_| !inside.list.get());
        let (content, said) = track.map_or_else(
            || {
                let marked = self.tracks.get(inside.marked.get());
                let said = marked.map_or_else(String::new, |track| track.title.clone());
                (self.list(inside, theme), format!("Songs, {said}"))
            },
            |track| {
                let song = self.tracks.get(track);
                let said = song.map_or_else(String::new, |song| {
                    format!("{} by {}", song.title, song.artist)
                });
                (self.playing(track, theme), said)
            },
        );
        let screen = Container::new()
            .height(136.0)
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(6.0)),
            )
            .child(content);
        Semantics::new(ExcludeSemantics::new(screen))
            .role(SemanticRole::Status)
            .label(said)
            .live_region(true)
            .into()
    }

    /// Moves the mark by a step of the wheel.
    fn step(&self, inside: &Inside, down: bool) {
        let last = self.tracks.len().saturating_sub(1);
        if self.state.track.get_untracked().is_none() || inside.list.get_untracked() {
            inside.marked.update(|marked| {
                *marked = if down {
                    (*marked + 1).min(last)
                } else {
                    marked.saturating_sub(1)
                };
            });
        }
    }

    fn skip(&self, next: bool) {
        let (track, count) = (self.state.track.get_untracked(), self.tracks.len());
        if let Some(track) = track.filter(|_| count > 0) {
            let step = if next { 1 } else { count - 1 };
            self.state.start((track + step) % count);
        }
    }

    fn button(
        label: &str,
        face: impl Fn(Color) -> Widget + 'static,
        on_press: impl Fn() + 'static,
    ) -> Widget {
        Pressable::new(label, move |theme, state| {
            let ink = if state.hovered {
                theme.foreground
            } else {
                theme.muted_foreground
            };
            SizedBox::new()
                .width(44.0)
                .height(28.0)
                .child(Center::new(face(ink)))
                .into()
        })
        .on_press(on_press)
        .into()
    }

    fn buttons(&self, inside: &Inside) -> Vec<Widget> {
        let glyph = |glyph: Glyph| move |ink: Color| icon(glyph, 14.0, ink);
        let (list, playing) = (inside.list.clone(), self.state.playing.clone());
        let (back, on) = (self.clone(), self.clone());
        let has = self.state.track.clone();
        let word = |ink: Color| {
            let word = Text::new("MENU").style(Theme::small(ink).font_weight(FontWeight::BOLD));
            word.into()
        };
        let place = |button: Widget, x: f32, y: f32| {
            let button = Padding::new(EdgeInsets::all(4.0), button);
            Positioned::fill(Align::new(Alignment::new(x, y), button)).into()
        };
        vec![
            place(
                Self::button("Menu", word, move || {
                    list.set(true);
                }),
                0.0,
                -1.0,
            ),
            place(
                Self::button("Previous", glyph(Glyph::Previous), move || back.skip(false)),
                -1.0,
                0.0,
            ),
            place(
                Self::button("Next", glyph(Glyph::Next), move || on.skip(true)),
                1.0,
                0.0,
            ),
            place(
                Self::button("Play or pause", glyph(Glyph::Play), move || {
                    if has.get_untracked().is_some() {
                        playing.update(|playing| *playing = !*playing);
                    }
                }),
                0.0,
                1.0,
            ),
        ]
    }

    fn middle(&self, inside: &Inside) -> Widget {
        let (choose, up, down) = (self.clone(), self.clone(), self.clone());
        let (own, first, second) = (inside.clone(), inside.clone(), inside.clone());
        let keys = (self.clone(), inside.clone());
        Pressable::new("Play the marked song", |theme, state| {
            let fill = if state.pressed {
                theme.accent
            } else {
                theme.background
            };
            Container::new()
                .width(MIDDLE)
                .height(MIDDLE)
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border(Border::new(1.0, theme.border))
                        .border_radius(BorderRadius::circular(MIDDLE / 2.0)),
                )
                .into()
        })
        .radius(MIDDLE / 2.0)
        .focus_node(inside.focus.clone())
        .on_key(move |event| {
            let down = match event.code {
                Code::ArrowDown => true,
                Code::ArrowUp => false,
                _ => return false,
            };
            keys.0.step(&keys.1, down);
            true
        })
        .semantics(move |semantics| {
            let (up, down) = (up.clone(), down.clone());
            let (first, second) = (first.clone(), second.clone());
            semantics
                .on_increase(move || up.step(&first, true))
                .on_decrease(move || down.step(&second, false))
        })
        .on_press(move || {
            if choose.state.track.get_untracked().is_none() || own.list.get_untracked() {
                choose.state.start(own.marked.get_untracked());
                own.list.set(false);
            }
        })
        .into()
    }

    fn wheel(&self, inside: &Inside, theme: &Theme) -> Widget {
        /// How far the wheel turns for one step.
        const STEP: f32 = PI / 8.0;
        let ring = Container::new().width(WHEEL).height(WHEEL).decoration(
            BoxDecoration::new()
                .color(mix(theme.muted, theme.foreground, 4))
                .border_radius(BorderRadius::circular(WHEEL / 2.0)),
        );
        let mut layers = vec![Widget::from(ring)];
        layers.extend(self.buttons(inside));
        layers.push(self.middle(inside));
        let layers = Stack::new(layers).alignment(Alignment::CENTER);
        let angle = |at: Offset| (at.y - WHEEL / 2.0).atan2(at.x - WHEEL / 2.0);
        let (from, moved) = (inside.clone(), inside.clone());
        let own = self.clone();
        let wheel = GestureDetector::new(layers)
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true)
            .on_pan_start(move |event| {
                from.focus.request_focus();
                from.turned.set((angle(event.local_position), 0.0));
            })
            .on_pan_update(move |event| {
                let (before, rest) = moved.turned.get_untracked();
                let now = angle(event.local_position);
                // The short way round.
                let turn = 3.0_f32.mul_add(PI, now - before).rem_euclid(2.0 * PI) - PI;
                let mut rest = rest + turn;
                if rest.abs() >= STEP {
                    own.step(&moved, rest > 0.0);
                    rest -= STEP.copysign(rest);
                }
                moved.turned.set((now, rest));
            });
        SizedBox::new()
            .width(WHEEL)
            .height(WHEEL)
            .child(wheel)
            .into()
    }

    fn build(&self, inside: &Inside, theme: &Theme) -> Widget {
        let parts = Column::new([self.screen(inside, theme), self.wheel(inside, theme)])
            .main_axis_size(MainAxisSize::Min)
            .spacing(20.0);
        let case = Container::new()
            .width(212.0)
            .padding(EdgeInsets::only(16.0, 16.0, 16.0, 24.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.secondary)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(20.0))
                    .box_shadow(Theme::elevation()),
            )
            .child(parts);
        Semantics::new(case)
            .role(SemanticRole::Group)
            .label("Music player")
            .explicit_child_nodes(true)
            .into()
    }
}

impl From<PocketPlayer> for Widget {
    fn from(value: PocketPlayer) -> Self {
        Self::with_mounted_value(
            || Inside {
                marked: Signal::new(0),
                list: Signal::new(true),
                turned: Signal::new((0.0, 0.0)),
                focus: FocusNode::new(),
            },
            move |inside, context| value.build(inside, &Theme::of(context)),
        )
    }
}

// Adapted from Chanhdai, <https://github.com/ncdai/chanhdai.com>, under the MIT License:
//
// Copyright (c) 2026 Chánh Đại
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
