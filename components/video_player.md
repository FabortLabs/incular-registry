# Video player

The controls of a video, over a picture that your app draws.

```sh
cargo incular add video_player
```

- Works with incular 0.1.6
- Also adds: elapsed, icon, pressable, slider, theme

## Usage

```rust
use crate::ui::{timer::every, video_player::{Playback, VideoPlayer}};
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    // Your decoder draws this, for example into an external texture.
    let picture = Container::new().color(Color::rgba(38, 70, 83, 255));
    let length = 596.0;
    let playback = Playback {
        playing: Signal::new(false),
        position: Signal::new(75.0),
        duration: length,
        volume: Signal::new(0.8),
    };
    let (playing, position) = (playback.playing.clone(), playback.position.clone());
    let player = VideoPlayer::new("Trailer", picture, playback);
    // It says where it is, too; here, a timer stands in for it.
    let step = Duration::from_millis(250);
    let tick =
        move || position.update(|position| *position = length.min(*position + step.as_secs_f64()));
    every(step, playing, tick, player)
}
```

## ui/video_player.rs

```rust
//! The controls of a video, over a picture that your app draws.

use super::{
    elapsed::elapsed,
    icon::{Glyph, icon},
    pressable::Pressable,
    slider::Slider,
    theme::Theme,
};
use incular::{config::StackFit, gestures::KeyEventResult, prelude::*, widgets::HitTestBehavior};
use std::{rc::Rc, time::Duration};

/// What the controls show and change. You own the signals: keep `position`
/// up to date while the video plays, and seek when the user moves it.
#[derive(Clone)]
pub struct Playback {
    pub playing: Signal<bool>,
    /// In seconds.
    pub position: Signal<f64>,
    /// In seconds.
    pub duration: f64,
    /// From 0 to 1.
    pub volume: Signal<f64>,
}

/// A picture with controls. It does not decode video: give it the widget
/// that does, such as an external texture. Its parent must bound it.
#[derive(Clone)]
pub struct VideoPlayer {
    label: String,
    picture: Widget,
    playback: Playback,
    on_seek: Option<Rc<dyn Fn(f64)>>,
}

impl VideoPlayer {
    /// `label` is the accessible name.
    #[must_use]
    pub fn new(label: impl Into<String>, picture: impl Into<Widget>, playback: Playback) -> Self {
        Self {
            label: label.into(),
            picture: picture.into(),
            playback,
            on_seek: None,
        }
    }

    /// Called with the time, in seconds, that the user moves to.
    #[must_use]
    pub fn on_seek(mut self, callback: impl Fn(f64) + 'static) -> Self {
        self.on_seek = Some(Rc::new(callback));
        self
    }

    fn toggle(&self) {
        let playing = &self.playback.playing;
        playing.set(!playing.get_untracked());
    }

    fn skip(&self, seconds: f64) {
        let position = &self.playback.position;
        let to = (position.get_untracked() + seconds).clamp(0.0, self.playback.duration.max(0.0));
        position.set(to);
        if let Some(on_seek) = &self.on_seek {
            on_seek(to);
        }
    }

    /// Mutes, or goes back to the volume before.
    fn mute(&self, before: &Signal<f64>) {
        let volume = &self.playback.volume;
        let now = volume.get_untracked();
        if now > 0.0 {
            before.set(now);
            volume.set(0.0);
        } else {
            volume.set(before.get_untracked());
        }
    }

    fn controls(&self, before: &Signal<f64>) -> Widget {
        let Playback {
            playing,
            position,
            duration,
            volume,
        } = &self.playback;
        let duration = duration.max(0.0);
        let play = self.clone();
        let (glyph, name) = if playing.get() {
            (Glyph::Pause, "Pause")
        } else {
            (Glyph::Play, "Play")
        };
        let mut timeline = Slider::new("Position", position.clone())
            .scale(0.0, duration.max(1.0), 5.0)
            .say(move |seconds| format!("{} of {}", clock(seconds), clock(duration)));
        if let Some(on_seek) = self.on_seek.clone() {
            timeline = timeline.on_change(move |seconds| on_seek(seconds));
        }
        let time = format!("{} / {}", clock(position.get()), clock(duration));
        let (mute, before) = (self.clone(), before.clone());
        let (speaker, spoken) = if volume.get() > 0.0 {
            (Glyph::Volume, "Mute")
        } else {
            (Glyph::VolumeOff, "Unmute")
        };
        let loudness = Slider::new("Volume", volume.clone())
            .scale(0.0, 1.0, 0.05)
            .say(|volume| format!("{:.0}%", volume * 100.0));
        Row::new([
            button(name, glyph).on_press(move || play.toggle()).into(),
            Widget::from(Expanded::new(timeline)),
            Text::new(time)
                .style(Theme::small(Color::WHITE))
                .max_lines(Some(1))
                .into(),
            button(spoken, speaker)
                .on_press(move || mute.mute(&before))
                .into(),
            SizedBox::new().width(72.0).child(loudness).into(),
        ])
        .spacing(8.0)
        .into()
    }

    fn build(&self, before: &Signal<f64>) -> Widget {
        // Dark in both themes, because a picture is behind them.
        let bar = Container::new()
            .padding(EdgeInsets::symmetric(12.0, 8.0))
            .color(Color::rgba(9, 9, 11, 200))
            .child(Theme::dark().scope(self.controls(before)));
        let picture = self.clone();
        let layers = Stack::new([
            Widget::from(
                GestureDetector::new(self.picture.clone())
                    .behavior(HitTestBehavior::Opaque)
                    .exclude_from_semantics(true)
                    .on_tap(move || picture.toggle()),
            ),
            Positioned::new(bar).left(0.0).right(0.0).bottom(0.0).into(),
        ])
        .fit(StackFit::Expand);
        let (keys, before) = (self.clone(), before.clone());
        let player = Focus::new(layers)
            .can_request_focus(false)
            .skip_traversal(true)
            .include_semantics(false)
            .on_key_event(move |_, event| {
                if !event.state.is_down() || !event.modifiers.is_empty() {
                    return KeyEventResult::Ignored;
                }
                match event.code {
                    Code::KeyK => keys.toggle(),
                    Code::KeyJ => keys.skip(-10.0),
                    Code::KeyL => keys.skip(10.0),
                    Code::KeyM => keys.mute(&before),
                    _ => return KeyEventResult::Ignored,
                }
                KeyEventResult::Handled
            });
        Semantics::new(player)
            .role(SemanticRole::Group)
            .label(self.label.clone())
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }
}

fn button(label: &str, glyph: Glyph) -> Pressable {
    Pressable::new(label, move |theme, state| {
        let fill = if state.hovered {
            theme.accent
        } else {
            Color::TRANSPARENT
        };
        Container::new()
            .width(32.0)
            .height(32.0)
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(fill)
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(icon(glyph, 18.0, theme.foreground))
            .into()
    })
}

/// `seconds` as `m:ss`, or `h:mm:ss` from an hour up.
#[must_use]
pub fn clock(seconds: f64) -> String {
    elapsed(Duration::try_from_secs_f64(seconds).unwrap_or_default())
}

impl From<VideoPlayer> for Widget {
    fn from(value: VideoPlayer) -> Self {
        Self::with_mounted_value(|| Signal::new(1.0), move |before, _| value.build(before))
    }
}
```
