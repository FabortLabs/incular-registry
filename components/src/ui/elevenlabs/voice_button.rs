//! A button to talk to an app, which shows what became of it.

use super::{
    super::{
        icon::{Glyph, icon},
        motion::Looping,
        pressable::{Interaction, Pressable},
        theme::Theme,
    },
    waveform::Waveform,
};
use incular::prelude::*;
use std::{f32::consts::TAU, rc::Rc, time::Duration};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum VoiceState {
    #[default]
    Idle,
    /// Shows the levels you pass.
    Recording,
    /// Ignores presses until the result is there.
    Processing,
    Success,
    Error,
}

impl VoiceState {
    /// What is added to the accessible name.
    const fn description(self) -> &'static str {
        match self {
            Self::Idle => "",
            Self::Recording => ", recording",
            Self::Processing => ", processing",
            Self::Success => ", done",
            Self::Error => ", failed",
        }
    }
}

#[derive(Clone)]
pub struct VoiceButton {
    label: String,
    state: VoiceState,
    shortcut: Option<String>,
    levels: Rc<[f32]>,
    on_press: Option<Rc<dyn Fn()>>,
}

impl VoiceButton {
    #[must_use]
    pub fn new(label: impl Into<String>, state: VoiceState) -> Self {
        Self {
            label: label.into(),
            state,
            shortcut: None,
            levels: Rc::new([]),
            on_press: None,
        }
    }

    /// A hint at the end, such as `Ctrl+Space`. It does not bind the keys.
    #[must_use]
    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// The latest loudnesses, from 0 to 1, shown while recording.
    #[must_use]
    pub fn levels(mut self, levels: impl IntoIterator<Item = f32>) -> Self {
        self.levels = levels.into_iter().collect();
        self
    }

    #[must_use]
    pub fn on_press(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_press = Some(Rc::new(callback));
        self
    }

    /// What the end of the button shows.
    fn end(&self, theme: &Theme) -> Option<Widget> {
        match self.state {
            VoiceState::Idle => self.shortcut.as_ref().map(|shortcut| {
                Text::new(shortcut.clone())
                    .style(Theme::small(theme.muted_foreground))
                    .max_lines(Some(1))
                    .into()
            }),
            VoiceState::Recording => Some(
                SizedBox::new()
                    .width(72.0)
                    .height(20.0)
                    .child(Waveform::new("", self.levels.iter().copied()).fade_edges(true))
                    .into(),
            ),
            VoiceState::Processing => {
                let color = theme.muted_foreground;
                Some(
                    Looping::new(Duration::from_millis(1200), move |phase| dots(color, phase))
                        .into(),
                )
            }
            VoiceState::Success => Some(icon(Glyph::Check, 16.0, theme.foreground)),
            VoiceState::Error => Some(icon(Glyph::Close, 16.0, theme.destructive_text())),
        }
    }

    fn draw(&self, theme: &Theme, state: Interaction) -> Widget {
        let fill = if state.hovered || state.pressed {
            theme.accent
        } else {
            theme.background
        };
        let mut parts: Vec<Widget> = vec![
            Text::new(self.label.clone())
                .style(Theme::label(theme.foreground))
                .max_lines(Some(1))
                .into(),
        ];
        parts.extend(self.end(theme));
        Container::new()
            .height(36.0)
            .padding(EdgeInsets::symmetric(16.0, 0.0))
            .decoration(
                BoxDecoration::new()
                    .color(fill)
                    .border(Border::new(1.0, theme.input))
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(
                Row::new(parts)
                    .main_axis_size(MainAxisSize::Min)
                    .spacing(12.0),
            )
            .into()
    }
}

/// Three dots that light up in turn.
fn dots(color: Color, phase: f32) -> Widget {
    let dot = |delay: f32| {
        let wave = ((phase - delay) * TAU).cos();
        let dot = Container::new().width(5.0).height(5.0).decoration(
            BoxDecoration::new()
                .color(color)
                .border_radius(BorderRadius::circular(2.5)),
        );
        Opacity::new(wave.mul_add(0.35, 0.65), dot)
    };
    Row::new([dot(0.0), dot(0.15), dot(0.3)])
        .main_axis_size(MainAxisSize::Min)
        .spacing(4.0)
        .into()
}

impl From<VoiceButton> for Widget {
    fn from(value: VoiceButton) -> Self {
        let drawn = value.clone();
        let label = format!("{}{}", value.label, value.state.description());
        let mut pressable = Pressable::new(label, move |theme, state| drawn.draw(theme, state));
        if let Some(on_press) = value.on_press
            && value.state != VoiceState::Processing
        {
            pressable = pressable.on_press(move || on_press());
        }
        pressable.into()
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
