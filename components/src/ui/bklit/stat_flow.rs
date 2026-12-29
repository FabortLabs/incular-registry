//! A large number over its line. Point at the line to read what the number was
//! there.

use super::super::{
    drawing::{fade, filling, stroke},
    evilcharts::chart::{Scale, color, float, number},
    ncdai::metrics::change_mark,
    pointer::following,
    theme::Theme,
};
use incular::{
    painting::{GradientStop, GradientStops, LinearGradient},
    prelude::*,
    widgets::ExcludeSemantics,
};
use std::{rc::Rc, sync::Arc};

/// It shows the last value until the pointer comes.
#[derive(Clone, Debug)]
pub struct StatFlow {
    title: String,
    values: Rc<[(String, f32)]>,
    unit: String,
    height: f32,
    washed: bool,
    change: Option<f32>,
}

impl StatFlow {
    /// Each value has the name of its time.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        values: impl IntoIterator<Item = (impl Into<String>, f32)>,
    ) -> Self {
        let values = values.into_iter();
        Self {
            title: title.into(),
            values: values.map(|(name, value)| (name.into(), value)).collect(),
            unit: String::new(),
            height: 72.0,
            washed: true,
            change: None,
        }
    }

    /// Goes before the numbers, such as `€`.
    #[must_use]
    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = unit.into();
        self
    }

    /// The height of the line.
    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Only the line, without the wash of colour under it.
    #[must_use]
    pub const fn plain(mut self) -> Self {
        self.washed = false;
        self
    }

    /// How many percent more or, below zero, less it is than in the period
    /// before. Goes across from the title.
    #[must_use]
    pub const fn change(mut self, percent: f32) -> Self {
        self.change = Some(percent);
        self
    }

    /// The value at `index` and how it differs from the one before.
    fn text(&self, index: usize) -> (String, String) {
        let Some((name, value)) = self.values.get(index) else {
            return (String::new(), String::new());
        };
        let before = index
            .checked_sub(1)
            .and_then(|before| self.values.get(before));
        let change = before
            .filter(|(_, before)| *before > 0.0)
            .map(|(_, before)| {
                let percent = (value - before) / before * 100.0;
                format!(" · {percent:+.1}%")
            });
        let value = format!("{}{}", self.unit, number(*value));
        (value, format!("{name}{}", change.unwrap_or_default()))
    }

    fn build(&self, theme: Theme, width: f32) -> Widget {
        let own = self.clone();
        let step = width / float(self.values.len().max(2) - 1);
        // The pointer is followed over all of it, so the line under it counts.
        following(move |at| {
            let last = own.values.len().saturating_sub(1);
            let near = |x: f32| {
                let near = (0..own.values.len()).rfind(|index| (float(*index) - 0.5) * step <= x);
                near.unwrap_or_default()
            };
            let hovered = at.map(|at| near(at.x));
            let (value, name) = own.text(hovered.unwrap_or(last));
            let line = Scene {
                values: own.values.iter().map(|(_, value)| *value).collect(),
                hovered,
                washed: own.washed,
                mark: color(&theme, 0),
                surface: theme.card,
            };
            let title = Text::new(own.title.clone())
                .style(Theme::text(theme.muted_foreground))
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis);
            let change = own.change.map(|percent| change_mark(percent, &theme));
            let title = std::iter::once(Expanded::new(title).into()).chain(change);
            let texts = Column::new([
                Widget::from(Row::new(title).spacing(8.0)),
                Text::new(value)
                    .style(Theme::title(theme.foreground).font_size(28.0))
                    .into(),
                Text::new(name)
                    .style(Theme::small(theme.muted_foreground))
                    .into(),
            ])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(6.0);
            let line = SizedBox::new()
                .height(own.height)
                .child(filling(line, draw));
            let texts = Padding::new(EdgeInsets::only(16.0, 16.0, 16.0, 8.0), texts);
            Column::new([Widget::from(texts), line.into()])
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .into()
        })
    }
}

#[derive(PartialEq)]
struct Scene {
    values: Vec<f32>,
    hovered: Option<usize>,
    washed: bool,
    mark: Color,
    surface: Color,
}

fn draw(scene: &Scene, canvas: &mut Canvas, size: Size) {
    /// The room for the dot over and under the line.
    const EDGE: f32 = 8.0;
    let scale = Scale::fitting(scene.values.iter().copied());
    let step = size.width / float(scene.values.len().max(2) - 1);
    let values = scene.values.iter().enumerate();
    let points: Vec<Offset> = values
        .map(|(index, value)| {
            let y = (1.0 - scale.share(*value)).mul_add(2.0_f32.mul_add(-EDGE, size.height), EDGE);
            Offset::new(float(index) * step, y)
        })
        .collect();
    let Some(first) = points.first() else { return };
    let line = || {
        let mut line = Path::builder();
        line.move_to(*first);
        for pair in points.windows(2) {
            let [from, to] = pair else { continue };
            let middle = f32::midpoint(from.x, to.x);
            line.cubic_to(Offset::new(middle, from.y), Offset::new(middle, to.y), *to);
        }
        line
    };
    if scene.washed {
        let mut area = line();
        area.line_to(Offset::new(size.width, size.height))
            .line_to(Offset::new(0.0, size.height))
            .close();
        let stop = |offset, light| GradientStop {
            offset,
            color: fade(scene.mark, light),
        };
        let stops = GradientStops::new(vec![stop(0.0, 0.3), stop(1.0, 0.0)]);
        let wash = LinearGradient::new(Offset::ZERO, Offset::new(0.0, size.height), stops);
        canvas.draw_path(
            Arc::new(area.build()),
            &Paint::new().brush(wash),
            FillRule::NonZero,
        );
    }
    let path = Arc::new(line().build());
    canvas.draw_path(path, &stroke(scene.mark, 2.0), FillRule::NonZero);
    if let Some(point) = scene.hovered.and_then(|index| points.get(index)) {
        let cross = stroke(fade(scene.mark, 0.5), 1.0);
        canvas.draw_line(
            Offset::new(point.x, 0.0),
            Offset::new(point.x, size.height),
            &cross,
        );
        canvas.draw_circle(*point, 6.0, &Paint::new().color(scene.surface));
        canvas.draw_circle(*point, 4.0, &Paint::new().color(scene.mark));
    }
}

impl From<StatFlow> for Widget {
    fn from(value: StatFlow) -> Self {
        Builder::new(move |context| {
            let theme = Theme::of(context);
            let values = value.values.iter();
            let spoken =
                values.map(|(name, amount)| format!("{name}: {}{}", value.unit, number(*amount)));
            let mut spoken = spoken.collect::<Vec<_>>().join("; ");
            if let Some(change) = value.change {
                spoken = format!("{spoken}. {change:+}% compared to the period before");
            }
            let (title, radius) = (value.title.clone(), theme.radius);
            let value = value.clone();
            let card = LayoutBuilder::new(move |_, constraints| {
                value.build(theme, constraints.max_width())
            });
            let card = Container::new()
                .decoration(
                    BoxDecoration::new()
                        .color(theme.card)
                        .border_radius(BorderRadius::circular(radius)),
                )
                .foreground_decoration(
                    BoxDecoration::new()
                        .border(Border::new(1.0, theme.border))
                        .border_radius(BorderRadius::circular(radius)),
                )
                .child(ClipRRect::new(BorderRadius::circular(radius), card));
            Semantics::new(ExcludeSemantics::new(card))
                .role(SemanticRole::Image)
                .label(title)
                .value(spoken)
                .into()
        })
        .into()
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
