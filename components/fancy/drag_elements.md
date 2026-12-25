# Drag elements

Things on a table that can be moved about.

```sh
cargo incular add fancy/drag_elements
```

- Works with incular 0.1.6
- Also adds: theme

## Usage

```rust
use crate::ui::{fancy::drag_elements::DragElements, theme::{Theme, hex}};
use incular::prelude::*;

pub fn preview() -> Widget {
    let notes = [
        ("Milk", 30.0, 30.0, 0x00fe_f08a),
        ("Stamps", 150.0, 70.0, 0x00bf_dbfe),
        ("Call Mum", 260.0, 20.0, 0x00fe_cdd3),
    ];
    let notes = notes.map(|(words, x, y, color)| {
        let note = Container::new()
            .width(110.0)
            .height(110.0)
            .padding(EdgeInsets::all(12.0))
            .decoration(
                BoxDecoration::new()
                    .color(hex(color))
                    .box_shadow(Theme::elevation()),
            )
            .child(Text::new(words).style(Theme::label(hex(0x0029_2524))));
        (words.to_owned(), Offset::new(x, y), note.into())
    });
    DragElements::new(Size::new(400.0, 230.0), notes).into()
}
```

## ui/fancy/drag_elements.rs

```rust
//! Things on a table that can be moved about.

use super::super::theme::Theme;
use incular::{
    config::Clip,
    gestures::KeyEventResult,
    prelude::*,
    widgets::{HitTestBehavior, KeyedSubtree, ValueKey},
};
use std::rc::Rc;

/// A thing on the table.
#[derive(Clone)]
struct Thing {
    name: String,
    start: Offset,
    look: Widget,
}

/// What was touched last lies on top. Arrow keys move what has the focus.
#[derive(Clone)]
pub struct DragElements {
    size: Size,
    things: Rc<[Thing]>,
}

struct Local {
    places: Signal<Vec<Offset>>,
    /// The numbers of the things, the topmost last.
    order: Signal<Vec<usize>>,
    focused: Signal<Option<usize>>,
}

impl DragElements {
    /// Each thing has a name and starts at a place from the top left.
    #[must_use]
    pub fn new(size: Size, things: impl IntoIterator<Item = (String, Offset, Widget)>) -> Self {
        let things = things.into_iter();
        Self {
            size,
            things: things
                .map(|(name, start, look)| Thing { name, start, look })
                .collect(),
        }
    }

    /// Moves thing `index` by a distance, and puts it on top.
    fn mover(&self, index: usize, local: &Local) -> impl Fn(Offset) + Clone + 'static {
        /// How much of a thing may leave the table.
        const OVER: f32 = 24.0;
        let (right, bottom) = (self.size.width - OVER, self.size.height - OVER);
        let (places, order) = (local.places.clone(), local.order.clone());
        move |by| {
            if order.get_untracked().last() != Some(&index) {
                order.update(|order| {
                    order.retain(|other| *other != index);
                    order.push(index);
                });
            }
            places.update(|places| {
                if let Some(at) = places.get_mut(index) {
                    let (x, y) = (at.x + by.x, at.y + by.y);
                    *at = Offset::new(x.clamp(-OVER, right), y.clamp(-OVER, bottom));
                }
            });
        }
    }

    fn thing(&self, index: usize, local: &Local, theme: &Theme) -> Option<Widget> {
        /// How far one press of an arrow key goes.
        const STEP: f32 = 12.0;
        let thing = self.things.get(index)?;
        let at = local.places.get().get(index).copied()?;
        let go = self.mover(index, local);
        let ring = if local.focused.get() == Some(index) {
            theme.ring
        } else {
            Color::TRANSPARENT
        };
        let look = Container::new()
            .foreground_decoration(BoxDecoration::new().border(Border::new(2.0, ring)))
            .child(thing.look.clone());
        let (touch, drag) = (go.clone(), go.clone());
        let look = GestureDetector::new(look)
            .on_pan_down(move |_| touch(Offset::ZERO))
            .on_pan_update(move |event| drag(event.delta))
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true);
        let focused = local.focused.clone();
        let look = Focus::new(MouseRegion::new(look).cursor(MouseCursor::Grab))
            .include_semantics(false)
            .on_focus_change(move |here| {
                if here {
                    focused.set(Some(index));
                } else if focused.get_untracked() == Some(index) {
                    focused.set(None);
                }
            })
            .on_key_event(move |_, event| {
                let by = match event.code {
                    Code::ArrowLeft => Offset::new(-STEP, 0.0),
                    Code::ArrowRight => Offset::new(STEP, 0.0),
                    Code::ArrowUp => Offset::new(0.0, -STEP),
                    Code::ArrowDown => Offset::new(0.0, STEP),
                    _ => return KeyEventResult::Ignored,
                };
                if event.state.is_down() {
                    go(by);
                }
                KeyEventResult::Handled
            });
        let look = Semantics::new(look)
            .role(SemanticRole::Group)
            .label(thing.name.clone())
            .container(true);
        let placed = Positioned::new(look).left(at.x).top(at.y);
        Some(KeyedSubtree::new(ValueKey::new(index), placed).into())
    }
}

impl From<DragElements> for Widget {
    fn from(value: DragElements) -> Self {
        let things = value.things.clone();
        let local = move || Local {
            places: Signal::new(things.iter().map(|thing| thing.start).collect()),
            order: Signal::new((0..things.len()).collect()),
            focused: Signal::new(None),
        };
        Self::with_mounted_value(local, move |local, context| {
            let theme = Theme::of(context);
            let order = local.order.get().into_iter();
            let things = order.filter_map(|index| value.thing(index, local, &theme));
            SizedBox::new()
                .width(value.size.width)
                .height(value.size.height)
                .child(Stack::new(things).clip_behavior(Clip::HardEdge))
                .into()
        })
    }
}

// Adapted from Fancy Components, <https://github.com/danielpetho/fancy>, under the MIT License:
//
// Copyright (c) 2024 Daniel Petho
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
