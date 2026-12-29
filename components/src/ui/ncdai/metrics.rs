//! Figures of a period side by side, each with how it changed.

use super::super::{
    cult::shade::is_dark,
    letters::position,
    marks::{Mark, mark},
    theme::{Theme, hex},
};
use incular::{
    prelude::*,
    widgets::{ExcludeSemantics, IntrinsicHeight},
};
use std::rc::Rc;

/// One figure, for which more is better.
#[derive(Clone, Debug)]
pub struct Metric {
    label: String,
    value: String,
    change: Option<f32>,
}

impl Metric {
    /// `value` is as it should be read, such as "13,573" or "6m 21s".
    #[must_use]
    pub fn new(label: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            change: None,
        }
    }

    /// How many percent more or, below zero, less it is than in the period
    /// before.
    #[must_use]
    pub const fn change(mut self, percent: f32) -> Self {
        self.change = Some(percent);
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let label = Text::new(self.label.clone())
            .style(Theme::text(theme.muted_foreground))
            .max_lines(Some(1))
            .overflow(TextOverflow::Ellipsis);
        let top = std::iter::once(Expanded::new(label).into())
            .chain(self.change.map(|percent| change_mark(percent, theme)));
        let value = Text::new(self.value.clone())
            .style(Theme::title(theme.foreground))
            .max_lines(Some(1));
        let both = Column::new([Widget::from(Row::new(top).spacing(8.0)), value.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(8.0);
        let both = Padding::new(EdgeInsets::all(16.0), both);
        Semantics::new(both).container(true).into()
    }
}

/// How many percent more or, below zero, less a figure is than in the period
/// before, for figures where more is better.
#[must_use]
pub fn change_mark(percent: f32, theme: &Theme) -> Widget {
    // As exact as it is shown.
    let percent = (percent * 10.0).round() / 10.0;
    let (way, color, said) = if percent > 0.0 {
        let green = if is_dark(theme) {
            0x4a_de_80
        } else {
            0x15_80_3d
        };
        (Some(Mark::ArrowUp), hex(green), "Up by ")
    } else if percent < 0.0 {
        (Some(Mark::ArrowDown), theme.destructive_text(), "Down by ")
    } else {
        (None, theme.muted_foreground, "")
    };
    let text = format!("{}%", percent.abs());
    let said = format!("{said}{text} compared to the period before");
    let text = Text::new(text).style(Theme::small(color));
    let arrow = way.map(|way| mark(way, 12.0, color));
    let row = Row::new(arrow.into_iter().chain([text.into()]))
        .main_axis_size(MainAxisSize::Min)
        .spacing(2.0);
    Semantics::new(ExcludeSemantics::new(row))
        .label(said)
        .into()
}

/// As wide as its parent: in one row, or in rows of two where it is narrow.
#[derive(Clone, Debug)]
pub struct Metrics {
    metrics: Rc<[Metric]>,
}

impl Metrics {
    #[must_use]
    pub fn new(metrics: impl IntoIterator<Item = Metric>) -> Self {
        Self {
            metrics: metrics.into_iter().collect(),
        }
    }

    fn build(&self, wide: f32, theme: &Theme) -> Widget {
        const LEAST: f32 = 150.0;
        let count = self.metrics.len().max(1);
        let columns = if wide / position(count) < LEAST {
            2
        } else {
            count
        };
        let line = BorderSide::new(theme.border, 1.0, BorderStyle::Solid);
        let rows = self.metrics.chunks(columns).enumerate();
        let rows = rows.map(|(row, metrics)| {
            let cells = (0..columns).map(|column| {
                let metric = metrics.get(column).map(|metric| metric.build(theme));
                let top = if row == 0 { BorderSide::NONE } else { line };
                let left = if column == 0 { BorderSide::NONE } else { line };
                let cell = Container::new().decoration(BoxDecoration::new().directional_border(
                    BorderDirectional::only(top, left, BorderSide::NONE, BorderSide::NONE),
                ));
                Expanded::new(match metric {
                    Some(metric) => cell.child(metric),
                    None => cell,
                })
            });
            IntrinsicHeight::new(Row::new(cells).cross_axis_alignment(CrossAxisAlignment::Stretch))
        });
        Column::new(rows).main_axis_size(MainAxisSize::Min).into()
    }
}

impl From<Metrics> for Widget {
    fn from(value: Metrics) -> Self {
        Builder::new(move |context| {
            let (theme, value) = (Theme::of(context), value.clone());
            LayoutBuilder::new(move |_, room| value.build(room.max_width(), &theme)).into()
        })
        .into()
    }
}

// Adapted from Chanhdai, <https://github.com/ncdai/chanhdai.com>, under the MIT License:
//
// Copyright (c) 2026 Chánh Đại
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
