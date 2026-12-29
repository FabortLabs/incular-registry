//! Records a note, and shows it as text.

use super::{
    super::{
        button::{Button, ButtonSize, ButtonVariant},
        scroll_area::ScrollArea,
        theme::Theme,
    },
    copy_text::copy_text,
    live_waveform::{Hearing, LiveWaveform},
};
use incular::prelude::*;
use std::{rc::Rc, time::Duration};

/// How far a recording is.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum Recording {
    #[default]
    Ready,
    Running,
    /// It is being turned into text.
    Processing,
    Done {
        text: String,
        /// How long the work took.
        took: Duration,
    },
    /// Why there is no text.
    Failed(String),
}

/// The recording and its latest loudnesses, from 0 to 1, are signals you own.
#[derive(Clone)]
pub struct Transcriber {
    recording: Signal<Recording>,
    levels: Signal<Vec<f32>>,
    shortcut: Option<String>,
    on_toggle: Rc<dyn Fn()>,
}

impl Transcriber {
    /// `on_toggle` is called to start and to stop.
    #[must_use]
    pub fn new(
        recording: Signal<Recording>,
        levels: Signal<Vec<f32>>,
        on_toggle: impl Fn() + 'static,
    ) -> Self {
        Self {
            recording,
            levels,
            shortcut: None,
            on_toggle: Rc::new(on_toggle),
        }
    }

    /// A hint on the button, such as `Alt Space`. It does not bind the keys.
    #[must_use]
    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    fn inside(&self, recording: &Recording, theme: &Theme) -> Widget {
        let wave = |hearing| LiveWaveform::new("Microphone", self.levels.clone(), hearing).into();
        let text = |text: &str, color| {
            let text = Text::new(text).style(Theme::text(color).line_height_absolute(24.0));
            let text = Padding::new(EdgeInsets::symmetric(24.0, 4.0), text);
            Widget::from(ScrollArea::new(
                Align::new(Alignment::TOP_LEFT, text).height_factor(1.0),
            ))
        };
        match recording {
            Recording::Ready => wave(Hearing::Off),
            Recording::Running => wave(Hearing::Live),
            Recording::Processing => wave(Hearing::Processing),
            Recording::Failed(why) => text(why, theme.destructive_text()),
            Recording::Done { text: words, .. } => {
                let copy = Padding::new(EdgeInsets::only(0.0, 0.0, 12.0, 0.0), copy_text(words));
                Row::new([
                    Widget::from(Expanded::new(text(words, theme.foreground))),
                    copy.into(),
                ])
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .into()
            }
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        let recording = self.recording.get();
        let inside = SizedBox::new()
            .height(128.0)
            .child(self.inside(&recording, theme));
        let said = match &recording {
            Recording::Done { took, .. } => format!("{:.2} s", took.as_secs_f64()),
            Recording::Failed(_) => "Error".into(),
            Recording::Running => "Recording".into(),
            Recording::Processing => "Processing".into(),
            Recording::Ready => String::new(),
        };
        let said = Text::new(said).style(Theme::small(theme.muted_foreground));
        let said = Semantics::new(said).live_region(true);
        let running = recording == Recording::Running;
        let toggle = self.on_toggle.clone();
        let button = Button::new(if running { "Stop" } else { "Record" })
            .size(ButtonSize::Small)
            .variant(ButtonVariant::Outline)
            .enabled(recording != Recording::Processing)
            .on_press(move || toggle());
        let mut foot = vec![Widget::from(Expanded::new(said))];
        foot.extend(self.shortcut.as_deref().map(|shortcut| {
            let style = Theme::small(theme.muted_foreground);
            Widget::from(Text::new(shortcut).style(style))
        }));
        foot.push(button.into());
        let foot = Padding::new(
            EdgeInsets::symmetric(16.0, 8.0),
            Row::new(foot).spacing(10.0),
        );
        let line = Container::new().height(1.0).color(theme.border);
        let all = Column::new([
            Widget::from(Padding::new(EdgeInsets::symmetric(0.0, 24.0), inside)),
            line.into(),
            foot.into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch);
        Container::new()
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(14.0))
                    .box_shadow(Theme::elevation()),
            )
            .child(all)
            .into()
    }
}

impl From<Transcriber> for Widget {
    fn from(value: Transcriber) -> Self {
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
