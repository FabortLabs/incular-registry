//! A screen that something else moves the pointer on.

use super::{
    super::{
        drawing::{fade, filling, stroke},
        motion::glide,
        theme::Theme,
    },
    page_frame::PageFrame,
};
use incular::prelude::*;
use std::{rc::Rc, sync::Arc, time::Duration};

/// One thing that was done, at a place from 0 to 1 across and down.
#[derive(Clone, Debug)]
pub struct Act {
    what: String,
    target: String,
    at: Offset,
}

impl Act {
    /// Such as "Click" on "Save".
    #[must_use]
    pub fn new(what: impl Into<String>, target: impl Into<String>, x: f32, y: f32) -> Self {
        Self {
            what: what.into(),
            target: target.into(),
            at: Offset::new(x.clamp(0.0, 1.0), y.clamp(0.0, 1.0)),
        }
    }
}

/// The pointer glides to the act that `now` counts, from 0.
#[derive(Clone)]
pub struct DrivenScreen {
    address: String,
    screen: Widget,
    acts: Rc<[Act]>,
    now: Signal<usize>,
}

impl DrivenScreen {
    #[must_use]
    pub fn new(
        address: impl Into<String>,
        screen: impl Into<Widget>,
        acts: impl IntoIterator<Item = Act>,
        now: Signal<usize>,
    ) -> Self {
        Self {
            address: address.into(),
            screen: screen.into(),
            acts: acts.into_iter().collect(),
            now,
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        let now = self.now.get().min(self.acts.len().saturating_sub(1));
        let Some(act) = self.acts.get(now) else {
            return PageFrame::new(self.address.clone(), self.screen.clone()).into();
        };
        let before = now.checked_sub(1).and_then(|before| self.acts.get(before));
        let from = before.map_or(act.at, |before| before.at);
        let to = act.at;
        let colors = [theme.foreground, theme.background, theme.primary];
        let pointer = glide(0.0, 1.0, Duration::from_millis(600), move |gone| {
            filling(([from, to], gone, colors), draw)
        });
        let pointer = KeyedSubtree::new(ValueKey::new(now), pointer);
        let layers = Stack::new([
            Positioned::fill(self.screen.clone()),
            Positioned::fill(IgnorePointer::new(pointer)),
        ]);
        let frame = PageFrame::new(self.address.clone(), layers);
        let words = [
            (&act.what, Theme::label(theme.foreground)),
            (&act.target, Theme::text(theme.muted_foreground)),
        ];
        let words = words.map(|(text, style)| Text::new(text.clone()).style(style).into());
        let count = format!("{} of {}", now + 1, self.acts.len());
        let count = Text::new(count)
            .style(Theme::small(theme.muted_foreground))
            .align(TextAlign::End);
        let count: Widget = Expanded::new(count).into();
        let line = Row::new(words.into_iter().chain([count])).spacing(8.0);
        let line = Semantics::new(line).live_region(true);
        Column::new([Widget::from(Expanded::new(frame)), line.into()])
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(10.0)
            .into()
    }
}

fn draw(
    (way, gone, [ink, paper, trail]): &([Offset; 2], f32, [Color; 3]),
    canvas: &mut Canvas,
    size: Size,
) {
    let [from, to] = way.map(|at| Offset::new(at.x * size.width, at.y * size.height));
    let at = Offset::new(
        (to.x - from.x).mul_add(*gone, from.x),
        (to.y - from.y).mul_add(*gone, from.y),
    );
    canvas.draw_line(from, at, &stroke(fade(*trail, 0.35), 2.0));
    canvas.draw_circle(from, 5.0, &Paint::new().color(fade(*trail, 0.35)));
    // A ring opens where it arrives.
    let ring = 14.0 * gone;
    canvas.draw_circle(at, ring, &Paint::new().color(fade(*trail, 0.25 * gone)));
    let mut arrow = Path::builder();
    arrow.move_to(at);
    for [x, y] in [[0.0, 17.0], [4.5, 13.0], [12.0, 12.0]] {
        arrow.line_to(Offset::new(at.x + x, at.y + y));
    }
    arrow.close();
    let arrow = Arc::new(arrow.build());
    canvas.draw_path(arrow.clone(), &Paint::new().color(*ink), FillRule::NonZero);
    canvas.draw_path(arrow, &stroke(*paper, 1.5), FillRule::NonZero);
}

impl From<DrivenScreen> for Widget {
    fn from(value: DrivenScreen) -> Self {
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
