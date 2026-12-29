# Save slots

Where games are saved.

```sh
cargo incular add eightbit/save_slots
```

- Works with incular 0.1.6
- Also adds: eightbit/pixel, pressable, theme

## Usage

```rust
use crate::ui::eightbit::save_slots::{Save, SaveSlots};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(Some(0)),
        |chosen, _| {
            let choose = chosen.clone();
            SaveSlots::new(
                "Load a game",
                [
                    Some(Save::new("Sir Brannoc", "Level 14, Salt Road", "12:40")),
                    Some(Save::new("Mira", "Level 3, Cellar", "01:15")),
                    None,
                ],
                chosen.get(),
                move |slot| {
                    choose.set(Some(slot));
                },
            )
            .into()
        },
    )
}
```

## ui/eightbit/save_slots.rs

```rust
//! Where games are saved.

use super::{
    super::{pressable::Pressable, theme::Theme},
    pixel::{frame, words},
};
use incular::prelude::*;
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Save {
    pub name: String,
    /// Such as the level and the place.
    pub detail: String,
    /// How long it was played.
    pub time: String,
}

impl Save {
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        detail: impl Into<String>,
        time: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            detail: detail.into(),
            time: time.into(),
        }
    }
}

/// `on_choose` is told which slot was pressed. A slot with nothing in it can
/// be chosen too.
#[derive(Clone)]
pub struct SaveSlots {
    title: String,
    slots: Rc<[Option<Save>]>,
    chosen: Option<usize>,
    on_choose: Rc<dyn Fn(usize)>,
}

impl SaveSlots {
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        slots: impl IntoIterator<Item = Option<Save>>,
        chosen: Option<usize>,
        on_choose: impl Fn(usize) + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            slots: slots.into_iter().collect(),
            chosen,
            on_choose: Rc::new(on_choose),
        }
    }

    fn slot(&self, index: usize) -> Widget {
        let (save, on) = (self.slots[index].clone(), self.chosen == Some(index));
        let choose = self.on_choose.clone();
        let (name, about) = save.as_ref().map_or_else(
            || (format!("Slot {}, empty", index + 1), String::new()),
            |save| {
                let name = format!("Slot {}, {}", index + 1, save.name);
                (name, format!("{}, {}", save.detail, save.time))
            },
        );
        Pressable::new(name, move |theme, state| {
            let (fill, line) = if on {
                (theme.accent, theme.ring)
            } else if state.hovered {
                (theme.accent, theme.foreground)
            } else {
                (theme.card, theme.foreground)
            };
            let number = words(format!("{}", index + 1), theme.muted_foreground, 20.0);
            let text = save.as_ref().map_or_else(
                || Widget::from(words("- empty -", theme.muted_foreground, 13.0)),
                |save| {
                    let low = Row::new([
                        Widget::from(Expanded::new(
                            words(save.detail.clone(), theme.muted_foreground, 11.0)
                                .max_lines(Some(1)),
                        )),
                        words(save.time.clone(), theme.muted_foreground, 11.0).into(),
                    ]);
                    let name = words(save.name.clone(), theme.card_foreground, 14.0);
                    Column::new([name.into(), Widget::from(low)])
                        .main_axis_size(MainAxisSize::Min)
                        .cross_axis_alignment(CrossAxisAlignment::Start)
                        .into()
                },
            );
            let row = Row::new([
                Widget::from(SizedBox::new().width(32.0).child(number)),
                Expanded::new(text).into(),
            ]);
            let row = Container::new()
                .height(56.0)
                .padding(EdgeInsets::symmetric(12.0, 0.0))
                .child(row);
            frame(row, fill, line)
        })
        .radius(0.0)
        .semantics(move |semantics| semantics.toggled(on).description(about.clone()))
        .on_press(move || choose(index))
        .into()
    }
}

impl From<SaveSlots> for Widget {
    fn from(value: SaveSlots) -> Self {
        Builder::new(move |context| {
            let theme = Theme::of(context);
            let title = words(value.title.clone(), theme.foreground, 16.0);
            let slots = (0..value.slots.len()).map(|index| value.slot(index));
            let all = std::iter::once(Self::from(title)).chain(slots);
            let all = Column::new(all)
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .spacing(10.0);
            Semantics::new(all)
                .role(SemanticRole::Group)
                .label(value.title.clone())
                .explicit_child_nodes(true)
                .into()
        })
        .into()
    }
}

// Adapted from 8bitcn, <https://github.com/TheOrcDev/8bitcn-ui>, under the MIT License:
//
// Copyright (c) 2025 8bitcn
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
