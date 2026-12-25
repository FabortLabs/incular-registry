//! A list that new things drop into from above, one after the other.

use super::super::{letters::position, motion::Looping};
use incular::{
    config::Clip,
    prelude::*,
    widgets::{KeyedSubtree, ValueKey},
};
use std::{rc::Rc, time::Duration};

/// It shows its items over and over, for a page that presents something. For
/// news that really comes in, use the list of your app.
#[derive(Clone)]
pub struct AnimatedList {
    items: Rc<[Widget]>,
    height: f32,
    shown: usize,
    each: Duration,
}

impl AnimatedList {
    /// `height` is that of every item, with the space below it.
    #[must_use]
    pub fn new(height: f32, items: impl IntoIterator<Item = impl Into<Widget>>) -> Self {
        Self {
            items: items.into_iter().map(Into::into).collect(),
            height,
            shown: 4,
            each: Duration::from_millis(1600),
        }
    }

    /// How many items are in view.
    #[must_use]
    pub fn shown(mut self, count: usize) -> Self {
        self.shown = count;
        self
    }

    /// The time from one item to the next.
    #[must_use]
    pub fn each(mut self, period: Duration) -> Self {
        self.each = period;
        self
    }

    fn at(&self, phase: f32) -> Widget {
        /// The part of its time in which an item comes in.
        const COMING: f32 = 0.35;
        let count = self.items.len();
        let now = phase * position(count);
        let items = (0..=self.shown.min(count.saturating_sub(1))).filter_map(|age| {
            // The newest item is number `now`, and `age` have come after.
            let index = (0..count).rfind(|index| position(*index) <= now)?;
            let part = ((now - position(index)) / COMING).min(1.0);
            let part = Curve::EaseOutBack.transform(part);
            let item = (index + count - age % count) % count;
            let place = (position(age) - 1.0 + part) * self.height;
            let last = age == self.shown;
            let (light, size) = match age {
                0 => (part.clamp(0.0, 1.0), part.max(0.01)),
                _ if last => (1.0 - part.clamp(0.0, 1.0), 1.0),
                _ => (1.0, 1.0),
            };
            let shown = Transform::scale(size, self.items.get(item)?.clone());
            let shown = KeyedSubtree::new(ValueKey::new(item), Opacity::new(light, shown));
            Some(
                Positioned::new(shown)
                    .left(0.0)
                    .right(0.0)
                    .top(place)
                    .height(self.height),
            )
        });
        Stack::new(items.collect::<Vec<Positioned>>())
            .clip_behavior(Clip::None)
            .into()
    }
}

impl From<AnimatedList> for Widget {
    fn from(value: AnimatedList) -> Self {
        let count = value.items.len().max(1);
        let period = value
            .each
            .saturating_mul(u32::try_from(count).unwrap_or(u32::MAX));
        let height = value.height * position(value.shown);
        let still = 1.0 - 0.01 / position(count);
        let list = Looping::new(period, move |phase| value.at(phase)).still(still);
        SizedBox::new()
            .height(height)
            .child(ClipRect::new(list))
            .into()
    }
}

// Adapted from Magic UI, <https://github.com/magicuidesign/magicui>, under the MIT License:
//
// Copyright (c) Magic UI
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
