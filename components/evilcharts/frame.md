# Frame

Axes, names and tooltip for charts with a place for each category.

```sh
cargo incular add evilcharts/frame
```

- Works with incular 0.1.6
- Also adds: drawing, evilcharts/chart, theme

## ui/evilcharts/frame.rs

```rust
//! Axes, names and tooltip for charts with a place for each category.

use super::{
    super::{drawing::stroke, theme::Theme},
    chart::{HEIGHT, Scale, float, number, swatch},
};
use incular::{
    config::{Clip, StackFit},
    painting::CornerRadii,
    prelude::*,
    widgets::{ExcludeSemantics, MouseRegion},
};
use std::rc::Rc;

/// The room for the numbers at the left.
pub const AXIS_WIDTH: f32 = 44.0;
pub const LABEL_HEIGHT: f32 = 16.0;

/// A line of a tooltip.
#[derive(Clone, Debug)]
pub struct Detail {
    /// The colour of the mark that it is about.
    pub color: Option<Color>,
    pub name: String,
    pub value: String,
}

/// As large as its parent allows, and [`HEIGHT`] high where that sets no limit.
#[derive(Clone)]
pub struct Frame {
    /// What the chart shows and its values, for assistive technology.
    pub label: String,
    pub spoken: String,
    pub categories: Rc<[String]>,
    pub scale: Scale,
    pub legend: Option<Widget>,
    /// Draws the marks, told which category is under the pointer.
    pub marks: Rc<dyn Fn(Option<usize>) -> Widget>,
    pub details: Rc<dyn Fn(usize) -> Vec<Detail>>,
}

impl Frame {
    fn build(&self, theme: Theme, hovered: &Signal<Option<usize>>) -> Widget {
        let plot = Row::new([
            SizedBox::new()
                .width(AXIS_WIDTH)
                .child(ticks(&theme, self.scale))
                .into(),
            Widget::from(Expanded::new(self.plot(theme, hovered))),
        ])
        .cross_axis_alignment(CrossAxisAlignment::Stretch);
        let mut sections: Vec<Widget> = Vec::new();
        sections.extend(self.legend.clone());
        sections.push(Expanded::new(plot).into());
        sections.push(names(&theme, self.categories.clone()));
        let chart = Column::new(sections)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(12.0);
        Semantics::new(ExcludeSemantics::new(chart))
            .role(SemanticRole::Image)
            .label(self.label.clone())
            .value(self.spoken.clone())
            .into()
    }

    fn plot(&self, theme: Theme, hovered: &Signal<Option<usize>>) -> Widget {
        let (frame, hovered) = (self.clone(), hovered.clone());
        LayoutBuilder::new(move |_, constraints| {
            let (count, width) = (frame.categories.len(), constraints.max_width());
            let band = width / float(count.max(1));
            let at = hovered.get().filter(|index| *index < count);
            let mut layers = vec![(frame.marks)(at)];
            if let Some(index) = at {
                let middle = (float(index) + 0.5) * band;
                let title = frame.categories.get(index).cloned().unwrap_or_default();
                let tooltip = tooltip(&theme, title, (frame.details)(index));
                let tooltip = Positioned::new(tooltip).top(0.0);
                // On whichever side has the room.
                layers.push(
                    if middle < width / 2.0 {
                        tooltip.left(middle + 12.0)
                    } else {
                        tooltip.right(width - middle + 12.0)
                    }
                    .into(),
                );
            }
            let (enter, leave) = (hovered.clone(), hovered.clone());
            MouseRegion::new(
                Stack::new(layers)
                    .fit(StackFit::Expand)
                    .clip_behavior(Clip::None),
            )
            .on_hover(move |event| {
                enter.set((0..count).rfind(|index| float(*index) * band <= event.local_position.x));
            })
            .on_exit(move |_| {
                leave.set(None);
            })
            .into()
        })
        .into()
    }
}

impl From<Frame> for Widget {
    fn from(value: Frame) -> Self {
        let chart = Self::with_mounted_value(
            || Signal::new(None),
            move |hovered, context| value.build(Theme::of(context), hovered),
        );
        LimitedBox::new(chart).max_height(HEIGHT).into()
    }
}

/// The box that names what is under the pointer.
#[must_use]
pub fn tooltip(theme: &Theme, title: String, details: Vec<Detail>) -> Widget {
    let strong = Theme::small(theme.popover_foreground).font_weight(FontWeight::MEDIUM);
    let mut lines: Vec<Widget> = vec![Text::new(title).style(strong.clone()).into()];
    lines.extend(details.into_iter().map(|detail| {
        let mut parts: Vec<Widget> = Vec::new();
        parts.extend(detail.color.map(swatch));
        parts.push(
            Text::new(detail.name)
                .style(Theme::small(theme.muted_foreground))
                .into(),
        );
        parts.push(Text::new(detail.value).style(strong.clone()).into());
        Row::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .spacing(6.0)
            .into()
    }));
    Container::new()
        .padding(EdgeInsets::symmetric(10.0, 8.0))
        .decoration(theme.popover_decoration())
        .child(
            Column::new(lines)
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .spacing(4.0),
        )
        .into()
}

/// The categories, or as many of them as fit side by side.
fn names(theme: &Theme, categories: Rc<[String]>) -> Widget {
    let style = Theme::small(theme.muted_foreground);
    let names = LayoutBuilder::new(move |_, constraints| {
        let count = u16::try_from(categories.len()).unwrap_or(u16::MAX).max(1);
        let band = constraints.max_width() / f32::from(count);
        let longest = categories
            .iter()
            .map(|name| name.chars().count())
            .max()
            .unwrap_or_default();
        // Seven units a letter is a little more than the font needs.
        let needed = f32::from(u16::try_from(longest).unwrap_or(u16::MAX)).mul_add(7.0, 8.0);
        let every = (1..=count)
            .find(|every| f32::from(*every) * band >= needed)
            .unwrap_or(count);
        let width = needed.max(band);
        let names = categories
            .iter()
            .zip(0..count)
            .step_by(every.into())
            .map(|(name, index)| {
                let middle = (f32::from(index) + 0.5) * band;
                let name = Text::new(name.clone())
                    .style(style.clone())
                    .align(TextAlign::Center)
                    .max_lines(Some(1));
                Positioned::new(name)
                    .left(middle - width / 2.0)
                    .width(width)
                    .top(0.0)
            });
        Stack::new(names).clip_behavior(Clip::None).into()
    });
    Padding::new(
        EdgeInsets::only(AXIS_WIDTH, 0.0, 0.0, 0.0),
        SizedBox::new().height(LABEL_HEIGHT).child(names),
    )
    .into()
}

/// The numbers beside the grid lines.
#[must_use]
pub fn ticks(theme: &Theme, scale: Scale) -> Widget {
    let style = Theme::small(theme.muted_foreground);
    LayoutBuilder::new(move |_, constraints| {
        let height = constraints.max_height();
        let ticks = scale.ticks().map(|tick| {
            let middle = (1.0 - scale.share(tick)) * height;
            Positioned::new(
                Text::new(number(tick))
                    .style(style.clone())
                    .align(TextAlign::Right)
                    .max_lines(Some(1)),
            )
            .left(0.0)
            .right(8.0)
            .top(middle - LABEL_HEIGHT / 2.0)
        });
        Stack::new(ticks)
            .fit(StackFit::Expand)
            .clip_behavior(Clip::None)
            .into()
    })
    .into()
}

/// The lines behind the marks, one for each number on the axis.
pub fn grid(canvas: &mut Canvas, size: Size, scale: Scale, color: Color) {
    for tick in scale.ticks() {
        let y = (1.0 - scale.share(tick)) * size.height;
        let line = stroke(color, 1.0);
        canvas.draw_line(Offset::new(0.0, y), Offset::new(size.width, y), &line);
    }
}

/// The thickest a bar gets; the rest of the band stays empty.
pub const BAR: f32 = 24.0;
/// The space between bars that touch.
pub const GAP: f32 = 2.0;
/// The corner radius at the end of a bar away from the baseline.
const CORNER: f32 = 4.0;

/// A bar from the baseline to `end`, rounded at the end.
pub fn bar(
    canvas: &mut Canvas,
    x: f32,
    width: f32,
    [base, end]: [f32; 2],
    rounded: bool,
    color: Color,
) {
    let (top, bottom) = (base.min(end), base.max(end));
    let corner = if rounded {
        CORNER.min(bottom - top).min(width / 2.0)
    } else {
        0.0
    };
    let upwards = end <= base;
    let (above, below) = if upwards {
        (corner, 0.0)
    } else {
        (0.0, corner)
    };
    let shape = RRect::new(
        Rect::from_origin_size(Offset::new(x, top), Size::new(width, bottom - top)),
        CornerRadii {
            top_left: above,
            top_right: above,
            bottom_left: below,
            bottom_right: below,
        },
    );
    canvas.draw_rrect(shape, &Paint::new().color(color));
}

// Adapted from Evil Charts, <https://github.com/legions-developer/evilcharts>, under the MIT License:
//
// Copyright (c) 2026 Gurbinder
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
```
