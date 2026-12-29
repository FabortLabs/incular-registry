# Listbox

Things to pick one or more of, in a list or a grid that is always there.

```sh
cargo incular add diceui/listbox
```

- Works with incular 0.1.6
- Also adds: icon, pressable, roving, theme

## Usage

```rust
use crate::ui::diceui::listbox::{Listbox, ListboxItem};
use incular::prelude::*;
use std::collections::BTreeSet;

fn example(width: f32, picked: usize, build: fn(Signal<BTreeSet<usize>>) -> Listbox) -> Widget {
    Widget::with_mounted_value(
        move || Signal::new(BTreeSet::from([picked])),
        move |picked, _| {
            let list = build(picked.clone());
            SizedBox::new().width(width).child(list).into()
        },
    )
}

pub fn preview() -> Widget {
    example(320.0, 1, |picked| {
        let items = [
            ListboxItem::new("Everyone").about("Anyone with the link can open it"),
            ListboxItem::new("Your team").about("The 12 people of Northside"),
            ListboxItem::new("Only you").about("Nobody else can open it"),
            ListboxItem::new("Guests")
                .about("Comes with the Team plan")
                .enabled(false),
        ];
        Listbox::new("Who can see this", items, picked)
    })
}
```

## Examples

### Groups

```rust
use crate::ui::diceui::listbox::{Listbox, ListboxItem};
use incular::prelude::*;
use std::collections::BTreeSet;

fn example(width: f32, picked: usize, build: fn(Signal<BTreeSet<usize>>) -> Listbox) -> Widget {
    Widget::with_mounted_value(
        move || Signal::new(BTreeSet::from([picked])),
        move |picked, _| {
            let list = build(picked.clone());
            SizedBox::new().width(width).child(list).into()
        },
    )
}

pub fn groups() -> Widget {
    example(320.0, 0, |picked| {
        let items = [
            ListboxItem::new("Mentions").group("Messages"),
            ListboxItem::new("Replies").group("Messages"),
            ListboxItem::new("Weekly summary").group("Email"),
            ListboxItem::new("Product news").group("Email"),
        ];
        Listbox::new("Tell me about", items, picked).several()
    })
}
```

### Grid

```rust
use crate::ui::diceui::listbox::{Listbox, ListboxItem};
use incular::prelude::*;
use std::collections::BTreeSet;

fn example(width: f32, picked: usize, build: fn(Signal<BTreeSet<usize>>) -> Listbox) -> Widget {
    Widget::with_mounted_value(
        move || Signal::new(BTreeSet::from([picked])),
        move |picked, _| {
            let list = build(picked.clone());
            SizedBox::new().width(width).child(list).into()
        },
    )
}

pub fn grid() -> Widget {
    example(520.0, 4, |picked| {
        let items = [
            ListboxItem::new("Espresso").about("Short and strong"),
            ListboxItem::new("Filter").about("Light, by the pot"),
            ListboxItem::new("Cold brew").about("Steeped overnight"),
            ListboxItem::new("Flat white").about("A double, with milk"),
            ListboxItem::new("Cortado").about("Half milk, half coffee"),
            ListboxItem::new("Mocha").about("With dark chocolate"),
        ];
        Listbox::new("Drinks", items, picked).columns(3).several()
    })
}
```

## ui/diceui/listbox.rs

