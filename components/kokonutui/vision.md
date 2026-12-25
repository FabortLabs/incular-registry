# Vision

A photo with outlines around what was found in it.

```sh
cargo incular add kokonutui/vision
```

- Works with incular 0.1.6
- Also adds: drawing, letters, pointer, pressable, theme

## Usage

```rust
use crate::ui::{
    drawing::{filling, square},
    kokonutui::vision::{Found, Vision},
    theme::hex,
};
use incular::{prelude::*, rendering::FillRule};
use std::sync::Arc;

pub fn preview() -> Widget {
    let found = [
        Found::new("Boat", [0.12, 0.38, 0.3, 0.42], 97),
        Found::new("Lighthouse", [0.7, 0.14, 0.14, 0.54], 94),
        Found::new("Sun", [0.46, 0.1, 0.13, 0.2], 88),
    ];
    Vision::new(harbour(), Size::new(380.0, 250.0), found).into()
}

/// A picture of a boat, a lighthouse and the sun.
fn harbour() -> Widget {
    filling((), |(), canvas, size| {
        let paint = |color| Paint::new().color(hex(color));
        canvas.draw_rect(
            Rect::from_origin_size(Offset::ZERO, size),
            &paint(0x00fd_ba74),
        );
        let place = |x: f32, y: f32| Offset::new(x * size.width, y * size.height);
        canvas.draw_oval(square(place(0.525, 0.2), 20.0), &paint(0x00ff_f7ed));
        let sea = Size::new(size.width, size.height * 0.36);
        canvas.draw_rect(
            Rect::from_origin_size(place(0.0, 0.64), sea),
            &paint(0x000f_766e),
        );
        let mut shape = |points: &[(f32, f32)], color: u32| {
            let points: Vec<Offset> = points.iter().map(|(x, y)| place(*x, *y)).collect();
            let mut path = Path::builder();
            path.add_polygon(&points, true);
            canvas.draw_path(Arc::new(path.build()), &paint(color), FillRule::NonZero);
        };
        shape(
            &[(0.14, 0.7), (0.4, 0.7), (0.35, 0.78), (0.18, 0.78)],
            0x007f_1d1d,
        );
        shape(&[(0.26, 0.4), (0.26, 0.67), (0.15, 0.67)], 0x00ff_fbeb);
        shape(&[(0.28, 0.45), (0.38, 0.67), (0.28, 0.67)], 0x00fe_f3c7);
        shape(
            &[(0.6, 0.64), (0.7, 0.58), (0.9, 0.58), (1.0, 0.64)],
            0x0044_403c,
        );
        shape(
            &[(0.745, 0.26), (0.795, 0.26), (0.82, 0.6), (0.72, 0.6)],
            0x00fa_fafa,
        );
        shape(
            &[(0.737, 0.36), (0.803, 0.36), (0.81, 0.46), (0.73, 0.46)],
            0x00dc_2626,
        );
        shape(&[(0.735, 0.26), (0.77, 0.17), (0.805, 0.26)], 0x00dc_2626);
    })
}
```

## ui/kokonutui/vision.rs

