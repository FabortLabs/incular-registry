# Wipe

Shows something new through a growing opening in what was there.

```sh
cargo incular add smoothui/wipe
```

- Works with incular 0.1.6
- Also adds: drawing, letters

## Usage

```rust
use crate::ui::{
    button::Button, smoothui::wipe::{Opening, Wipe},
    theme::{Theme, hex},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    show(Opening::Circle)
}

fn show(opening: Opening) -> Widget {
    let place = Signal::new(0);
    Builder::new(move |_| {
        let scenes = [
            ("Harbour", 0x0e_74_90),
            ("Forest", 0x14_53_2d),
            ("Desert", 0xb4_53_09),
        ];
        let now = place.get();
        let (name, color) = scenes[now % scenes.len()];
        let title = Text::new(name).style(
            Theme::label(Color::WHITE)
                .font_size(28.0)
                .line_height(Some(1.2)),
        );
        let scene = Container::new().color(hex(color)).child(Center::new(title));
        let next = place.clone();
        let next = Button::new("Next").on_press(move || {
            next.set((now + 1) % scenes.len());
        });
        let stage = SizedBox::new()
            .width(360.0)
            .height(200.0)
            .child(ClipRRect::new(12.0, Wipe::new(now, scene).opening(opening)));
        Column::new([Widget::from(stage), next.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(16.0)
            .into()
    })
    .into()
}
```

## Examples

### Blinds

```rust
use crate::ui::{
    button::Button, smoothui::wipe::{Opening, Wipe},
    theme::{Theme, hex},
};
use incular::prelude::*;

pub fn blinds() -> Widget {
    show(Opening::Blinds(9))
}

fn show(opening: Opening) -> Widget {
    let place = Signal::new(0);
    Builder::new(move |_| {
        let scenes = [
            ("Harbour", 0x0e_74_90),
            ("Forest", 0x14_53_2d),
            ("Desert", 0xb4_53_09),
        ];
        let now = place.get();
        let (name, color) = scenes[now % scenes.len()];
        let title = Text::new(name).style(
            Theme::label(Color::WHITE)
                .font_size(28.0)
                .line_height(Some(1.2)),
        );
        let scene = Container::new().color(hex(color)).child(Center::new(title));
        let next = place.clone();
        let next = Button::new("Next").on_press(move || {
            next.set((now + 1) % scenes.len());
        });
        let stage = SizedBox::new()
            .width(360.0)
            .height(200.0)
            .child(ClipRRect::new(12.0, Wipe::new(now, scene).opening(opening)));
        Column::new([Widget::from(stage), next.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(16.0)
            .into()
    })
    .into()
}
```

### Slant

```rust
use crate::ui::{
    button::Button, smoothui::wipe::{Opening, Wipe},
    theme::{Theme, hex},
};
use incular::prelude::*;

pub fn slant() -> Widget {
    show(Opening::Slant)
}

fn show(opening: Opening) -> Widget {
    let place = Signal::new(0);
    Builder::new(move |_| {
        let scenes = [
            ("Harbour", 0x0e_74_90),
            ("Forest", 0x14_53_2d),
            ("Desert", 0xb4_53_09),
        ];
        let now = place.get();
        let (name, color) = scenes[now % scenes.len()];
        let title = Text::new(name).style(
            Theme::label(Color::WHITE)
                .font_size(28.0)
                .line_height(Some(1.2)),
        );
        let scene = Container::new().color(hex(color)).child(Center::new(title));
        let next = place.clone();
        let next = Button::new("Next").on_press(move || {
            next.set((now + 1) % scenes.len());
        });
        let stage = SizedBox::new()
            .width(360.0)
            .height(200.0)
            .child(ClipRRect::new(12.0, Wipe::new(now, scene).opening(opening)));
        Column::new([Widget::from(stage), next.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(16.0)
            .into()
    })
    .into()
}
```

### Squares

```rust
use crate::ui::{
    button::Button, smoothui::wipe::{Opening, Wipe},
    theme::{Theme, hex},
};
use incular::prelude::*;

pub fn squares() -> Widget {
    show(Opening::Squares)
}

fn show(opening: Opening) -> Widget {
    let place = Signal::new(0);
    Builder::new(move |_| {
        let scenes = [
            ("Harbour", 0x0e_74_90),
            ("Forest", 0x14_53_2d),
            ("Desert", 0xb4_53_09),
        ];
        let now = place.get();
        let (name, color) = scenes[now % scenes.len()];
        let title = Text::new(name).style(
            Theme::label(Color::WHITE)
                .font_size(28.0)
                .line_height(Some(1.2)),
        );
        let scene = Container::new().color(hex(color)).child(Center::new(title));
        let next = place.clone();
        let next = Button::new("Next").on_press(move || {
            next.set((now + 1) % scenes.len());
        });
        let stage = SizedBox::new()
            .width(360.0)
            .height(200.0)
            .child(ClipRRect::new(12.0, Wipe::new(now, scene).opening(opening)));
        Column::new([Widget::from(stage), next.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(16.0)
            .into()
    })
    .into()
}
```

## ui/smoothui/wipe.rs

