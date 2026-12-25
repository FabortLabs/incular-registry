# Cropper

Picks a part of a picture: drag it under the frame and zoom.

```sh
cargo incular add diceui/cropper
```

- Works with incular 0.1.6
- Also adds: drawing, pressable, slider

## Usage

```rust
use crate::ui::{
    diceui::cropper::{Crop, Cropper},
    drawing::filling, theme::hex,
};
use incular::prelude::*;

/// Stands in for a photo, twice as wide as high: the app uses `Image::asset`
/// or `Image::network`.
fn photo() -> Widget {
    fn draw(colors: &[u32; 3], canvas: &mut Canvas, size: Size) {
        let band = |top: f32, bottom: f32| {
            Rect::from_origin_size(
                Offset::new(0.0, size.height * top),
                Size::new(size.width, size.height * (bottom - top)),
            )
        };
        let paint = |color| Paint::new().color(hex(color));
        canvas.draw_rect(band(0.0, 0.65), &paint(colors[0]));
        canvas.draw_rect(band(0.6, 1.0), &paint(colors[1]));
        let at = |x: f32, y: f32| Offset::new(size.width * x, size.height * y);
        canvas.draw_circle(at(0.62, 0.3), size.height * 0.13, &paint(colors[2]));
        canvas.draw_circle(at(0.3, 0.95), size.height * 0.45, &paint(0x16_a3_4a));
        canvas.draw_circle(at(0.8, 1.05), size.height * 0.5, &paint(0x16_65_34));
    }
    filling([0x7d_d3_fc, 0x4a_de_80, 0xfd_e0_47], draw)
}

fn cropper(label: &str) -> Cropper {
    Cropper::new(label, photo(), 2.0, Signal::new(Crop::default()))
}

fn sized(cropper: Cropper) -> Widget {
    SizedBox::new().width(360.0).child(cropper).into()
}

pub fn preview() -> Widget {
    sized(cropper("Part of the photo"))
}
```

## Examples

### A circle

```rust
use crate::ui::{
    diceui::cropper::{Crop, CropShape, Cropper},
    drawing::filling, theme::hex,
};
use incular::prelude::*;

/// Stands in for a photo, twice as wide as high: the app uses `Image::asset`
/// or `Image::network`.
fn photo() -> Widget {
    fn draw(colors: &[u32; 3], canvas: &mut Canvas, size: Size) {
        let band = |top: f32, bottom: f32| {
            Rect::from_origin_size(
                Offset::new(0.0, size.height * top),
                Size::new(size.width, size.height * (bottom - top)),
            )
        };
        let paint = |color| Paint::new().color(hex(color));
        canvas.draw_rect(band(0.0, 0.65), &paint(colors[0]));
        canvas.draw_rect(band(0.6, 1.0), &paint(colors[1]));
        let at = |x: f32, y: f32| Offset::new(size.width * x, size.height * y);
        canvas.draw_circle(at(0.62, 0.3), size.height * 0.13, &paint(colors[2]));
        canvas.draw_circle(at(0.3, 0.95), size.height * 0.45, &paint(0x16_a3_4a));
        canvas.draw_circle(at(0.8, 1.05), size.height * 0.5, &paint(0x16_65_34));
    }
    filling([0x7d_d3_fc, 0x4a_de_80, 0xfd_e0_47], draw)
}

fn cropper(label: &str) -> Cropper {
    Cropper::new(label, photo(), 2.0, Signal::new(Crop::default()))
}

fn sized(cropper: Cropper) -> Widget {
    SizedBox::new().width(360.0).child(cropper).into()
}

pub fn circle() -> Widget {
    sized(cropper("Your picture").shape(CropShape::Circle))
}
```

### A wide frame

The text says which part of the picture is in the frame.

