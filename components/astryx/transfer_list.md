# Transfer list

Two lists side by side: what there is, and what was chosen from it.

```sh
cargo incular add astryx/transfer_list
```

- Works with incular 0.1.6
- Also adds: button, icon, input, option_list, pressable, scroll_area, theme

## Usage

```rust
use crate::ui::astryx::transfer_list::TransferList;
use incular::prelude::*;

pub fn preview() -> Widget {
    let columns = [
        "Name", "Status", "Owner", "Due date", "Priority", "Estimate",
    ];
    let chosen = Signal::new(vec![0, 1]);
    SizedBox::new()
        .width(460.0)
        .child(TransferList::new("Columns", columns, chosen).height(240.0))
        .into()
}
```

## ui/astryx/transfer_list.rs

```rust
//! Two lists side by side: what there is, and what was chosen from it.

use super::super::{
    button::{Button, ButtonSize, ButtonVariant},
    icon::{Glyph, icon},
    input::Input,
    option_list::matches,
    pressable::Pressable,
    scroll_area::ScrollArea,
    theme::Theme,
};
use incular::prelude::*;
use std::{cell::RefCell, rc::Rc};

/// The chosen options are a signal you own, in the order they were chosen.
#[derive(Clone)]
pub struct TransferList {
    label: String,
    options: Rc<[String]>,
    chosen: Signal<Vec<usize>>,
    height: f32,
}

struct Local {
    search: TextEditingController,
    query: Signal<String>,
    /// The focus node of each option.
    nodes: RefCell<Vec<FocusNode>>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Available,
    Chosen,
}

impl TransferList {
    /// `label` is the accessible name; it is not drawn. `chosen` holds
    /// places in `options`.
    #[must_use]
    pub fn new<S: Into<String>>(
        label: impl Into<String>,
        options: impl IntoIterator<Item = S>,
        chosen: Signal<Vec<usize>>,
    ) -> Self {
        Self {
            label: label.into(),
            options: options.into_iter().map(Into::into).collect(),
            chosen,
            height: 200.0,
        }
    }

    /// How tall the options of a side may get before they scroll.
    #[must_use]
    pub const fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Moves an option over. The keyboard goes on to its neighbour, as the
    /// option leaves the place it was in.
    fn transfer(&self, nodes: &[FocusNode], side: Side, shown: &[usize], place: usize) {
        let option = shown[place];
        let neighbour = shown.get(place + 1).or_else(|| shown[..place].last());
        nodes[*neighbour.unwrap_or(&option)].request_focus();
        self.chosen.update(|chosen| match side {
            Side::Available => chosen.push(option),
            Side::Chosen => chosen.retain(|other| *other != option),
        });
    }

    fn option(
        &self,
        nodes: &Rc<[FocusNode]>,
        side: Side,
        shown: &Rc<[usize]>,
        place: usize,
    ) -> Widget {
        let option = shown[place];
        let title = self.options[option].clone();
        let (name, glyph) = match side {
            Side::Available => (format!("Add {title}"), Glyph::Plus),
            Side::Chosen => (format!("Remove {title}"), Glyph::Close),
        };
        let (this, nodes, shown) = (self.clone(), nodes.clone(), shown.clone());
        let row = Pressable::new(name, move |theme, state| {
            let (fill, content) = if state.hovered {
                (theme.accent, theme.accent_foreground)
            } else {
                (Color::TRANSPARENT, theme.foreground)
            };
            let title = Text::new(title.clone())
                .style(Theme::text(content))
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis);
            Container::new()
                .height(32.0)
                .padding(EdgeInsets::symmetric(8.0, 0.0))
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border_radius(BorderRadius::circular(theme.radius - 4.0)),
                )
                .child(
                    Row::new([
                        Widget::from(Expanded::new(title)),
                        icon(glyph, 14.0, theme.muted_foreground),
                    ])
                    .spacing(8.0),
                )
                .into()
        })
        .focus_node(nodes[option].clone())
        .on_press(move || this.transfer(&nodes, side, &shown, place));
        KeyedSubtree::new(ValueKey::new(option), row).into()
    }

    fn side(
        &self,
        local: &Local,
        nodes: &Rc<[FocusNode]>,
        side: Side,
        shown: &Rc<[usize]>,
        theme: &Theme,
    ) -> Widget {
        let (title, all) = match side {
            Side::Available => ("Available", "Add all"),
            Side::Chosen => ("Selected", "Clear"),
        };
        let (chosen, moved) = (self.chosen.clone(), shown.clone());
        let all = Button::new(all)
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Small)
            .enabled(!shown.is_empty())
            .on_press(move || match side {
                Side::Available => chosen.update(|chosen| chosen.extend(moved.iter())),
                Side::Chosen => chosen.update(Vec::clear),
            });
        let head = Row::new([
            Expanded::new(
                Text::new(format!("{title} ({})", shown.len()))
                    .style(Theme::label(theme.card_foreground)),
            )
            .into(),
            Widget::from(all),
        ]);
        let mut parts = vec![Widget::from(Padding::new(
            EdgeInsets::only(12.0, 4.0, 4.0, 4.0),
            head,
        ))];
        if side == Side::Available {
            let query = local.query.clone();
            let search = Input::new("Search the options", local.search.clone())
                .placeholder("Search")
                .on_change(move |text| {
                    query.set(text);
                });
            parts.push(Padding::new(EdgeInsets::only(8.0, 0.0, 8.0, 4.0), search).into());
        }
        let empty = if side == Side::Chosen {
            "Nothing selected"
        } else if local.query.get().is_empty() {
            "Everything is selected"
        } else {
            "No results"
        };
        let list: Widget = if shown.is_empty() {
            Center::new(Text::new(empty).style(Theme::text(theme.muted_foreground))).into()
        } else {
            let rows = (0..shown.len()).map(|place| self.option(nodes, side, shown, place));
            let rows = Column::new(rows)
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch);
            ScrollArea::new(Padding::new(EdgeInsets::all(4.0), rows)).into()
        };
        parts.push(Expanded::new(list).into());
        let panel = Container::new()
            .height(self.height)
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(Column::new(parts).cross_axis_alignment(CrossAxisAlignment::Stretch));
        Semantics::new(panel)
            .role(SemanticRole::Group)
            .label(title)
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }

    fn build(&self, local: &Local, theme: &Theme) -> Widget {
        let nodes: Rc<[FocusNode]> = {
            let mut nodes = local.nodes.borrow_mut();
            nodes.resize_with(self.options.len(), FocusNode::new);
            nodes.iter().cloned().collect()
        };
        let query = local.query.get();
        let mut chosen = self.chosen.get();
        chosen.retain(|option| *option < self.options.len());
        let available = (0..self.options.len())
            .filter(|option| !chosen.contains(option) && matches(&self.options[*option], &query))
            .collect();
        let sides = Row::new([
            Expanded::new(self.side(local, &nodes, Side::Available, &available, theme)),
            Expanded::new(self.side(local, &nodes, Side::Chosen, &chosen.into(), theme)),
        ])
        .spacing(12.0);
        Semantics::new(sides)
            .role(SemanticRole::Group)
            .label(self.label.clone())
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }
}

impl From<TransferList> for Widget {
    fn from(value: TransferList) -> Self {
        Self::with_mounted_value(
            || Local {
                search: TextEditingController::new(),
                query: Signal::new(String::new()),
                nodes: RefCell::default(),
            },
            move |local, context| value.build(local, &Theme::of(context)),
        )
    }
}

// Adapted from Astryx, <https://github.com/meta/astryx>, under the MIT License:
//
// Copyright (c) 2026 Meta Platforms, Inc.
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
