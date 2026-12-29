//! Something that your voice fills in or steers, such as a form or a page.

use super::{super::theme::Theme, voice_button::VoiceButton};
use incular::prelude::*;

/// As wide as its parent.
#[derive(Clone)]
pub struct VoicePanel {
    title: String,
    about: String,
    button: VoiceButton,
    content: Widget,
    error: Option<String>,
}

impl VoicePanel {
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        about: impl Into<String>,
        button: VoiceButton,
        content: impl Into<Widget>,
    ) -> Self {
        Self {
            title: title.into(),
            about: about.into(),
            button,
            content: content.into(),
            error: None,
        }
    }

    /// Why nothing was understood.
    #[must_use]
    pub fn error(mut self, error: Option<String>) -> Self {
        self.error = error;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let title = Text::new(self.title.clone()).style(Theme::title(theme.foreground));
        let about = Text::new(self.about.clone()).style(Theme::text(theme.muted_foreground));
        let mut words = vec![Widget::from(title), about.into()];
        words.extend(self.error.clone().map(|error| {
            let error = Text::new(error).style(Theme::text(theme.destructive_text()));
            Widget::from(Semantics::new(error).live_region(true))
        }));
        let words = Column::new(words)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(4.0);
        let head = Row::new([
            Widget::from(Expanded::new(words)),
            self.button.clone().into(),
        ])
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(16.0);
        let all = Column::new([Widget::from(head), self.content.clone()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(24.0);
        Container::new()
            .padding(EdgeInsets::all(24.0))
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

impl From<VoicePanel> for Widget {
    fn from(value: VoicePanel) -> Self {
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
