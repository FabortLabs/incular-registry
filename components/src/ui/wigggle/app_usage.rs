//! How long apps were used, hour by hour.

use super::{
    super::{drawing::filling, evilcharts::chart::float, motion::glide, theme::Theme},
    hues::hue,
    tile::{Shape, tile},
};
use incular::{painting::CornerRadii, prelude::*, widgets::ExcludeSemantics};
use std::{rc::Rc, time::Duration};

/// There is room for four apps.
#[derive(Clone, Debug)]
pub struct AppUsage {
    hours: Vec<String>,
    apps: Vec<(String, Vec<u16>)>,
}

impl AppUsage {
    /// The names of the hours, such as "9".
    #[must_use]
    pub fn new(hours: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            hours: hours.into_iter().map(Into::into).collect(),
            apps: Vec::new(),
        }
    }

    /// The minutes an app was used in each hour.
    #[must_use]
    pub fn app(mut self, name: impl Into<String>, minutes: impl IntoIterator<Item = u16>) -> Self {
        if self.apps.len() < 4 {
            self.apps.push((name.into(), minutes.into_iter().collect()));
        }
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let rows = self.apps.iter().enumerate();
        let rows = rows.map(|(index, (name, minutes))| {
            let total: u32 = minutes.iter().copied().map(u32::from).sum();
            let dot = Container::new().width(8.0).height(8.0).decoration(
                BoxDecoration::new()
                    .color(hue(index))
                    .border_radius(BorderRadius::circular(2.0)),
            );
            let name = Text::new(name.clone())
                .style(Theme::small(theme.muted_foreground))
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis);
            Row::new([
                Widget::from(dot),
                Expanded::new(name).into(),
                Text::new(time(total))
                    .style(Theme::small(theme.card_foreground))
                    .into(),
            ])
            .spacing(8.0)
        });
        let rows = Column::new(rows).main_axis_alignment(MainAxisAlignment::SpaceEvenly);
        let columns: Rc<[Vec<f32>]> = (0..self.hours.len())
            .map(|hour| {
                let minutes = self.apps.iter().map(|(_, minutes)| minutes.get(hour));
                minutes
                    .map(|one| one.copied().map_or(0.0, f32::from))
                    .collect()
            })
            .collect();
        let bars = glide(0.0, 1.0, Duration::from_millis(900), move |grown| {
            filling((Rc::clone(&columns), grown), draw)
        });
        let hours = self.hours.iter().map(|hour| {
            let hour = Text::new(hour.clone())
                .style(Theme::small(theme.muted_foreground))
                .align(TextAlign::Center);
            Expanded::new(hour)
        });
        let chart = Column::new([Expanded::new(bars).into(), Widget::from(Row::new(hours))])
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(6.0);
        let rows = SizedBox::new().width(128.0).child(rows);
        let chart = Expanded::new(ExcludeSemantics::new(chart));
        let content = Row::new([Widget::from(rows), chart.into()])
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(20.0);
        tile(theme, Shape::Wide, content)
    }
}

/// Such as "1 h 5 min".
fn time(minutes: u32) -> String {
    match (minutes / 60, minutes % 60) {
        (0, minutes) => format!("{minutes} min"),
        (hours, 0) => format!("{hours} h"),
        (hours, minutes) => format!("{hours} h {minutes} min"),
    }
}

fn draw((columns, grown): &(Rc<[Vec<f32>]>, f32), canvas: &mut Canvas, size: Size) {
    const WIDTH: f32 = 14.0;
    let sums = columns.iter().map(|column| column.iter().sum::<f32>());
    let most = sums.fold(1.0, f32::max);
    let room = size.width / float(columns.len()).max(1.0);
    for (hour, column) in columns.iter().enumerate() {
        let left = (float(hour) + 0.5).mul_add(room, -WIDTH / 2.0);
        let mut bottom = size.height;
        for (index, minutes) in column.iter().enumerate() {
            let high = minutes / most * size.height * grown;
            bottom -= high;
            let part = Rect::from_origin_size(
                Offset::new(left, bottom),
                Size::new(WIDTH, (high - 1.5).max(0.0)),
            );
            let part = RRect::new(part, CornerRadii::uniform(2.0));
            canvas.draw_rrect(part, &Paint::new().color(hue(index)));
        }
    }
}

impl From<AppUsage> for Widget {
    fn from(value: AppUsage) -> Self {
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
