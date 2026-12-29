//! A figure over the map it comes from.

use super::{
    super::{ncdai::metrics::change_mark, theme::Theme},
    region_map::RegionMap,
};
use incular::prelude::*;

/// Pointing at a region shows the figure there.
#[derive(Clone)]
pub struct MapStat {
    title: String,
    total: String,
    map: RegionMap,
    change: Option<f32>,
}

impl MapStat {
    /// `total` is shown until a region is pointed at.
    #[must_use]
    pub fn new(title: impl Into<String>, total: impl Into<String>, map: RegionMap) -> Self {
        Self {
            title: title.into(),
            total: total.into(),
            map: map.bare(),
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

    fn build(&self, theme: &Theme, hovered: &Signal<Option<usize>>) -> Widget {
        let region = hovered.get();
        let name = region.and_then(|index| self.map.regions().get(index));
        let name = name.map_or("In all regions", |region| region.name.as_str());
        let value = region.map_or_else(|| self.total.clone(), |index| self.map.written(index));
        let texts = Column::new([
            Text::new(self.title.clone()).style(Theme::text(theme.muted_foreground)),
            Text::new(value).style(Theme::title(theme.foreground).font_size(28.0)),
            Text::new(name).style(Theme::small(theme.muted_foreground)),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(6.0);
        let map = self.map.clone().hovered(hovered.clone());
        let map = SizedBox::new().height(150.0).child(map);
        let content = Column::new([Widget::from(texts), map.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(12.0);
        let content: Widget = Padding::new(EdgeInsets::all(16.0), content).into();
        let change = self.change.map(|percent| {
            let change = change_mark(percent, theme);
            Positioned::new(IgnorePointer::new(change))
                .top(18.0)
                .right(16.0)
                .into()
        });
        let round = BorderRadius::circular(12.0);
        let content = Stack::new(std::iter::once(content).chain(change));
        Container::new()
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(round),
            )
            .child(ClipRRect::new(round, content))
            .into()
    }
}

impl From<MapStat> for Widget {
    fn from(value: MapStat) -> Self {
        Self::with_mounted_value(
            || Signal::new(None),
            move |hovered, context| value.build(&Theme::of(context), hovered),
        )
    }
}

// Adapted from Bklit UI, <https://github.com/bklit/bklit-ui>, under the MIT License:
//
// Copyright (c) 2026 uixmat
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
