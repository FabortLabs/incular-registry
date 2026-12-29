# Focal point picker

Chooses the point of a picture that stays in view when it is cropped.

```sh
cargo incular add kokonutui/focal_point_picker
```

- Works with incular 0.1.6
- Also adds: pressable, theme

## Usage

```rust
use crate::ui::{
    drawing::{filling, square},
    kokonutui::focal_point_picker::FocalPointPicker, theme::hex,
};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

const SIZE: Size = Size {
    width: 320.0,
    height: 200.0,
};

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(Offset::new(0.72, 0.35)),
        |point, _| FocalPointPicker::new("Focal point", SIZE, point.clone(), sunset).into(),
    )
}

/// A sun over the sea.
fn sunset() -> Widget {
    filling((), |(), canvas, size| {
        let sky = LinearGradient::new(
            Offset::ZERO,
            Offset::new(0.0, size.height),
            GradientStops::even(&[hex(0x0031_2e81), hex(0x00f4_72b6), hex(0x00fd_ba74)]),
        );
        let all = Rect::from_origin_size(Offset::ZERO, size);
        canvas.draw_rect(all, &Paint::new().brush(sky));
        let sun = Offset::new(size.width * 0.72, size.height * 0.35);
        let light = Paint::new().color(hex(0x00fe_f3c7));
        canvas.draw_oval(square(sun, size.height * 0.13), &light);
        let sea = Rect::from_origin_size(
            Offset::new(0.0, size.height * 0.7),
            Size::new(size.width, size.height * 0.3),
        );
        canvas.draw_rect(sea, &Paint::new().color(hex(0x001e_1b4b)));
    })
}
```

## ui/kokonutui/focal_point_picker.rs

```rust
//! Chooses the point of a picture that stays in view when it is cropped.

use super::super::{pressable::Pressable, theme::Theme};
use incular::{
    prelude::*,
    widgets::{ExcludeSemantics, HitTestBehavior},
};
use std::rc::Rc;

/// A shape that the picture is cropped to.
#[derive(Clone, Debug)]
pub struct Crop {
    name: String,
    /// Its width over its height.
    ratio: f32,
}

impl Crop {
    #[must_use]
    pub fn new(name: impl Into<String>, ratio: f32) -> Self {
        Self {
            name: name.into(),
            ratio,
        }
    }
}

#[derive(Clone)]
pub struct FocalPointPicker {
    label: String,
    picture: Rc<dyn Fn() -> Widget>,
    size: Size,
    point: Signal<Offset>,
    crops: Rc<[Crop]>,
}

impl FocalPointPicker {
    /// `picture` fills the `size`. `point` is from 0 to 1 both ways, from the
    /// top left corner.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        size: Size,
        point: Signal<Offset>,
        picture: impl Fn() -> Widget + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            picture: Rc::new(picture),
            size,
            point,
            crops: Rc::new([
                Crop::new("Avatar", 1.0),
                Crop::new("Banner", 16.0 / 9.0),
                Crop::new("Story", 9.0 / 16.0),
            ]),
        }
    }

    /// The crops that are shown below.
    #[must_use]
    pub fn crops(mut self, crops: impl IntoIterator<Item = Crop>) -> Self {
        self.crops = crops.into_iter().collect();
        self
    }

    fn set(&self, x: f32, y: f32) {
        self.point
            .set(Offset::new(x.clamp(0.0, 1.0), y.clamp(0.0, 1.0)));
    }

    fn crop(&self, crop: &Crop, theme: &Theme) -> Widget {
        const HEIGHT: f32 = 84.0;
        let point = self.point.get();
        let width = HEIGHT * crop.ratio;
        // As large as it must be to cover the crop.
        let scale = (width / self.size.width).max(HEIGHT / self.size.height);
        let (wide, high) = (self.size.width * scale, self.size.height * scale);
        let shift = |point: f32, all: f32, room: f32| {
            room.mul_add(0.5, -point * all).clamp(room - all, 0.0)
        };
        let picture = SizedBox::new()
            .width(wide)
            .height(high)
            .child((self.picture)());
        let picture = Positioned::new(picture)
            .left(shift(point.x, wide, width))
            .top(shift(point.y, high, HEIGHT));
        let picture = SizedBox::new()
            .width(width)
            .height(HEIGHT)
            .child(ClipRRect::new(6.0, Stack::new([picture])));
        let name = Text::new(crop.name.clone()).style(Theme::small(theme.muted_foreground));
        Column::new([Widget::from(picture), name.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(6.0)
            .into()
    }

    fn picker(&self, focus: &FocusNode) -> Widget {
        const PIN: f32 = 28.0;
        let point = self.point.get();
        let keys = self.clone();
        let percent = |share: f32| format!("{:.0}%", share * 100.0);
        let value = format!("{} across, {} down", percent(point.x), percent(point.y));
        let pin = Pressable::new(self.label.clone(), |_, _| {
            Container::new()
                .width(PIN)
                .height(PIN)
                .alignment(Alignment::CENTER)
                .decoration(
                    BoxDecoration::new()
                        .color(Color::rgba(255, 255, 255, 70))
                        .border(Border::new(2.5, Color::WHITE))
                        .border_radius(BorderRadius::circular(PIN / 2.0))
                        .box_shadow(Theme::elevation()),
                )
                .child(
                    Container::new().width(6.0).height(6.0).decoration(
                        BoxDecoration::new()
                            .color(Color::WHITE)
                            .border_radius(BorderRadius::circular(3.0)),
                    ),
                )
                .into()
        })
        .radius(PIN / 2.0)
        .focus_node(focus.clone())
        .semantics(move |semantics| semantics.role(SemanticRole::Slider).value(value.clone()))
        .on_key(move |event| {
            const STEP: f32 = 0.05;
            let (x, y) = match event.code {
                Code::ArrowLeft => (-STEP, 0.0),
                Code::ArrowRight => (STEP, 0.0),
                Code::ArrowUp => (0.0, -STEP),
                Code::ArrowDown => (0.0, STEP),
                _ => return false,
            };
            let at = keys.point.get_untracked();
            keys.set(at.x + x, at.y + y);
            true
        });
        let (width, height) = (self.size.width, self.size.height);
        let pin = Positioned::new(pin)
            .left(point.x.mul_add(width, -PIN / 2.0))
            .top(point.y.mul_add(height, -PIN / 2.0));
        let picture = Positioned::fill(ClipRRect::new(8.0, (self.picture)()));
        let (press, drag, pressed) = (self.clone(), self.clone(), focus.clone());
        let area = SizedBox::new()
            .width(width)
            .height(height)
            .child(Stack::new([picture, pin]));
        GestureDetector::new(area)
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true)
            .on_pan_down(move |event| {
                pressed.request_focus();
                press.set(
                    event.local_position.x / width,
                    event.local_position.y / height,
                );
            })
            .on_pan_update(move |event| {
                drag.set(
                    event.local_position.x / width,
                    event.local_position.y / height,
                );
            })
            .into()
    }

    fn build(&self, focus: &FocusNode, theme: &Theme) -> Widget {
        let crops = self.crops.iter().map(|crop| self.crop(crop, theme));
        let crops = Row::new(crops)
            .main_axis_size(MainAxisSize::Min)
            .spacing(16.0);
        Column::new([self.picker(focus), ExcludeSemantics::new(crops).into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(16.0)
            .into()
    }
}

impl From<FocalPointPicker> for Widget {
    fn from(value: FocalPointPicker) -> Self {
        Self::with_mounted_value(FocusNode::new, move |focus, context| {
            value.build(focus, &Theme::of(context))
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