```rust
//! A photo with outlines around what was found in it.

use super::super::{
    drawing::{filling, readable, stroke},
    letters::position,
    pointer::Shown,
    pressable::Pressable,
    theme::{Theme, hex},
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::rc::Rc;

/// Something in the photo.
#[derive(Clone, Debug)]
pub struct Found {
    name: String,
    /// As shares of the width and the height of the photo.
    place: Rect,
    percent: u8,
}

impl Found {
    /// `left`, `top`, `width` and `height` are shares of the photo, from 0 to
    /// 1, and `percent` is how certain it is.
    #[must_use]
    pub fn new(name: impl Into<String>, place: [f32; 4], percent: u8) -> Self {
        let [left, top, width, height] = place;
        Self {
            name: name.into(),
            place: Rect::from_origin_size(Offset::new(left, top), Size::new(width, height)),
            percent,
        }
    }
}

/// Point at a name or an outline to see which belong together.
#[derive(Clone)]
pub struct Vision {
    photo: Widget,
    size: Size,
    found: Rc<[Found]>,
}

const COLORS: [Color; 5] = [
    hex(0x00fb_bf24),
    hex(0x0034_d399),
    hex(0x0060_a5fa),
    hex(0x00f4_72b6),
    hex(0x00c0_84fc),
];

impl Vision {
    #[must_use]
    pub fn new(
        photo: impl Into<Widget>,
        size: Size,
        found: impl IntoIterator<Item = Found>,
    ) -> Self {
        Self {
            photo: photo.into(),
            size,
            found: found.into_iter().collect(),
        }
    }

    fn outline(&self, index: usize, at: &Shown) -> Widget {
        let found = &self.found[index];
        let color = COLORS[index % COLORS.len()];
        let on = at.get();
        let light = if on.is_some_and(|on| on != index) {
            0.25
        } else {
            1.0
        };
        let corners = filling(Corners { color }, draw);
        let mut layers: Vec<Widget> = vec![Positioned::fill(corners).into()];
        if on == Some(index) {
            let label = Text::new(format!("{} {}%", found.name, found.percent))
                .style(Theme::small(readable(color)))
                .max_lines(Some(1));
            let label = Container::new()
                .padding(EdgeInsets::symmetric(6.0, 2.0))
                .color(color)
                .child(ExcludeSemantics::new(label));
            layers.push(Positioned::new(label).left(0.0).top(0.0).into());
        }
        let outline = Opacity::new(light, Stack::new(layers));
        let outline = at.watch(index, outline);
        Positioned::new(outline)
            .left(found.place.origin.x * self.size.width)
            .top(found.place.origin.y * self.size.height)
            .width(found.place.size.width * self.size.width)
            .height(found.place.size.height * self.size.height)
            .into()
    }

    fn name(&self, index: usize, at: &Shown) -> Widget {
        let found = self.found[index].clone();
        let color = COLORS[index % COLORS.len()];
        let on = at.get() == Some(index);
        let press = at.clone();
        let name = Pressable::new(found.name.clone(), move |theme, state| {
            let dot = Container::new().width(8.0).height(8.0).decoration(
                BoxDecoration::new()
                    .color(color)
                    .border_radius(BorderRadius::circular(4.0)),
            );
            let name = Text::new(found.name.clone()).style(Theme::small(theme.foreground));
            let row = Row::new([Widget::from(dot), name.into()])
                .main_axis_size(MainAxisSize::Min)
                .spacing(6.0);
            let fill = if on || state.hovered {
                theme.accent
            } else {
                theme.background
            };
            let name = Container::new()
                .padding(EdgeInsets::symmetric(10.0, 5.0))
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border(Border::new(1.0, theme.border))
                        .border_radius(BorderRadius::circular(14.0)),
                )
                .child(row);
            ExcludeSemantics::new(name).into()
        })
        .radius(14.0)
        .semantics(move |semantics| semantics.toggled(on))
        .on_press(move || {
            press.press(index);
        });
        at.watch(index, name)
    }

    fn build(&self, at: &Shown, theme: &Theme) -> Widget {
        // Small ones over large ones, which would cover them.
        let mut order: Vec<usize> = (0..self.found.len()).collect();
        let area = |index: &usize| {
            let size = self.found[*index].place.size;
            size.width * size.height
        };
        order.sort_by(|one, two| area(two).total_cmp(&area(one)));
        let outlines = order.into_iter().map(|index| self.outline(index, at));
        let photo = Widget::from(Positioned::fill(self.photo.clone()));
        let photo = Stack::new(std::iter::once(photo).chain(outlines));
        let photo = SizedBox::new()
            .width(self.size.width)
            .height(self.size.height)
            .child(ClipRRect::new(BorderRadius::circular(theme.radius), photo));
        let names = (0..self.found.len()).map(|index| self.name(index, at));
        let names = Wrap::new(names).spacing(6.0).run_spacing(6.0);
        let sure = self.found.iter().map(|found| f32::from(found.percent));
        let mean = sure.sum::<f32>() / position(self.found.len()).max(1.0);
        let said = match self.found.len() {
            0 => "Nothing was found".to_owned(),
            1 => format!("1 thing, {mean:.0}% certain"),
            count => format!("{count} things, {mean:.0}% certain on average"),
        };
        let said = Text::new(said).style(Theme::small(theme.muted_foreground));
        let content = Column::new([Widget::from(photo), names.into(), said.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(12.0);
        SizedBox::new().width(self.size.width).child(content).into()
    }
}

#[derive(PartialEq)]
struct Corners {
    color: Color,
}

fn draw(corners: &Corners, canvas: &mut Canvas, size: Size) {
    let long = (size.width.min(size.height) * 0.25).min(18.0);
    let paint = stroke(corners.color, 2.5);
    for (x, along) in [(1.5, 1.0), (size.width - 1.5, -1.0)] {
        for (y, down) in [(1.5, 1.0), (size.height - 1.5, -1.0)] {
            let corner = Offset::new(x, y);
            canvas.draw_line(corner, Offset::new(long.mul_add(along, x), y), &paint);
            canvas.draw_line(corner, Offset::new(x, long.mul_add(down, y)), &paint);
        }
    }
}

impl From<Vision> for Widget {
    fn from(value: Vision) -> Self {
        Self::with_mounted_value(Shown::default, move |at, context| {
            value.build(at, &Theme::of(context))
        })
    }
}

// Adapted from Kokonut UI, <https://github.com/kokonut-labs/kokonutui>, under the MIT License:
//
// Copyright (c) 2025 kokonutUI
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
