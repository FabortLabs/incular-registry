//! What runs now, and where it came from.

use super::{
    super::{
        button::{Button, ButtonSize, ButtonVariant},
        icon::{Glyph, icon},
        marks::{Mark, mark},
        theme::Theme,
    },
    hues::trend,
    tile::{Shape, tile},
};
use incular::prelude::*;
use std::rc::Rc;

/// Whether it can be used.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Health {
    Running,
    Building,
    Failed,
}

#[derive(Clone)]
pub struct Deployment {
    project: String,
    health: Health,
    change: String,
    branch: String,
    note: Option<String>,
    on_visit: Rc<dyn Fn()>,
}

impl Deployment {
    /// `change` is the title of the last change, on `branch`.
    #[must_use]
    pub fn new(
        project: impl Into<String>,
        health: Health,
        change: impl Into<String>,
        branch: impl Into<String>,
        on_visit: impl Fn() + 'static,
    ) -> Self {
        Self {
            project: project.into(),
            health,
            change: change.into(),
            branch: branch.into(),
            note: None,
            on_visit: Rc::new(on_visit),
        }
    }

    /// One more line, such as "Firewall active".
    #[must_use]
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let (word, color) = match self.health {
            Health::Running => ("Running", trend(theme, 1.0)),
            Health::Building => ("Building", super::hues::hue(1)),
            Health::Failed => ("Failed", theme.destructive),
        };
        let dot = Container::new().width(10.0).height(10.0).decoration(
            BoxDecoration::new()
                .color(color)
                .border_radius(BorderRadius::circular(5.0)),
        );
        let dot = Semantics::new(dot).role(SemanticRole::Image).label(word);
        let text = |text: &str, style: TextStyle| {
            Text::new(text)
                .style(style)
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis)
        };
        let head = Row::new([
            Widget::from(Expanded::new(text(
                &self.project,
                Theme::label(theme.card_foreground),
            ))),
            dot.into(),
        ]);
        let gray = theme.muted_foreground;
        let row = |sign: Widget, words: &str| -> Widget {
            let words = Expanded::new(text(words, Theme::small(theme.card_foreground)));
            Row::new([sign, words.into()]).spacing(8.0).into()
        };
        let rows = [
            row(mark(Mark::Pencil, 13.0, gray), &self.change),
            row(mark(Mark::ArrowRight, 13.0, gray), &self.branch),
        ];
        let note = self.note.as_ref();
        let note = note.map(|note| row(icon(Glyph::Check, 13.0, trend(theme, 1.0)), note));
        let rows = Column::new(rows.into_iter().chain(note))
            .main_axis_size(MainAxisSize::Min)
            .spacing(6.0);
        let on_visit = Rc::clone(&self.on_visit);
        let visit = Button::new("Visit")
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Small)
            .on_press(move || on_visit());
        let content = Column::new([Widget::from(head), rows.into(), visit.into()])
            .main_axis_alignment(MainAxisAlignment::SpaceBetween)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        tile(theme, Shape::Square, content)
    }
}

impl From<Deployment> for Widget {
    fn from(value: Deployment) -> Self {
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
