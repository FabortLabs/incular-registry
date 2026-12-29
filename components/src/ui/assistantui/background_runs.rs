//! What still runs somewhere else, and what waits to be looked at.

use super::super::{
    icon::{Glyph, icon},
    pressable::Pressable,
    spinner::Spinner,
    theme::Theme,
    toolui::panel::{panel, stack},
};
use incular::prelude::*;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RunState {
    Running,
    Ready,
    Failed,
}

#[derive(Clone, Debug)]
pub struct Run {
    title: String,
    state: RunState,
    time: String,
    result: Option<String>,
}

impl Run {
    /// `time` is how long it took until now, such as "4 min".
    #[must_use]
    pub fn new(title: impl Into<String>, state: RunState, time: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            state,
            time: time.into(),
            result: None,
        }
    }

    /// What came of it, in a few words.
    #[must_use]
    pub fn result(mut self, result: impl Into<String>) -> Self {
        self.result = Some(result.into());
        self
    }
}

#[derive(Clone)]
pub struct BackgroundRuns {
    runs: Vec<Run>,
    on_open: Rc<dyn Fn(usize)>,
}

impl BackgroundRuns {
    /// `on_open` gets the index of a run that is over.
    #[must_use]
    pub fn new(runs: impl IntoIterator<Item = Run>, on_open: impl Fn(usize) + 'static) -> Self {
        Self {
            runs: runs.into_iter().collect(),
            on_open: Rc::new(on_open),
        }
    }

    /// How many are ready, or else how many still run.
    #[must_use]
    pub fn status(&self) -> String {
        let count = |state: RunState| self.runs.iter().filter(|run| run.state == state).count();
        match (count(RunState::Ready), count(RunState::Running)) {
            (0, 0) => "Nothing runs".to_owned(),
            (0, running) => format!("{running} running"),
            (ready, _) => format!("{ready} ready"),
        }
    }

    fn row(&self, index: usize, run: &Run) -> Widget {
        let (own, on_open) = (run.clone(), Rc::clone(&self.on_open));
        let said = match run.state {
            RunState::Running => "still runs",
            RunState::Ready => "ready",
            RunState::Failed => "failed",
        };
        Pressable::new(run.title.clone(), move |theme, state| {
            let sign = match own.state {
                RunState::Running => Spinner::new("Running").size(16.0).into(),
                RunState::Ready => icon(Glyph::Check, 16.0, theme.card_foreground),
                RunState::Failed => icon(Glyph::Close, 16.0, theme.destructive_text()),
            };
            let gray = Theme::small(theme.muted_foreground);
            let title = Text::new(own.title.clone()).style(Theme::label(theme.card_foreground));
            let result = own.result.as_ref();
            let result = result.map(|result| Text::new(result.clone()).style(gray.clone()).into());
            let words = stack(std::iter::once(title.into()).chain(result), 2.0);
            let fill = if state.hovered {
                theme.accent
            } else {
                Color::TRANSPARENT
            };
            let line = Row::new([
                sign,
                Expanded::new(words).into(),
                Widget::from(Text::new(own.time.clone()).style(gray)),
            ])
            .spacing(10.0);
            Container::new()
                .padding(EdgeInsets::symmetric(8.0, 8.0))
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(line)
                .into()
        })
        .enabled(run.state != RunState::Running)
        .semantics(move |semantics| semantics.description(said))
        .on_press(move || on_open(index))
        .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let title = Text::new("In the background").style(Theme::label(theme.card_foreground));
        let status = Text::new(self.status()).style(Theme::small(theme.muted_foreground));
        let status = Semantics::new(status).live_region(true);
        let head = Row::new([Widget::from(Expanded::new(title)), status.into()]);
        let rows = self.runs.iter().enumerate();
        let rows = rows.map(|(index, run)| self.row(index, run));
        let parts = [head.into(), stack(rows, 2.0)];
        panel(theme, "In the background", stack(parts, 10.0))
    }
}

impl From<BackgroundRuns> for Widget {
    fn from(value: BackgroundRuns) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from assistant-ui, <https://github.com/assistant-ui/assistant-ui>, under the MIT License:
//
// Copyright (c) 2026 AgentbaseAI Inc.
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