```rust
use crate::ui::{
    diceui::cropper::{Crop, Cropper},
    drawing::filling, theme::hex,
};
use incular::prelude::*;

/// Stands in for a photo, twice as wide as high: the app uses `Image::asset`
/// or `Image::network`.
fn photo() -> Widget {
    fn draw(colors: &[u32; 3], canvas: &mut Canvas, size: Size) {
        let band = |top: f32, bottom: f32| {
            Rect::from_origin_size(
                Offset::new(0.0, size.height * top),
                Size::new(size.width, size.height * (bottom - top)),
            )
        };
        let paint = |color| Paint::new().color(hex(color));
        canvas.draw_rect(band(0.0, 0.65), &paint(colors[0]));
        canvas.draw_rect(band(0.6, 1.0), &paint(colors[1]));
        let at = |x: f32, y: f32| Offset::new(size.width * x, size.height * y);
        canvas.draw_circle(at(0.62, 0.3), size.height * 0.13, &paint(colors[2]));
        canvas.draw_circle(at(0.3, 0.95), size.height * 0.45, &paint(0x16_a3_4a));
        canvas.draw_circle(at(0.8, 1.05), size.height * 0.5, &paint(0x16_65_34));
    }
    filling([0x7d_d3_fc, 0x4a_de_80, 0xfd_e0_47], draw)
}

fn cropper(label: &str) -> Cropper {
    Cropper::new(label, photo(), 2.0, Signal::new(Crop::default()))
}

fn sized(cropper: Cropper) -> Widget {
    SizedBox::new().width(360.0).child(cropper).into()
}

pub fn wide() -> Widget {
    let cropper = cropper("Banner").aspect(16.0 / 9.0).height(220.0);
    let part = cropper.clone();
    let text = Builder::new(move |_| {
        let area = part.area();
        let percent = |part: f32| format!("{:.0} %", part * 100.0);
        Text::new(format!(
            "Left {}, top {}, width {}, height {}",
            percent(area.left),
            percent(area.top),
            percent(area.width),
            percent(area.height),
        ))
        .into()
    });
    Column::new([sized(cropper), text.into()])
        .main_axis_size(MainAxisSize::Min)
        .spacing(12.0)
        .into()
}
```

## ui/diceui/cropper.rs

