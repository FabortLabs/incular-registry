# Hero video

A picture of a video that opens the video over the page.

```sh
cargo incular add magicui/hero_video
```

- Works with incular 0.1.6
- Also adds: drawing, icon, modal, motion, pressable, theme

## Usage

```rust
use crate::ui::{
    magicui::hero_video::HeroVideo, theme::hex, video_player::{Playback, VideoPlayer},
};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

/// Your picture goes here.
fn poster() -> Widget {
    let sea = LinearGradient::new(
        Offset::ZERO,
        Offset::new(400.0, 260.0),
        GradientStops::even(&[hex(0x0e_74_90), hex(0x67_e8_f9)]),
    );
    Container::new().background(sea).into()
}

pub fn preview() -> Widget {
    let open = Signal::new(false);
    let playback = Playback {
        playing: Signal::new(false),
        position: Signal::new(0.0),
        duration: 95.0,
        volume: Signal::new(0.8),
    };
    let video = move || VideoPlayer::new("The sea", poster(), playback.clone()).into();
    SizedBox::new()
        .width(400.0)
        .child(HeroVideo::new("The sea", poster(), open, video))
        .into()
}
```

## ui/magicui/hero_video.rs

```rust
//! A picture of a video that opens the video over the page.

use super::super::{
    drawing::fade,
    icon::{Glyph, icon},
    modal::Modal,
    motion::glide,
    pressable::Pressable,
    theme::Theme,
};
use incular::prelude::*;
use std::{rc::Rc, time::Duration};

#[derive(Clone)]
pub struct HeroVideo {
    label: String,
    poster: Widget,
    open: Signal<bool>,
    video: Rc<dyn Fn() -> Widget>,
    ratio: f32,
}

impl HeroVideo {
    /// `label` says what the video is. `open` is yours, and so is `video`,
    /// which is built while it is open: a video player, for example.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        poster: impl Into<Widget>,
        open: Signal<bool>,
        video: impl Fn() -> Widget + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            poster: poster.into(),
            open,
            video: Rc::new(video),
            ratio: 16.0 / 9.0,
        }
    }

    /// The width of the picture for each unit of height. The default is 16:9.
    #[must_use]
    pub fn ratio(mut self, ratio: f32) -> Self {
        self.ratio = ratio;
        self
    }

    fn poster(&self) -> Widget {
        let (poster, ratio) = (self.poster.clone(), self.ratio);
        let open = self.open.clone();
        Pressable::new(format!("Play {}", self.label), move |theme, state| {
            let radius = theme.radius + 4.0;
            let poster = AspectRatio::new(ratio, poster.clone());
            let theme = *theme;
            let grown = if state.hovered { 1.12 } else { 1.0 };
            let button = glide(grown, grown, Duration::from_millis(200), move |grown| {
                Transform::scale(grown, button(&theme)).into()
            });
            let layers = Stack::new([
                Widget::from(ClipRRect::new(BorderRadius::circular(radius), poster)),
                Positioned::fill(Center::new(button)).into(),
            ]);
            Container::new()
                .decoration(
                    BoxDecoration::new()
                        .border_radius(BorderRadius::circular(radius))
                        .box_shadow(Theme::elevation()),
                )
                .child(layers)
                .into()
        })
        .radius(12.0)
        .on_press(move || {
            open.set(true);
        })
        .into()
    }
}

fn button(theme: &Theme) -> Widget {
    let circle = |size: f32, color: Color, child: Widget| {
        Container::new()
            .width(size)
            .height(size)
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(color)
                    .border_radius(BorderRadius::circular(size / 2.0)),
            )
            .child(child)
    };
    let play = icon(Glyph::Play, 22.0, theme.primary_foreground);
    let inner = circle(56.0, theme.primary, play);
    circle(80.0, fade(theme.primary, 0.25), inner.into()).into()
}

impl From<HeroVideo> for Widget {
    fn from(value: HeroVideo) -> Self {
        let (video, ratio) = (value.video.clone(), value.ratio);
        let modal = Modal::new(
            value.label.clone(),
            value.open.clone(),
            move |context, window| {
                let theme = Theme::of(context);
                // As large as fits, with some of the page around it.
                let width = (window.width - 48.0)
                    .min((window.height - 96.0) * ratio)
                    .clamp(0.0, 1100.0);
                let radius = BorderRadius::circular(theme.radius + 4.0);
                SizedBox::new()
                    .width(width)
                    .height(width / ratio)
                    .child(ClipRRect::new(radius, video()))
                    .into()
            },
        );
        Stack::new([value.poster(), modal.into()]).into()
    }
}

// Adapted from Magic UI, <https://github.com/magicuidesign/magicui>, under the MIT License:
//
// Copyright (c) Magic UI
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
