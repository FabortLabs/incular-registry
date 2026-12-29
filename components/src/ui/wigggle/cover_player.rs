//! The cover of the song that is playing, with the buttons on it.

use super::{
    super::{
        drawing::fade,
        icon::{Glyph, icon},
        pressable::Pressable,
        theme::Theme,
    },
    now_playing::Skip,
    tile::HEIGHT,
};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};
use std::rc::Rc;

/// Shows and controls what your app plays: this plays nothing itself.
#[derive(Clone)]
pub struct CoverPlayer {
    title: String,
    artist: String,
    cover: Widget,
    playing: Signal<bool>,
    on_skip: Rc<dyn Fn(Skip)>,
}

impl CoverPlayer {
    /// `cover` fills the tile.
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
            on_skip: Rc::new(on_skip),
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        let text = |text: &str, style: TextStyle| -> Widget {
            Text::new(text)
                .style(style)
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis)
                .into()
        };
        let playing = self.playing.get();
        let signal = self.playing.clone();
        let (label, glyph) = if playing {
            ("Pause", Glyph::Pause)
        } else {
            ("Play", Glyph::Play)
        };
        let play = glass(label, glyph, None).on_press(move || {
            signal.set(!playing);
        });
        let skip = |label: &str, glyph: Glyph, skip: Skip| {
            let on_skip = self.on_skip.clone();
            glass(label, glyph, Some(32.0)).on_press(move || on_skip(skip))
        };
        let buttons = Row::new([
            Widget::from(Expanded::new(play)),
            skip("Previous", Glyph::Previous, Skip::Previous).into(),
            skip("Next", Glyph::Next, Skip::Next).into(),
        ])
        .spacing(8.0);
        let words = Column::new([
            text(&self.title, Theme::label(Color::WHITE)),
            text(&self.artist, Theme::small(fade(Color::WHITE, 0.8))),
            SizedBox::new().height(8.0).into(),
            buttons.into(),
        ])
        .main_axis_alignment(MainAxisAlignment::End)
        .cross_axis_alignment(CrossAxisAlignment::Stretch);
        // The words stay readable on any cover.
        let shade = [0.0, 0.35, 0.85].map(|dark| fade(Color::BLACK, dark));
        let foot = Offset::new(0.0, HEIGHT);
        let shade = LinearGradient::new(Offset::ZERO, foot, GradientStops::even(&shade));
        let shade = Container::new()
            .padding(EdgeInsets::all(14.0))
            .decoration(BoxDecoration::new().gradient(shade))
            .child(words);
        let layers = Stack::new([
            Positioned::fill(self.cover.clone()),
            Positioned::fill(shade),
        ]);
        SizedBox::new()
            .width(HEIGHT)
            .height(HEIGHT)
            .child(ClipRRect::new(theme.radius * 2.5, layers))
            .into()
    }
}

fn glass(label: &str, glyph: Glyph, width: Option<f32>) -> Pressable {
    const HEIGHT: f32 = 32.0;
    Pressable::new(label, move |_, state| {
        let light = if state.hovered { 0.34 } else { 0.2 };
        let face = Container::new()
            .height(HEIGHT)
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(fade(Color::WHITE, light))
                    .border_radius(BorderRadius::circular(HEIGHT / 2.0)),
            )
            .child(icon(glyph, 14.0, Color::WHITE));
        width.map_or_else(
            || face.clone().into(),
            |width| face.clone().width(width).into(),
        )
    })
    .radius(HEIGHT / 2.0)
}

impl From<CoverPlayer> for Widget {
    fn from(value: CoverPlayer) -> Self {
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
