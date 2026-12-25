# Dock

A bar of icons that grow under the pointer.

```sh
cargo incular add motionprimitives/dock
```

- Works with incular 0.1.6
- Also adds: motion, pressable, roving, theme, tooltip

## Usage

```rust
use crate::ui::{
    icon::{Glyph, icon},
    motionprimitives::dock::{Dock, DockItem},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let item = |label: &str, glyph| {
        DockItem::new(label, move |color, size| icon(glyph, size, color), || {})
    };
    Dock::new(
        "Apps",
        [
            item("Files", Glyph::Folder),
            item("Notes", Glyph::File),
            item("Music", Glyph::Volume),
            item("Films", Glyph::Play),
            item("Favourites", Glyph::Star),
        ],
    )
    .into()
}
```

## ui/motionprimitives/dock.rs

```rust
//! A bar of icons that grow under the pointer.

use super::super::{
    motion::glide,
    pressable::Pressable,
    roving::{Direction, step},
    theme::Theme,
    tooltip::Tooltip,
};
use incular::{config::Clip, prelude::*, widgets::BuildContext};
use std::{rc::Rc, time::Duration};

/// The size of an icon's box at rest, under the pointer, and next to it.
const REST: f32 = 40.0;
const FULL: f32 = 64.0;
const NEAR: f32 = 50.0;
/// The space above and below the icons at rest.
const PADDING: f32 = 8.0;

/// Builds an icon of a colour and size.
type Icon = Rc<dyn Fn(Color, f32) -> Widget>;

#[derive(Clone)]
pub struct DockItem {
    label: String,
    icon: Icon,
    on_press: Rc<dyn Fn()>,
}

impl DockItem {
    /// `label` shows while the item is hovered or focused.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        icon: impl Fn(Color, f32) -> Widget + 'static,
        on_press: impl Fn() + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            icon: Rc::new(icon),
            on_press: Rc::new(on_press),
        }
    }
}

/// One Tab stop; the arrow keys move between the items.
#[derive(Clone)]
pub struct Dock {
    label: String,
    items: Rc<[DockItem]>,
}

struct Local {
    nodes: Vec<FocusNode>,
    hovered: Signal<Option<usize>>,
    /// The item that Tab goes to.
    stop: Signal<usize>,
}

impl Dock {
    /// `label` is the accessible name of the bar.
    #[must_use]
    pub fn new(label: impl Into<String>, items: impl IntoIterator<Item = DockItem>) -> Self {
        Self {
            label: label.into(),
            items: items.into_iter().collect(),
        }
    }

    fn build(&self, local: &Local, context: &BuildContext<'_>) -> Widget {
        let theme = Theme::of(context);
        let text = Directionality::maybe_of(context).unwrap_or_default();
        let items = (0..self.items.len()).map(|index| self.item(local, index, text));
        let row = Row::new(items)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::End);
        let bar = Container::new().decoration(
            BoxDecoration::new()
                .color(theme.card)
                .border(Border::new(1.0, theme.border))
                .border_radius(BorderRadius::circular(theme.radius + PADDING)),
        );
        let layers: [Widget; 2] = [
            Positioned::new(bar)
                .left(0.0)
                .right(0.0)
                .bottom(0.0)
                .height(2.0f32.mul_add(PADDING, REST))
                .into(),
            Padding::new(EdgeInsets::all(PADDING), row).into(),
        ];
        // As high as a grown item, so that the bar does not move.
        let dock = SizedBox::new().height(2.0f32.mul_add(PADDING, FULL)).child(
            Stack::new(layers)
                .alignment(Alignment::BOTTOM_CENTER)
                .clip_behavior(Clip::None),
        );
        Semantics::new(dock)
            .role(SemanticRole::Group)
            .label(self.label.clone())
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }

    fn item(&self, local: &Local, index: usize, text: TextDirection) -> Widget {
        let item = self.items[index].clone();
        let size = match local.hovered.get().map(|hovered| hovered.abs_diff(index)) {
            Some(0) => FULL,
            Some(1) => NEAR,
            _ => REST,
        };
        let nodes = local.nodes.clone();
        let stop = local.stop.clone();
        let icon = item.icon.clone();
        let button = Pressable::new(item.label.clone(), move |theme, state| {
            let fill = if state.hovered {
                theme.accent
            } else {
                theme.secondary
            };
            let (icon, color) = (icon.clone(), theme.secondary_foreground);
            let corners = BorderRadius::circular(theme.radius + 2.0);
            glide(REST, size, Duration::from_millis(150), move |size| {
                Container::new()
                    .width(size)
                    .height(size)
                    .alignment(Alignment::CENTER)
                    .decoration(BoxDecoration::new().color(fill).border_radius(corners))
                    .child(icon(color, size / 2.0))
                    .into()
            })
        })
        .focus_node(local.nodes[index].clone())
        .skip_traversal(local.stop.get().min(nodes.len() - 1) != index)
        .on_press(move || (item.on_press)())
        .on_key(move |event| {
            let enabled = vec![true; nodes.len()];
            let next = step(
                event.code,
                Some(index),
                &enabled,
                Direction::Horizontal,
                text,
            );
            if let Some(next) = next {
                nodes[next].request_focus();
                stop.set(next);
            }
            next.is_some()
        });
        // The padding belongs to the item, so there is no gap to flicker in.
        let padded = Padding::new(
            EdgeInsets::symmetric(PADDING / 2.0, 0.0),
            Tooltip::new(item.label, button).delay(Duration::from_millis(100)),
        );
        let (enter, exit) = (local.hovered.clone(), local.hovered.clone());
        MouseRegion::new(padded)
            .on_enter(move |_| {
                enter.set(Some(index));
            })
            .on_exit(move |_| {
                if exit.get_untracked() == Some(index) {
                    exit.set(None);
                }
            })
            .into()
    }
}

impl From<Dock> for Widget {
    fn from(value: Dock) -> Self {
        let count = value.items.len();
        Self::with_mounted_value_and_deactivate(
            move || Local {
                nodes: (0..count).map(|_| FocusNode::new()).collect(),
                hovered: Signal::new(None),
                stop: Signal::new(0),
            },
            move |local, context| value.build(local, context),
            |local| {
                local.hovered.set(None);
            },
        )
    }
}

// Adapted from Motion Primitives, <https://github.com/ibelick/motion-primitives>, under the MIT License:
//
// Copyright (c) 2024 ibelick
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
