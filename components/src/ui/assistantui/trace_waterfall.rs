//! What a run did and when, as bars on one line of time.

use super::super::{
    drawing::drawing,
    pressable::Pressable,
    theme::Theme,
    toolui::panel::{fact, panel, stack},
};
use incular::{painting::CornerRadii, prelude::*};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outcome {
    Running,
    Done,
    Failed,
}

/// One step, and when it was, in milliseconds since the run began.
#[derive(Clone, Debug)]
pub struct Span {
    name: String,
    depth: u8,
    start: f32,
    length: f32,
    outcome: Outcome,
    facts: Vec<(String, String)>,
}

impl Span {
    /// `depth` is how many steps it is a part of.
    #[must_use]
    pub fn new(name: impl Into<String>, depth: u8, start: f32, length: f32) -> Self {
        Self {
            name: name.into(),
            depth,
            start: start.max(0.0),
            length: length.max(0.0),
            outcome: Outcome::Done,
            facts: Vec::new(),
        }
    }

    #[must_use]
    pub const fn outcome(mut self, outcome: Outcome) -> Self {
        self.outcome = outcome;
        self
    }

    /// More to know about it, shown once it is chosen.
    #[must_use]
    pub fn fact(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.facts.push((name.into(), value.into()));
        self
    }
}

#[derive(Clone, Debug)]
pub struct TraceWaterfall {
    spans: Rc<[Span]>,
}

impl TraceWaterfall {
    /// Give the steps in order, each after what it is a part of.
    #[must_use]
    pub fn new(spans: impl IntoIterator<Item = Span>) -> Self {
        Self {
            spans: spans.into_iter().collect(),
        }
    }

    fn total(&self) -> f32 {
        let ends = self.spans.iter().map(|span| span.start + span.length);
        ends.fold(0.0, f32::max)
    }

    fn build(&self, chosen: &Signal<Option<usize>>, theme: &Theme) -> Widget {
        let total = self.total();
        let title = Text::new("Trace").style(Theme::label(theme.card_foreground));
        let time = Text::new(duration(total)).style(Theme::small(theme.muted_foreground));
        let head = Row::new([Widget::from(Expanded::new(title)), time.into()]);
        let rows = self.spans.iter().enumerate().map(|(index, span)| {
            let open = chosen.get() == Some(index);
            let row = row(span, total.max(1.0), open, chosen.clone(), index);
            let facts = (open && !span.facts.is_empty()).then(|| {
                let facts = span
                    .facts
                    .iter()
                    .map(|(name, value)| fact(theme, name, value));
                let facts = stack(facts, 4.0);
                Container::new()
                    .padding(EdgeInsets::symmetric(12.0, 8.0))
                    .child(facts)
                    .into()
            });
            stack(std::iter::once(row).chain(facts), 0.0)
        });
        panel(theme, "Trace", stack([head.into(), stack(rows, 2.0)], 12.0))
    }
}

fn row(span: &Span, total: f32, open: bool, chosen: Signal<Option<usize>>, index: usize) -> Widget {
    const HEIGHT: f32 = 26.0;
    const NAMES: f32 = 150.0;
    const TIMES: f32 = 52.0;
    let said = match span.outcome {
        Outcome::Running => "still runs",
        Outcome::Done => "done",
        Outcome::Failed => "failed",
    };
    let said = format!(
        "{said}, began after {}, took {}",
        duration(span.start),
        duration(span.length)
    );
    let own = span.clone();
    let row = Pressable::new(span.name.clone(), move |theme, state| {
        let color = match own.outcome {
            Outcome::Running => theme.primary,
            Outcome::Done => theme.muted_foreground,
            Outcome::Failed => theme.destructive,
        };
        let bar = (own.start / total, own.length / total, color);
        let bar = drawing(Size::new(0.0, 8.0), bar, draw);
        let name = Text::new(own.name.clone())
            .style(Theme::small(theme.card_foreground))
            .max_lines(Some(1))
            .overflow(TextOverflow::Ellipsis);
        let name = Padding::new(
            EdgeInsets::only(f32::from(own.depth) * 12.0, 0.0, 0.0, 0.0),
            name,
        );
        let time = Text::new(duration(own.length))
            .style(Theme::small(theme.muted_foreground))
            .align(TextAlign::End);
        let fill = if open || state.hovered {
            theme.accent
        } else {
            Color::TRANSPARENT
        };
        let line = Row::new([
            Widget::from(SizedBox::new().width(NAMES).child(name)),
            Expanded::new(bar).into(),
            SizedBox::new().width(TIMES).child(time).into(),
        ])
        .spacing(8.0);
        Container::new()
            .height(HEIGHT)
            .padding(EdgeInsets::symmetric(6.0, 0.0))
            .decoration(
                BoxDecoration::new()
                    .color(fill)
                    .border_radius(BorderRadius::circular(theme.radius * 0.6)),
            )
            .child(line)
            .into()
    });
    row.semantics(move |semantics| semantics.description(said.clone()).expanded(open))
        .on_press(move || {
            chosen.set((!open).then_some(index));
        })
        .into()
}

fn draw(bar: &(f32, f32, Color), canvas: &mut Canvas, size: Size) {
    /// So that short steps can be seen, too.
    const LEAST: f32 = 3.0;
    let (start, length, color) = *bar;
    let wide = (length * size.width).max(LEAST);
    let left = (start * size.width).min(size.width - wide).max(0.0);
    let bar = Rect::from_origin_size(Offset::new(left, 0.0), Size::new(wide, size.height));
    let bar = RRect::new(bar, CornerRadii::uniform(size.height / 2.0));
    canvas.draw_rrect(bar, &Paint::new().color(color));
}

/// Such as "340 ms" or "2.4 s".
fn duration(milliseconds: f32) -> String {
    if milliseconds < 1000.0 {
        format!("{milliseconds:.0} ms")
    } else {
        format!("{:.1} s", milliseconds / 1000.0)
    }
}

impl From<TraceWaterfall> for Widget {
    fn from(value: TraceWaterfall) -> Self {
        Self::with_mounted_value(
            || Signal::new(None),
            move |chosen, context| value.build(chosen, &Theme::of(context)),
        )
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
