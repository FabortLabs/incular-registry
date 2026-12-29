//! What plays now, next to what can be played.

use super::{
    super::{
        icon::{Glyph, icon},
        pressable::Pressable,
        theme::Theme,
    },
    tile::{HEIGHT, Shape, tile},
};
use incular::prelude::*;
use std::rc::Rc;

/// A song of a [`Playlist`].
#[derive(Clone)]
pub struct Song {
    title: String,
    artist: String,
    cover: Widget,
}

impl Song {
    /// `cover` is shown at two sizes, so let it fill what it gets.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        artist: impl Into<String>,
        cover: impl Into<Widget>,
    ) -> Self {
        Self {
            title: title.into(),
            artist: artist.into(),
            cover: cover.into(),
        }
    }

    fn cover(&self, size: f32, theme: &Theme) -> Widget {
        SizedBox::new()
            .width(size)
            .height(size)
            .child(ClipRRect::new(theme.radius * 0.8, self.cover.clone()))
            .into()
    }
}

/// Shows and controls what your app plays: this plays nothing itself.
/// `chosen` counts from 0.
#[derive(Clone)]
pub struct Playlist {
    songs: Rc<[Song]>,
    chosen: Signal<usize>,
    playing: Signal<bool>,
}

impl Playlist {
    #[must_use]
    pub fn new(
        songs: impl IntoIterator<Item = Song>,
        chosen: Signal<usize>,
        playing: Signal<bool>,
    ) -> Self {
        Self {
            songs: songs.into_iter().collect(),
            chosen,
            playing,
        }
    }

    fn now(&self, theme: &Theme) -> Widget {
        let chosen = self.chosen.get();
        let Some(song) = self.songs.get(chosen) else {
            let words = Text::new("Nothing chosen").style(Theme::text(theme.muted_foreground));
            return Center::new(words).into();
        };
        let playing = self.playing.get();
        let (toggle, before, after) = (
            self.playing.clone(),
            self.chosen.clone(),
            self.chosen.clone(),
        );
        let count = self.songs.len();
        let (label, glyph) = if playing {
            ("Pause", Glyph::Pause)
        } else {
            ("Play", Glyph::Play)
        };
        let buttons = Row::new([
            round("Previous", Glyph::Previous).on_press(move || {
                before.set((chosen + count - 1) % count);
            }),
            round(label, glyph).on_press(move || {
                toggle.set(!playing);
            }),
            round("Next", Glyph::Next).on_press(move || {
                after.set((chosen + 1) % count);
            }),
        ])
        .main_axis_alignment(MainAxisAlignment::SpaceBetween);
        let words = [
            (&song.title, Theme::label(theme.card_foreground)),
            (&song.artist, Theme::small(theme.muted_foreground)),
        ];
        let words = words.map(|(text, style)| one_line(text, style));
        let words = Column::new(words)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start);
        Column::new([song.cover(56.0, theme), words.into(), buttons.into()])
            .main_axis_alignment(MainAxisAlignment::SpaceBetween)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .into()
    }

    fn row(&self, index: usize, song: &Song) -> Widget {
        let (chosen, playing) = (self.chosen.clone(), self.playing.clone());
        let here = chosen.get() == index;
        let own = song.clone();
        Pressable::new(
            format!("{} by {}", song.title, song.artist),
            move |theme, state| {
                let words = Column::new([
                    one_line(&own.title, Theme::small(theme.card_foreground)),
                    one_line(&own.artist, Theme::small(theme.muted_foreground)),
                ])
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Start);
                let fill = if here || state.hovered {
                    theme.accent
                } else {
                    Color::TRANSPARENT
                };
                Container::new()
                    .padding(EdgeInsets::all(5.0))
                    .decoration(
                        BoxDecoration::new()
                            .color(fill)
                            .border_radius(BorderRadius::circular(theme.radius)),
                    )
                    .child(
                        Row::new([own.cover(32.0, theme), Expanded::new(words).into()])
                            .spacing(8.0),
                    )
                    .into()
            },
        )
        .semantics(move |semantics| semantics.selected(here))
        .on_press(move || {
            chosen.set(index);
            playing.set(true);
        })
        .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let rows = self.songs.iter().enumerate();
        let rows = rows.map(|(index, song)| self.row(index, song));
        let rows = Column::new(rows)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(2.0);
        let list = SizedBox::new()
            .height(HEIGHT)
            .child(SingleChildScrollView::new(rows));
        let content = Row::new([Expanded::new(self.now(theme)), Expanded::new(list)])
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(16.0);
        tile(theme, Shape::Wide, content)
    }
}

fn one_line(text: &str, style: TextStyle) -> Widget {
    Text::new(text)
        .style(style)
        .max_lines(Some(1))
        .overflow(TextOverflow::Ellipsis)
        .into()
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
            .child(icon(glyph, 14.0, theme.card_foreground))
            .into()
    })
    .radius(SIZE / 2.0)
}

impl From<Playlist> for Widget {
    fn from(value: Playlist) -> Self {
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
