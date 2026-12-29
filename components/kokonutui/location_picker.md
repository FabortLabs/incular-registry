# Location picker

Picks a place: the map moves under a pin that stays in the middle, and comes to rest at the nearest street.

```sh
cargo incular add kokonutui/location_picker
```

- Works with incular 0.1.6
- Also adds: button, card, drawing, letters, motion, pressable, theme

## Usage

```rust
use crate::ui::kokonutui::location_picker::{LocationPicker, Town};
use incular::prelude::*;

pub fn preview() -> Widget {
    let town = Town::new(
        [
            "Harbour Road",
            "Mill Lane",
            "High Street",
            "Orchard Way",
            "Station Road",
        ],
        [
            "First Avenue",
            "Tanner Street",
            "King Street",
            "Weaver Street",
            "Church Street",
            "Hill Road",
        ],
    );
    LocationPicker::new(town, |_| {}).into()
}
```

## ui/kokonutui/location_picker.rs

```rust
//! Picks a place: the map moves under a pin that stays in the middle, and
//! comes to rest at the nearest street.

use super::super::{
    button::Button,
    card::Card,
    drawing::{filling, square, stroke},
    letters::position,
    motion::glide,
    pressable::Pressable,
    theme::{Theme, hex, mix},
};
use incular::{prelude::*, rendering::FillRule, widgets::HitTestBehavior};
use std::{rc::Rc, sync::Arc, time::Duration};

/// A town of streets that cross each other.
#[derive(Clone, Debug)]
pub struct Town {
    across: Rc<[String]>,
    down: Rc<[String]>,
}

/// The space between two streets.
const BLOCK: f32 = 90.0;

impl Town {
    /// The names of the streets from left to right, and of those from top to
    /// bottom.
    #[must_use]
    pub fn new(
        across: impl IntoIterator<Item = impl Into<String>>,
        down: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self {
            across: across.into_iter().map(Into::into).collect(),
            down: down.into_iter().map(Into::into).collect(),
        }
    }

    fn size(&self) -> Size {
        let long = |streets: &[String]| position(streets.len()) * BLOCK;
        Size::new(long(&self.down), long(&self.across))
    }

    /// The nearest street to a place, and its number along that street.
    fn nearest(&self, at: Offset) -> (Offset, String) {
        let place = |index: usize| (position(index) + 0.5) * BLOCK;
        let close = |streets: &[String], at: f32| {
            let all = 0..streets.len();
            let far = |index: &usize| (place(*index) - at).abs();
            all.min_by(|one, two| far(one).total_cmp(&far(two)))
                .unwrap_or(0)
        };
        let (row, column) = (close(&self.across, at.y), close(&self.down, at.x));
        let (y, x) = (place(row), place(column));
        let house = |along: f32| format!("{:.0}", (along / 4.0).max(0.0).mul_add(2.0, 1.0));
        let name =
            |streets: &[String], index: usize| streets.get(index).cloned().unwrap_or_default();
        if (y - at.y).abs() < (x - at.x).abs() {
            let street = name(&self.across, row);
            (Offset::new(at.x, y), format!("{} {street}", house(at.x)))
        } else {
            let street = name(&self.down, column);
            (Offset::new(x, at.y), format!("{} {street}", house(at.y)))
        }
    }

    fn within(&self, at: Offset) -> Offset {
        let size = self.size();
        Offset::new(at.x.clamp(0.0, size.width), at.y.clamp(0.0, size.height))
    }
}

type OnPick = Rc<dyn Fn(String)>;

#[derive(Clone)]
pub struct LocationPicker {
    town: Town,
    size: Size,
    on_pick: OnPick,
}

struct Local {
    at: Signal<Offset>,
    held: Signal<bool>,
    focus: FocusNode,
}

impl LocationPicker {
    /// `on_pick` is given the address.
    #[must_use]
    pub fn new(town: Town, on_pick: impl Fn(String) + 'static) -> Self {
        Self {
            town,
            size: Size::new(360.0, 220.0),
            on_pick: Rc::new(on_pick),
        }
    }

    /// The size of the map. Defaults to 360 by 220.
    #[must_use]
    pub const fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    fn pin(&self, local: &Local, address: &str) -> Widget {
        const PIN: f32 = 34.0;
        let held = local.held.get();
        let (town, at, value) = (self.town.clone(), local.at.clone(), address.to_owned());
        let pin = Pressable::new("Place on the map", move |theme, _| {
            let color = theme.primary;
            let dot = theme.primary_foreground;
            let up = if held { 10.0 } else { 0.0 };
            glide(up, up, Duration::from_millis(180), move |up| {
                filling(Pin { up, color, dot }, draw_pin)
            })
        });
        let pin = pin
            .radius(PIN / 2.0)
            .focus_node(local.focus.clone())
            .semantics(move |semantics| semantics.role(SemanticRole::Slider).value(value.clone()))
            .on_key(move |event| {
                const STEP: f32 = 20.0;
                let by = match event.code {
                    Code::ArrowLeft => Offset::new(-STEP, 0.0),
                    Code::ArrowRight => Offset::new(STEP, 0.0),
                    Code::ArrowUp => Offset::new(0.0, -STEP),
                    Code::ArrowDown => Offset::new(0.0, STEP),
                    _ => return false,
                };
                at.update(|at| *at = town.within(*at + by));
                true
            });
        let pin = SizedBox::new().width(PIN).height(PIN + 12.0).child(pin);
        Positioned::new(pin)
            .left((self.size.width - PIN) / 2.0)
            // The point of the pin is in the middle.
            .top(self.size.height / 2.0 - PIN - 12.0)
            .into()
    }

    fn map(&self, local: &Local, address: &str, theme: &Theme) -> Widget {
        let (at, held, size) = (local.at.get(), local.held.get(), self.size);
        let quick = Duration::from_millis(if held { 0 } else { 260 });
        let (town, theme) = (self.town.clone(), *theme);
        let map = glide(at, at, quick, move |at: Offset| {
            let map = Map {
                at,
                streets: [town.down.len(), town.across.len()],
                town: town.size(),
                land: mix(theme.muted, theme.border, 30),
                street: theme.card,
                water: mix(theme.background, hex(0x0038_bdf8), 45),
                park: mix(theme.background, hex(0x0022_c55e), 35),
            };
            ClipRect::new(filling(map, draw_map)).into()
        });
        let layers = [
            Widget::from(Positioned::fill(map)),
            self.pin(local, address),
        ];
        let map = SizedBox::new()
            .width(size.width)
            .height(size.height)
            .child(ClipRRect::new(
                BorderRadius::circular(theme.radius),
                Stack::new(layers),
            ));
        let (down, focus) = (local.held.clone(), local.focus.clone());
        let (moved, end, rest) = (local.at.clone(), local.held.clone(), local.at.clone());
        let (town, last) = (self.town.clone(), self.town.clone());
        let cancel = local.held.clone();
        GestureDetector::new(map)
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true)
            .on_pan_start(move |_| {
                focus.request_focus();
                down.set(true);
            })
            .on_pan_update(move |event| {
                moved.update(|at| *at = town.within(*at - event.delta));
            })
            .on_pan_end(move |_| {
                rest.update(|at| *at = last.nearest(*at).0);
                end.set(false);
            })
            .on_pan_cancel(move || {
                cancel.set(false);
            })
            .into()
    }

    fn build(&self, local: &Local, theme: &Theme) -> Widget {
        let (_, address) = self.town.nearest(local.at.get());
        let map = self.map(local, &address, theme);
        let shown = if local.held.get() {
            "Move the map".to_owned()
        } else {
            address.clone()
        };
        let words = Column::new([
            Text::new("Pick up at").style(Theme::small(theme.muted_foreground)),
            Text::new(shown)
                .style(Theme::label(theme.card_foreground))
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(2.0);
        let words = Semantics::new(words).live_region(true);
        let pick = self.on_pick.clone();
        let button = Button::new("Confirm")
            .enabled(!local.held.get())
            .on_press(move || pick(address.clone()));
        let foot = Row::new([Widget::from(Expanded::new(words)), button.into()]).spacing(12.0);
        let foot = SizedBox::new().width(self.size.width).child(foot);
        let content = Column::new([map, foot.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(16.0);
        Card::new().child(content).into()
    }
}

#[derive(PartialEq)]
struct Pin {
    up: f32,
    color: Color,
    dot: Color,
}

fn draw_pin(pin: &Pin, canvas: &mut Canvas, size: Size) {
    let middle = size.width / 2.0;
    let paint = |color| Paint::new().color(color);
    let shade = Rect::from_origin_size(
        Offset::new(middle - 6.0, size.height - 3.0),
        Size::new(12.0, 5.0),
    );
    canvas.draw_oval(shade, &paint(Color::rgba(0, 0, 0, 70)));
    let low = size.height - pin.up;
    let radius = 13.0;
    let head = Offset::new(middle, low - 28.0);
    let mut path = Path::builder();
    path.move_to(Offset::new(middle, low));
    path.quadratic_to(
        Offset::new(middle - radius, head.y + 14.0),
        Offset::new(middle - radius, head.y),
    );
    path.arc_to(
        square(head, radius),
        std::f32::consts::PI,
        std::f32::consts::PI,
        false,
    );
    path.quadratic_to(
        Offset::new(middle + radius, head.y + 14.0),
        Offset::new(middle, low),
    );
    path.close();
    canvas.draw_path(Arc::new(path.build()), &paint(pin.color), FillRule::NonZero);
    canvas.draw_oval(square(head, 4.5), &paint(pin.dot));
}

#[derive(PartialEq)]
struct Map {
    /// What is in the middle.
    at: Offset,
    streets: [usize; 2],
    town: Size,
    land: Color,
    street: Color,
    water: Color,
    park: Color,
}

fn draw_map(map: &Map, canvas: &mut Canvas, size: Size) {
    let origin = Offset::new(size.width / 2.0 - map.at.x, size.height / 2.0 - map.at.y);
    let paint = |color| Paint::new().color(color);
    // Water all around the town.
    let all = Rect::from_origin_size(Offset::ZERO, size);
    canvas.draw_rect(all, &paint(map.water));
    let town = Rect::from_origin_size(origin, map.town);
    canvas.draw_rect(town, &paint(map.land));
    let middle = |index: usize| (position(index) + 0.5) * BLOCK;
    let [down, across] = map.streets;
    let block = |column: usize, row: usize| {
        let corner = Offset::new(middle(column), middle(row));
        Rect::from_origin_size(origin + corner, Size::new(BLOCK, BLOCK))
    };
    let blocks = (1..across).flat_map(|row| (1..down).map(move |column| (column, row)));
    for (column, row) in blocks.filter(|(column, row)| (column * 3 + row * 5) % 7 == 2) {
        canvas.draw_rect(block(column - 1, row - 1), &paint(map.park));
    }
    for index in 0..down {
        let x = origin.x + middle(index);
        let wide = if index % 3 == 1 { 14.0 } else { 9.0 };
        let (from, to) = (origin.y, origin.y + map.town.height);
        canvas.draw_line(
            Offset::new(x, from),
            Offset::new(x, to),
            &stroke(map.street, wide),
        );
    }
    for index in 0..across {
        let y = origin.y + middle(index);
        let wide = if index % 3 == 1 { 14.0 } else { 9.0 };
        let (from, to) = (origin.x, origin.x + map.town.width);
        canvas.draw_line(
            Offset::new(from, y),
            Offset::new(to, y),
            &stroke(map.street, wide),
        );
    }
}

impl From<LocationPicker> for Widget {
    fn from(value: LocationPicker) -> Self {
        let town = value.town.clone();
        let local = move || {
            let size = town.size();
            let middle = Offset::new(size.width / 2.0, size.height / 2.0);
            Local {
                at: Signal::new(town.nearest(middle).0),
                held: Signal::new(false),
                focus: FocusNode::new(),
            }
        };
        Self::with_mounted_value(local, move |local, context| {
            value.build(local, &Theme::of(context))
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
