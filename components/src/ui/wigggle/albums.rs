//! Covers next to each other, one step at a time.

use super::{
    super::{
        icon::{Glyph, icon},
        pressable::Pressable,
        theme::Theme,
    },
    tile::{Shape, header, tile},
};
use incular::prelude::*;
use std::rc::Rc;

/// Four covers are seen at once. After the last comes the first.
#[derive(Clone)]
pub struct Albums {
    title: String,
    covers: Rc<[(String, Widget)]>,
}

impl Albums {
    /// The name of each album, and its cover, which fills what it gets.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        covers: impl IntoIterator<Item = (impl Into<String>, impl Into<Widget>)>,
    ) -> Self {
        let covers = covers.into_iter();
        Self {
            title: title.into(),
            covers: covers
                .map(|(name, cover)| (name.into(), cover.into()))
                .collect(),
        }
    }

    fn build(&self, first: &Signal<usize>, theme: &Theme) -> Widget {
        const SEEN: usize = 4;
        let (count, now) = (self.covers.len(), first.get());
        let seen = (0..SEEN.min(count)).filter_map(|step| self.covers.get((now + step) % count));
        let seen = seen.map(|(name, cover)| {
            let cover = ClipRRect::new(theme.radius, cover.clone());
            let cover = AspectRatio::new(1.0, cover);
            Expanded::new(
                Semantics::new(cover)
                    .role(SemanticRole::Image)
                    .label(name.clone()),
            )
        });
        let covers = Row::new(seen).spacing(10.0);
        let step = |label: &str, glyph: Glyph, by: usize| {
            let first = first.clone();
            Pressable::new(label, move |theme, state| {
                let color = if state.hovered {
                    theme.card_foreground
                } else {
                    theme.muted_foreground
                };
                SizedBox::new()
                    .width(28.0)
                    .height(24.0)
                    .child(Center::new(icon(glyph, 16.0, color)))
                    .into()
            })
            .enabled(count > SEEN)
            .on_press(move || {
                first.set((now + by) % count);
            })
            .into()
        };
        let note = format!("{} of {count}", (now + 1).min(count));
        let foot = Row::new([
            step("Previous", Glyph::ChevronLeft, count.saturating_sub(1)),
            Widget::from(Text::new(note).style(Theme::small(theme.muted_foreground))),
            step("Next", Glyph::ChevronRight, 1),
        ])
        .main_axis_alignment(MainAxisAlignment::SpaceBetween);
        let content = Column::new([header(theme, &self.title, None), covers.into(), foot.into()])
            .main_axis_alignment(MainAxisAlignment::SpaceBetween)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        tile(theme, Shape::Wide, content)
    }
}

impl From<Albums> for Widget {
    fn from(value: Albums) -> Self {
        Self::with_mounted_value(
            || Signal::new(0),
            move |first, context| value.build(first, &Theme::of(context)),
        )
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
