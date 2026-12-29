//! A picture that becomes a video while the pointer is over it.

use super::super::{
    countdown::pause,
    icon::{Glyph, icon},
    pressable::Pressable,
    theme::Theme,
};
use incular::{
    config::StackFit,
    prelude::*,
    widgets::{AnimatedOpacity, MouseRegion},
};
use std::{rc::Rc, time::Duration};

/// It does not decode video: `video` is the widget that does, such as an
/// external texture, and it plays while `playing` is true. Pressing plays and
/// pauses, for who has no pointer to rest on it.
#[derive(Clone)]
pub struct HoverVideo {
    label: String,
    poster: Widget,
    video: Widget,
    playing: Signal<bool>,
    delay: Duration,
    on_stop: Option<Rc<dyn Fn()>>,
}

struct Local {
    /// The pointer is here, but it does not play yet.
    waiting: Signal<bool>,
}

impl HoverVideo {
    /// `label` is the accessible name. `poster` covers the video until it
    /// plays.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        poster: impl Into<Widget>,
        video: impl Into<Widget>,
        playing: Signal<bool>,
    ) -> Self {
        Self {
            label: label.into(),
            poster: poster.into(),
            video: video.into(),
            playing,
            delay: Duration::from_millis(150),
            on_stop: None,
        }
    }

    /// How long the pointer has to stay before it plays. Defaults to 150
    /// milliseconds.
    #[must_use]
    pub const fn delay(mut self, delay: Duration) -> Self {
        self.delay = delay;
        self
    }

    /// Called when it stops, such as to go back to the start.
    #[must_use]
    pub fn on_stop(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_stop = Some(Rc::new(callback));
        self
    }

    fn play(&self, plays: bool) {
        if self.playing.get_untracked() == plays {
            return;
        }
        self.playing.set(plays);
        if let Some(on_stop) = self.on_stop.as_ref().filter(|_| !plays) {
            on_stop();
        }
    }

    fn build(&self, local: &Local) -> Widget {
        let playing = self.playing.get();
        let (own, toggle) = (self.clone(), self.clone());
        let picture = Pressable::new(self.label.clone(), move |theme, _| {
            own.picture(theme, playing)
        })
        .radius(12.0)
        .semantics(move |semantics| semantics.toggled(playing))
        .on_press(move || toggle.play(!toggle.playing.get_untracked()));
        let (waiting, leaving) = (local.waiting.clone(), local.waiting.clone());
        let (enters, leaves) = (self.clone(), self.clone());
        let watched = MouseRegion::new(picture)
            .on_enter(move |_| {
                waiting.set(!enters.playing.get_untracked());
            })
            .on_exit(move |_| {
                leaving.set(false);
                leaves.play(false);
            });
        let wait = local.waiting.get().then(|| {
            let (own, waiting) = (self.clone(), local.waiting.clone());
            pause(self.delay, SizedBox::shrink(), move || {
                waiting.set(false);
                own.play(true);
            })
        });
        Stack::new(std::iter::once(watched.into()).chain(wait))
            .fit(StackFit::Passthrough)
            .into()
    }

    fn picture(&self, theme: &Theme, playing: bool) -> Widget {
        let sign = Container::new()
            .width(44.0)
            .height(44.0)
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(super::super::drawing::fade(Color::BLACK, 0.55))
                    .border_radius(BorderRadius::circular(22.0)),
            )
            .child(icon(Glyph::Play, 20.0, Color::WHITE));
        let cover = Stack::new([
            Widget::from(Positioned::fill(self.poster.clone())),
            Positioned::fill(Center::new(sign)).into(),
        ]);
        let shown = if playing { 0.0 } else { 1.0 };
        let cover = AnimatedOpacity::new(shown, Duration::from_millis(250), cover);
        let layers = Stack::new([
            Widget::from(Positioned::fill(self.video.clone())),
            Positioned::fill(IgnorePointer::new(cover)).into(),
        ])
        .fit(StackFit::Expand);
        Container::new()
            .color(theme.muted)
            .child(ClipRRect::new(BorderRadius::circular(12.0), layers))
            .into()
    }
}

impl From<HoverVideo> for Widget {
    fn from(value: HoverVideo) -> Self {
        Self::with_mounted_value(
            || Local {
                waiting: Signal::new(false),
            },
            move |local, _| value.build(local),
        )
    }
}

// Adapted from Cult UI, <https://github.com/nolly-studio/cult-ui>, under the MIT License:
//
// Copyright (c) 2023 Jordan-Gilliam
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
