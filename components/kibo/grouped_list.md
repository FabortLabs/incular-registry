# Grouped list

Items in groups by status, which can be moved from one to another.

```sh
cargo incular add kibo/grouped_list
```

- Works with incular 0.1.6
- Also adds: button, icon, menu, popup, theme

## Usage

```rust
use crate::ui::{
    kibo::grouped_list::{GroupedItem, GroupedList, ListGroup},
    theme::hex,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let items = [
        ("Write the release notes", 0),
        ("Draw the new icon", 0),
        ("Fix the scrollbar", 1),
        ("Answer the survey", 2),
    ];
    let items = items.map(|(title, group)| GroupedItem::new(title, group));
    let groups = [
        ListGroup::new("Planned", hex(0x6b_72_80)),
        ListGroup::new("In progress", hex(0xf5_9e_0b)),
        ListGroup::new("Done", hex(0x10_b9_81)),
    ];
    SizedBox::new()
        .width(360.0)
        .child(GroupedList::new(groups, Signal::new(items.to_vec())))
        .into()
}
```

## ui/kibo/grouped_list.rs

```rust
//! Items in groups by status, which can be moved from one to another.

use super::super::{
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    menu::{Menu, MenuItem},
    popup::PopupAlign,
    theme::{Theme, mix},
};
use incular::{
    prelude::*,
    widgets::{DragDropContext, DragTarget, Draggable, KeyedSubtree, ValueKey},
};
use std::rc::Rc;

/// A group and the colour of its dot.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ListGroup {
    name: String,
    color: Color,
}

impl ListGroup {
    #[must_use]
    pub fn new(name: impl Into<String>, color: Color) -> Self {
        Self {
            name: name.into(),
            color,
        }
    }
}

/// One item of a [`GroupedList`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GroupedItem {
    title: String,
    group: usize,
}

impl GroupedItem {
    /// `group` is the number of its group, counted from 0.
    #[must_use]
    pub fn new(title: impl Into<String>, group: usize) -> Self {
        Self {
            title: title.into(),
            group,
        }
    }

    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    #[must_use]
    pub const fn group(&self) -> usize {
        self.group
    }
}

/// Drag an item to another group, or use the menu at its end.
#[derive(Clone)]
pub struct GroupedList {
    groups: Rc<[ListGroup]>,
    items: Signal<Vec<GroupedItem>>,
}

impl GroupedList {
    #[must_use]
    pub fn new(
        groups: impl IntoIterator<Item = ListGroup>,
        items: Signal<Vec<GroupedItem>>,
    ) -> Self {
        Self {
            groups: groups.into_iter().collect(),
            items,
        }
    }

    fn move_to(items: &Signal<Vec<GroupedItem>>, item: usize, group: usize) {
        items.update(|items| {
            if item < items.len() {
                // It becomes the last of its new group.
                let mut moved = items.remove(item);
                moved.group = group;
                items.push(moved);
            }
        });
    }

    fn row(
        &self,
        index: usize,
        item: &GroupedItem,
        theme: &Theme,
        drag: &DragDropContext<usize>,
    ) -> Widget {
        let title = Text::new(item.title.clone())
            .style(Theme::text(theme.foreground))
            .max_lines(Some(1))
            .overflow(TextOverflow::Ellipsis);
        let others = self.groups.iter().enumerate();
        let others = others.filter(|(group, _)| *group != item.group);
        let moves = others.map(|(group, to)| {
            let items = self.items.clone();
            MenuItem::new(format!("Move to {}", to.name), move || {
                Self::move_to(&items, index, group);
            })
        });
        let more = Button::icon(format!("Move {}", item.title), |color| {
            icon(Glyph::Ellipsis, 16.0, color)
        })
        .variant(ButtonVariant::Ghost);
        let more = Menu::new(more, moves).align(PopupAlign::End);
        let row = Row::new([
            icon(Glyph::Grip, 14.0, theme.muted_foreground),
            Expanded::new(title).into(),
        ])
        .spacing(8.0);
        let row = SizedBox::new().height(36.0).child(row);
        let lifted = Container::new()
            .width(220.0)
            .padding(EdgeInsets::symmetric(12.0, 8.0))
            .decoration(theme.popover_decoration())
            .child(Text::new(item.title.clone()).style(Theme::text(theme.popover_foreground)));
        let handle = Draggable::new(drag.clone(), index, row.clone())
            .feedback_widget(lifted)
            .child_when_dragging(Opacity::new(0.4, row));
        let handle = MouseRegion::new(handle).cursor(MouseCursor::Grab);
        Container::new()
            .padding(EdgeInsetsDirectional::only(12.0, 0.0, 4.0, 0.0))
            .child(Row::new([Expanded::new(handle).into(), Widget::from(more)]))
            .into()
    }

    fn group(
        &self,
        number: usize,
        group: &ListGroup,
        theme: &Theme,
        drag: &DragDropContext<usize>,
    ) -> Widget {
        let items = self.items.get();
        let own: Vec<Widget> = items
            .iter()
            .enumerate()
            .filter(|(_, item)| item.group == number)
            .map(|(index, item)| {
                let row = self.row(index, item, theme, drag);
                KeyedSubtree::new(ValueKey::new(item.title.clone()), row).into()
            })
            .collect();
        let dot = Container::new().width(8.0).height(8.0).decoration(
            BoxDecoration::new()
                .color(group.color)
                .border_radius(BorderRadius::circular(4.0)),
        );
        let count = Text::new(own.len().to_string()).style(Theme::small(theme.muted_foreground));
        let name = Text::new(group.name.clone()).style(Theme::label(theme.foreground));
        let name = Semantics::new(name).header(true);
        let heading = Row::new([dot.into(), Widget::from(name), count.into()]).spacing(8.0);
        let (theme, tint) = (*theme, group.color);
        let heading: Widget = Padding::new(EdgeInsets::symmetric(12.0, 8.0), heading).into();
        let own = std::iter::once(heading).chain(own);
        let content: Widget = Column::new(own.collect::<Vec<Widget>>())
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .into();
        let items = self.items.clone();
        DragTarget::builder(drag.clone(), move |over, _| {
            let fill = if over.is_empty() { 0 } else { 12 };
            Container::new()
                .color(mix(theme.background, tint, fill))
                .child(content.clone())
                .into()
        })
        .on_drop(move |item| Self::move_to(&items, item, number))
        .into()
    }
}

impl From<GroupedList> for Widget {
    fn from(value: GroupedList) -> Self {
        Self::with_mounted_value(DragDropContext::new, move |drag, context| {
            let theme = Theme::of(context);
            let line = || Container::new().height(1.0).color(theme.border).into();
            let groups = value.groups.iter().enumerate();
            let groups = groups.flat_map(|(number, group)| {
                let line: Option<Self> = (number > 0).then(line);
                line.into_iter()
                    .chain([value.group(number, group, &theme, drag)])
            });
            let list = Column::new(groups.collect::<Vec<Self>>())
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch);
            let radius = BorderRadius::circular(theme.radius);
            Container::new()
                .foreground_decoration(
                    BoxDecoration::new()
                        .border(Border::new(1.0, theme.border))
                        .border_radius(radius),
                )
                .child(ClipRRect::new(radius, list))
                .into()
        })
    }
}

// Adapted from Kibo UI, <https://github.com/shadcnblocks/kibo>, under the MIT License:
//
// Copyright (c) 2023 — Present shadcnblocks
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