```rust
//! Picks a part of a picture: drag it under the frame and zoom.

use super::super::{
    drawing::{fade, filling, stroke},
    pressable::Pressable,
    slider::Slider,
};
use incular::{
    prelude::*,
    widgets::{ExcludeSemantics, HitTestBehavior, OverflowBox, PointerSignalResolver},
};
use std::sync::Arc;

/// The part of the picture that is in the frame, where 1 is the whole width
/// or height of the picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CropArea {
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
}

/// Where the middle of the frame is in the picture, and how near.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crop {
    x: f32,
    y: f32,
    zoom: f32,
}

impl Default for Crop {
    /// The middle of the picture, as much of it as goes into the frame.
    fn default() -> Self {
        Self {
            x: 0.5,
            y: 0.5,
            zoom: 1.0,
        }
    }
}

/// The shape of the frame.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CropShape {
    #[default]
    Rectangle,
    Circle,
}

/// Arrow keys move the picture, and plus and minus zoom.
#[derive(Clone)]
pub struct Cropper {
    label: String,
    picture: Widget,
    picture_aspect: f32,
    crop: Signal<Crop>,
    aspect: f32,
    shape: CropShape,
    height: f32,
    most: f32,
}

impl Cropper {
    /// `picture` fills what it gets, which is `picture_aspect` as wide as it is
    /// high.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        picture: impl Into<Widget>,
        picture_aspect: f32,
        crop: Signal<Crop>,
    ) -> Self {
        Self {
            label: label.into(),
            picture: picture.into(),
            picture_aspect: picture_aspect.max(0.01),
            crop,
            aspect: 1.0,
            shape: CropShape::default(),
            height: 260.0,
            most: 4.0,
        }
    }

    /// How much wider the frame is than high.
    #[must_use]
    pub fn aspect(mut self, aspect: f32) -> Self {
        self.aspect = aspect.max(0.01);
        self
    }

    #[must_use]
    pub fn shape(mut self, shape: CropShape) -> Self {
        self.shape = shape;
        self
    }

    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// How near it zooms at most.
    #[must_use]
    pub fn most(mut self, zoom: f32) -> Self {
        self.most = zoom.max(1.0);
        self
    }

    /// The part of the picture that is in the frame now.
    #[must_use]
    pub fn area(&self) -> CropArea {
        let crop = self.crop.get();
        // The frame touches the sides of the picture that are nearest.
        let whole = Size::new(
            (self.aspect / self.picture_aspect).min(1.0),
            (self.picture_aspect / self.aspect).min(1.0),
        );
        let (width, height) = (whole.width / crop.zoom, whole.height / crop.zoom);
        CropArea {
            left: crop.x - width / 2.0,
            top: crop.y - height / 2.0,
            width,
            height,
        }
    }

    /// Moves and zooms without leaving the picture.
    fn set(&self, crop: Crop) {
        let zoom = crop.zoom.clamp(1.0, self.most);
        self.crop.set(Crop { zoom, ..crop });
        let area = self.area();
        let within = |at: f32, length: f32| at.clamp(length / 2.0, 1.0 - length / 2.0);
        self.crop.set(Crop {
            x: within(crop.x, area.width),
            y: within(crop.y, area.height),
            zoom,
        });
    }

    /// Moves the picture by `by` points in the window.
    fn pan(&self, by: Offset, picture: Size) {
        let crop = self.crop.get_untracked();
        self.set(Crop {
            x: crop.x - by.x / picture.width,
            y: crop.y - by.y / picture.height,
            ..crop
        });
    }

    fn zoom(&self, by: f32) {
        let crop = self.crop.get_untracked();
        self.set(Crop {
            zoom: crop.zoom * by,
            ..crop
        });
    }

    fn key(&self, code: Code) -> bool {
        const STEP: f32 = 0.02;
        const ZOOM: f32 = 1.1;
        let crop = self.crop.get_untracked();
        let moved = |x: f32, y: f32| {
            self.set(Crop {
                x: crop.x + x,
                y: crop.y + y,
                ..crop
            });
        };
        match code {
            Code::ArrowLeft => moved(-STEP, 0.0),
            Code::ArrowRight => moved(STEP, 0.0),
            Code::ArrowUp => moved(0.0, -STEP),
            Code::ArrowDown => moved(0.0, STEP),
            Code::Equal | Code::NumpadAdd => self.zoom(ZOOM),
            Code::Minus | Code::NumpadSubtract => self.zoom(1.0 / ZOOM),
            _ => return false,
        }
        true
    }

    fn view(&self, width: f32) -> Widget {
        let space = Size::new(width, self.height);
        let room = Size::new((width - 32.0).max(1.0), (self.height - 32.0).max(1.0));
        let wide = room.width.min(room.height * self.aspect);
        let frame = Size::new(wide, wide / self.aspect);
        let area = self.area();
        let picture = Size::new(frame.width / area.width, frame.height / area.height);
        // From the corner of the space to that of the picture.
        let corner = Offset::new(
            area.left
                .mul_add(-picture.width, (width - frame.width) / 2.0),
            area.top
                .mul_add(-picture.height, (self.height - frame.height) / 2.0),
        );
        let shown = OverflowBox::new(self.picture.clone())
            .alignment(Alignment::TOP_LEFT)
            .min_width(picture.width)
            .max_width(picture.width)
            .min_height(picture.height)
            .max_height(picture.height);
        let shown = ExcludeSemantics::new(Transform::translation(corner, shown));
        let shape = self.shape;
        let keys = self.clone();
        let value = format!("{:.1} times", self.crop.get().zoom);
        let content = Pressable::new(self.label.clone(), move |theme, _| {
            let shade = Shade {
                frame,
                shape,
                line: Color::WHITE,
            };
            let layers = [shown.clone().into(), filling(shade, draw)];
            let layers = layers.map(|layer: Widget| Positioned::fill(layer).into());
            let layers = Stack::new(layers.into_iter().collect::<Vec<Widget>>());
            let ground = Container::new().color(theme.muted).child(layers);
            ClipRRect::new(BorderRadius::circular(theme.radius), ground).into()
        })
        .on_key(move |event| keys.key(event.code))
        .semantics(move |semantics| semantics.role(SemanticRole::Image).value(value.clone()));
        let (drag, wheel) = (self.clone(), self.clone());
        let content = GestureDetector::new(content)
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true)
            .on_pan_update(move |update| drag.pan(update.delta, picture));
        let content = Listener::new(content).on_pointer_signal(move |event| {
            let own = wheel.clone();
            // The page does not scroll with it.
            PointerSignalResolver::register(&event, move |event| {
                own.zoom((-event.local_scroll_delta.y / 400.0).exp());
            });
        });
        SizedBox::new()
            .width(space.width)
            .height(space.height)
            .child(content)
            .into()
    }

    fn slider(&self) -> Widget {
        let zoom = Signal::new(f64::from(self.crop.get().zoom));
        let (own, most) = (self.clone(), self.most);
        Slider::new("Zoom", zoom)
            .scale(1.0, most.into(), 0.05)
            .on_change(move |zoom| {
                #[expect(clippy::cast_possible_truncation, reason = "a zoom needs no more")]
                let zoom = zoom as f32;
                let crop = own.crop.get_untracked();
                own.set(Crop { zoom, ..crop });
            })
            .into()
    }
}

#[derive(PartialEq)]
struct Shade {
    frame: Size,
    shape: CropShape,
    line: Color,
}

fn draw(shade: &Shade, canvas: &mut Canvas, size: Size) {
    let frame = shade.frame;
    let corner = Offset::new(
        (size.width - frame.width) / 2.0,
        (size.height - frame.height) / 2.0,
    );
    let frame = Rect::from_origin_size(corner, frame);
    let line = stroke(shade.line, 1.5);
    let mut around = Path::builder();
    around.add_rect(Rect::from_origin_size(Offset::ZERO, size));
    match shade.shape {
        CropShape::Rectangle => {
            around.add_rect(frame);
            canvas.draw_rect(frame, &line);
            let thin = stroke(fade(shade.line, 0.4), 1.0);
            for part in [1.0, 2.0] {
                let x = (frame.size.width / 3.0).mul_add(part, corner.x);
                let y = (frame.size.height / 3.0).mul_add(part, corner.y);
                let (right, bottom) = (corner.x + frame.size.width, corner.y + frame.size.height);
                canvas.draw_line(Offset::new(x, corner.y), Offset::new(x, bottom), &thin);
                canvas.draw_line(Offset::new(corner.x, y), Offset::new(right, y), &thin);
            }
        }
        CropShape::Circle => {
            around.add_oval(frame);
            canvas.draw_oval(frame, &line);
        }
    }
    let dark = Paint::new().color(fade(Color::BLACK, 0.55));
    canvas.draw_path(Arc::new(around.build()), &dark, FillRule::EvenOdd);
}

impl From<Cropper> for Widget {
    fn from(value: Cropper) -> Self {
        let zoom = value.clone();
        let view = LayoutBuilder::new(move |_, constraints| {
            let (value, width) = (value.clone(), constraints.max_width());
            Builder::new(move |_| value.view(width)).into()
        });
        Column::new([
            Self::from(view),
            Builder::new(move |_| zoom.slider()).into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(12.0)
        .into()
    }
}

// Adapted from Dice UI, <https://github.com/sadmann7/diceui>, under the MIT License:
//
// Copyright (c) 2024 Sadman Sakib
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