```rust
//! Things to pick one or more of, in a list or a grid that is always there.

use super::super::{
    icon::{Glyph, icon},
    pressable::{Interaction, Pressable},
    roving::{Direction, step},
    theme::Theme,
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{cell::RefCell, collections::BTreeSet, rc::Rc};

#[derive(Clone, Debug)]
pub struct ListboxItem {
    label: String,
    about: String,
    group: Option<String>,
    enabled: bool,
}

impl ListboxItem {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            about: String::new(),
            group: None,
            enabled: true,
        }
    }

    /// A line under the name.
    #[must_use]
    pub fn about(mut self, about: impl Into<String>) -> Self {
        self.about = about.into();
        self
    }

    /// The heading it is under. Items of a group have to be next to each
    /// other.
    #[must_use]
    pub fn group(mut self, group: impl Into<String>) -> Self {
        self.group = Some(group.into());
        self
    }

    #[must_use]
    pub const fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

/// Which items are picked is a signal you own.
///
/// It is one Tab stop. Arrow keys, Home and End go through the items; Space
/// or Enter picks.
#[derive(Clone)]
pub struct Listbox {
    label: String,
    items: Rc<[ListboxItem]>,
    picked: Signal<BTreeSet<usize>>,
    several: bool,
    columns: usize,
}

struct Local {
    nodes: RefCell<Vec<FocusNode>>,
    /// The item that Tab goes to.
    stop: Signal<Option<usize>>,
}

impl Listbox {
    /// `label` is the accessible name.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        items: impl IntoIterator<Item = ListboxItem>,
        picked: Signal<BTreeSet<usize>>,
    ) -> Self {
        Self {
            label: label.into(),
            items: items.into_iter().collect(),
            picked,
            several: false,
            columns: 1,
        }
    }

    /// Lets more than one be picked.
    #[must_use]
    pub const fn several(mut self) -> Self {
        self.several = true;
        self
    }

    /// Lays the items out in a grid. Defaults to 1.
    #[must_use]
    pub fn columns(mut self, columns: usize) -> Self {
        self.columns = columns.max(1);
        self
    }

    fn pick(&self, index: usize) {
        self.picked.update(|picked| {
            if !self.several {
                *picked = BTreeSet::from([index]);
            } else if !picked.remove(&index) {
                picked.insert(index);
            }
        });
    }

    /// The item that a key goes to from one of them.
    fn next(&self, from: usize, code: Code, text: TextDirection) -> Option<usize> {
        let enabled: Vec<_> = self.items.iter().map(|item| item.enabled).collect();
        if self.columns == 1 {
            return step(code, Some(from), &enabled, Direction::Vertical, text);
        }
        let mut column = (0..enabled.len()).filter(|at| at % self.columns == from % self.columns);
        match code {
            Code::ArrowDown => column.find(|at| *at > from && enabled[*at]),
            Code::ArrowUp => column.rfind(|at| *at < from && enabled[*at]),
            _ => step(code, Some(from), &enabled, Direction::Horizontal, text),
        }
    }

    fn item(
        &self,
        index: usize,
        node: &FocusNode,
        local: &Rc<Local>,
        text: TextDirection,
    ) -> Widget {
        let item = self.items[index].clone();
        let picked = self.picked.get().contains(&index);
        let first = || self.items.iter().position(|item| item.enabled);
        let stop = local.stop.get();
        let stop = stop.or_else(|| self.picked.get().first().copied());
        let grid = self.columns > 1;
        let (press, keys) = (self.clone(), self.clone());
        let (pressed, moved) = (local.clone(), local.clone());
        let about = item.about.clone();
        Pressable::new(item.label.clone(), move |theme, state| {
            row(&item, picked, grid, state, theme)
        })
        .enabled(self.items[index].enabled)
        .focus_node(node.clone())
        .skip_traversal(stop.or_else(first) != Some(index))
        .semantics(move |semantics| semantics.selected(picked).description(about.clone()))
        .on_press(move || {
            pressed.stop.set(Some(index));
            press.pick(index);
        })
        .on_key(move |event| {
            let next = keys.next(index, event.code, text);
            if let Some(next) = next {
                moved.stop.set(Some(next));
                if let Some(node) = moved.nodes.borrow().get(next) {
                    node.request_focus();
                }
            }
            next.is_some()
        })
        .into()
    }

    fn build(&self, local: &Rc<Local>, theme: &Theme, text: TextDirection) -> Widget {
        let nodes = {
            let mut nodes = local.nodes.borrow_mut();
            nodes.resize_with(self.items.len(), FocusNode::new);
            nodes.clone()
        };
        let item = |index: usize| self.item(index, &nodes[index], local, text);
        let mut rows: Vec<Widget> = Vec::new();
        if self.columns == 1 {
            let mut group = None;
            for (index, entry) in self.items.iter().enumerate() {
                if entry.group.is_some() && entry.group != group {
                    let heading = entry.group.clone().unwrap_or_default();
                    let heading = Text::new(heading).style(Theme::small(theme.muted_foreground));
                    let space = if index == 0 { 4.0 } else { 12.0 };
                    let around = EdgeInsets::only(10.0, space, 10.0, 4.0);
                    rows.push(Padding::new(around, heading).into());
                }
                group.clone_from(&entry.group);
                rows.push(item(index));
            }
        } else {
            let all: Vec<_> = (0..self.items.len()).collect();
            rows.extend(all.chunks(self.columns).map(|line| {
                let cells = (0..self.columns).map(|column| {
                    let cell = line.get(column).map(|index| item(*index));
                    Expanded::new(cell.unwrap_or_else(|| SizedBox::shrink().into()))
                });
                Row::new(cells)
                    .cross_axis_alignment(CrossAxisAlignment::Start)
                    .spacing(8.0)
                    .into()
            }));
        }
        let rows = Column::new(rows)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(if self.columns == 1 { 2.0 } else { 8.0 });
        Semantics::new(rows)
            .role(SemanticRole::List)
            .label(self.label.clone())
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }
}

fn row(item: &ListboxItem, picked: bool, grid: bool, state: Interaction, theme: &Theme) -> Widget {
    let fill = if picked || state.hovered {
        theme.accent
    } else {
        Color::TRANSPARENT
    };
    let edge = match (grid, picked) {
        (false, _) => Color::TRANSPARENT,
        (true, false) => theme.border,
        (true, true) => theme.primary,
    };
    let name = Text::new(item.label.clone()).style(Theme::label(theme.foreground));
    let mut words = vec![Widget::from(name)];
    if !item.about.is_empty() {
        let about = Text::new(item.about.clone())
            .style(Theme::small(theme.muted_foreground))
            .max_lines(Some(2))
            .overflow(TextOverflow::Ellipsis);
        words.push(about.into());
    }
    let words = Column::new(words)
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(2.0);
    let check = if picked {
        icon(Glyph::Check, 16.0, theme.foreground)
    } else {
        SizedBox::shrink().into()
    };
    // As wide without the check, for the words not to move.
    let check = SizedBox::new().width(16.0).height(16.0).child(check);
    let row = Row::new([Widget::from(Expanded::new(words)), check.into()]).spacing(8.0);
    let row = Container::new()
        .padding(EdgeInsets::symmetric(10.0, 8.0))
        .decoration(
            BoxDecoration::new()
                .color(fill)
                .border(Border::new(1.0, edge))
                .border_radius(BorderRadius::circular(theme.radius)),
        )
        .child(row);
    let light = if state.enabled { 1.0 } else { 0.5 };
    Opacity::new(light, ExcludeSemantics::new(row)).into()
}

impl From<Listbox> for Widget {
    fn from(value: Listbox) -> Self {
        Self::with_mounted_value(
            || {
                Rc::new(Local {
                    nodes: RefCell::default(),
                    stop: Signal::new(None),
                })
            },
            move |local, context| {
                let text = Directionality::maybe_of(context).unwrap_or_default();
                value.build(local, &Theme::of(context), text)
            },
        )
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