```rust
//! Shows something new through a growing opening in what was there.

use super::super::{drawing::scatter, letters::run};
use incular::{
    prelude::*,
    rendering::PathBuilder,
    widgets::{
        ClipPath, ClipShape, CustomClipper, ExcludeSemantics, IgnorePointer, KeyedSubtree, ValueKey,
    },
};
use std::{cell::RefCell, f32::consts::TAU, rc::Rc, time::Duration};

/// The shape of the opening.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Opening {
    /// A circle from the middle.
    #[default]
    Circle,
    /// This many upright slats.
    Blinds(u8),
    /// A slanted edge that goes from left to right.
    Slant,
    /// Squares in no order.
    Squares,
}

/// It has the size of its parent, which must be bounded.
#[derive(Clone)]
pub struct Wipe {
    key: usize,
    child: Widget,
    opening: Opening,
    duration: Duration,
}

/// Something shown, over what came before it.
#[derive(Clone)]
struct Shown {
    key: usize,
    child: Widget,
    /// What was there from the start does not open.
    opens: bool,
}

/// What is shown, after what it goes over.
type Local = Rc<RefCell<Vec<Shown>>>;

impl Wipe {
    /// A child with another `key` replaces the one before it.
    #[must_use]
    pub fn new(key: usize, child: impl Into<Widget>) -> Self {
        Self {
            key,
            child: child.into(),
            opening: Opening::default(),
            duration: Duration::from_millis(700),
        }
    }

    #[must_use]
    pub const fn opening(mut self, opening: Opening) -> Self {
        self.opening = opening;
        self
    }

    /// Defaults to 0.7 seconds.
    #[must_use]
    pub const fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration;
        self
    }

    fn layer(&self, shown: &Shown, covered: bool) -> Widget {
        let (opening, child, opens) = (self.opening, shown.child.clone(), shown.opens);
        let duration = if opens { self.duration } else { Duration::ZERO };
        let layer = run(1.0, duration, move |share| {
            // It starts and ends slowly.
            let share = if opens {
                share * share * 2.0_f32.mul_add(-share, 3.0)
            } else {
                1.0
            };
            ClipPath::new(PathBuilder::default().build(), child.clone())
                .custom_clipper(Hole { opening, share })
                .into()
        });
        // One that is covered can not be used any more.
        let layer =
            ExcludeSemantics::new(IgnorePointer::new(layer).ignoring(covered)).excluding(covered);
        let layer = KeyedSubtree::new(ValueKey::new(shown.key), layer);
        Positioned::fill(layer).into()
    }

    fn build(&self, local: &Local) -> Widget {
        let mut layers = local.borrow_mut();
        let opens = !layers.is_empty();
        // One that comes back while it is still there starts anew.
        if layers.last().is_some_and(|last| last.key == self.key) {
            layers.pop();
        } else {
            layers.retain(|one| one.key != self.key);
            let extra = layers.len().saturating_sub(1);
            layers.drain(..extra);
        }
        layers.push(Shown {
            key: self.key,
            child: self.child.clone(),
            opens,
        });
        let last = layers.len() - 1;
        let layers = layers.iter().enumerate();
        let layers = layers.map(|(index, one)| self.layer(one, index < last));
        Stack::new(layers).into()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Hole {
    opening: Opening,
    share: f32,
}

impl CustomClipper for Hole {
    fn get_clip(&self, size: Size) -> ClipShape {
        let (width, height) = (size.width, size.height);
        let mut path = PathBuilder::default();
        let mut shape = |points: &[(f32, f32)]| {
            for (index, (x, y)) in points.iter().enumerate() {
                let point = Offset::new(*x, *y);
                if index == 0 {
                    path.move_to(point);
                } else {
                    path.line_to(point);
                }
            }
            path.close();
        };
        let mut square = |left: f32, top: f32, wide: f32, tall: f32| {
            let (right, bottom) = (left + wide, top + tall);
            shape(&[(left, top), (right, top), (right, bottom), (left, bottom)]);
        };
        match self.opening {
            _ if self.share >= 1.0 => square(0.0, 0.0, width, height),
            Opening::Circle => {
                let radius = width.hypot(height) / 2.0 * self.share;
                let points: Vec<(f32, f32)> = (0..90_u8)
                    .map(|part| {
                        let (sin, cos) = (f32::from(part) / 90.0 * TAU).sin_cos();
                        (
                            radius.mul_add(cos, width / 2.0),
                            radius.mul_add(sin, height / 2.0),
                        )
                    })
                    .collect();
                shape(&points);
            }
            Opening::Blinds(count) => {
                let slat = width / f32::from(count.max(1));
                for index in 0..count.max(1) {
                    square(f32::from(index) * slat, 0.0, slat * self.share, height);
                }
            }
            Opening::Slant => {
                let slant = height * 0.35;
                let edge = (width + slant) * self.share;
                shape(&[
                    (0.0, 0.0),
                    (edge, 0.0),
                    (edge - slant, height),
                    (-slant, height),
                ]);
            }
            Opening::Squares => {
                let side = width.max(height) / 14.0;
                for index in 0..196_u16 {
                    if scatter(index) <= self.share {
                        let (left, top) = (f32::from(index % 14), f32::from(index / 14));
                        // They overlap, so no seams are seen.
                        square(left * side, top * side, side + 0.5, side + 0.5);
                    }
                }
            }
        }
        ClipShape::Path(path.build().into())
    }
}

impl From<Wipe> for Widget {
    fn from(value: Wipe) -> Self {
        Self::with_mounted_value(Local::default, move |local, _| value.build(local))
    }
}

// Adapted from SmoothUI, <https://github.com/educlopez/smoothui>, under the MIT License:
//
// Copyright (c) 2024 Eduardo Calvo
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
