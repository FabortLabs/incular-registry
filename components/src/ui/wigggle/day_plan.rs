//! All that is planned for some days, one under the other.

use super::{
    super::theme::Theme,
    hues::hue,
    tile::{Shape, header, tile},
};
use incular::prelude::*;

/// Something that is planned.
#[derive(Clone, Debug)]
pub struct Entry {
    title: String,
    place: String,
    times: [String; 2],
}

impl Entry {
    /// `from` and `to` are shown as given, such as "9:00".
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        place: impl Into<String>,
        from: impl Into<String>,
        to: impl Into<String>,
    ) -> Self {
        Self {
            title: title.into(),
            place: place.into(),
            times: [from.into(), to.into()],
        }
    }
}

/// It scrolls when there is more than fits.
#[derive(Clone, Debug, Default)]
pub struct DayPlan {
    days: Vec<(String, Vec<Entry>)>,
}

impl DayPlan {
    #[must_use]
    pub const fn new() -> Self {
        Self { days: Vec::new() }
    }

    /// `name` is such as "Friday 12 June", or "Tomorrow".
    #[must_use]
    pub fn day(
        mut self,
        name: impl Into<String>,
        entries: impl IntoIterator<Item = Entry>,
    ) -> Self {
        self.days.push((name.into(), entries.into_iter().collect()));
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let two = |lines: [(&String, TextStyle); 2], end: bool| {
            let lines = lines.map(|(text, style)| {
                Text::new(text.clone())
                    .style(style)
                    .max_lines(Some(1))
                    .overflow(TextOverflow::Ellipsis)
            });
            let side = if end {
                CrossAxisAlignment::End
            } else {
                CrossAxisAlignment::Start
            };
            Column::new(lines)
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(side)
        };
        let gray = Theme::small(theme.muted_foreground);
        let days = self.days.iter().map(|(name, entries)| {
            let line = Container::new().height(1.0).color(theme.border).into();
            let rows = entries.iter().enumerate().map(|(index, entry)| {
                let bar = Container::new().width(3.0).height(34.0).decoration(
                    BoxDecoration::new()
                        .color(hue(index))
                        .border_radius(BorderRadius::circular(2.0)),
                );
                let title = (&entry.title, Theme::label(theme.card_foreground));
                let words = two([title, (&entry.place, gray.clone())], false);
                let [from, to] = entry.times.each_ref();
                let times = two([(from, gray.clone()), (to, gray.clone())], true);
                Row::new([Widget::from(bar), Expanded::new(words).into(), times.into()])
                    .spacing(10.0)
                    .into()
            });
            let empty = entries
                .is_empty()
                .then(|| Text::new("Nothing planned").style(gray.clone()).into());
            let head = [header(theme, name, None), line];
            Column::new(head.into_iter().chain(rows).chain(empty))
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .spacing(10.0)
        });
        let days = Column::new(days)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(18.0);
        tile(theme, Shape::Large, SingleChildScrollView::new(days))
    }
}

impl From<DayPlan> for Widget {
    fn from(value: DayPlan) -> Self {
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
