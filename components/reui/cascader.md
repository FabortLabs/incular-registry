# Cascader

A picker for choices inside choices: each column shows what is in the row chosen before it.

```sh
cargo incular add reui/cascader
```

- Works with incular 0.1.6
- Also adds: button, icon, popover, pressable, roving, scroll_area, theme

## Usage

```rust
use crate::ui::reui::cascader::{Cascader, Node};
use incular::prelude::*;

pub fn preview() -> Widget {
    let nodes = [
        Node::new("Clothing").children([
            Node::new("Shirts").children([Node::new("Linen"), Node::new("Flannel")]),
            Node::new("Shoes").children([Node::new("Boots"), Node::new("Trainers")]),
            Node::new("Hats"),
        ]),
        Node::new("Kitchen").children([Node::new("Pans"), Node::new("Knives")]),
        Node::new("Garden").children([Node::new("Pots"), Node::new("Seeds")]),
        Node::new("Gift cards"),
    ];
    Cascader::new("Category", nodes, Signal::new(None)).into()
}
```

## ui/reui/cascader.rs

```rust
//! A picker for choices inside choices: each column shows what is in the row
//! chosen before it.

use super::super::{
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    popover::{Popover, PopoverHandle},
    pressable::{Interaction, Pressable},
    roving::{Direction, step},
    scroll_area::ScrollArea,
    theme::Theme,
};
use incular::{prelude::*, widgets::BuildContext};
use std::{cell::RefCell, collections::HashMap, rc::Rc};

/// A choice, or a group of them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node {
    label: String,
    children: Vec<Self>,
    enabled: bool,
}

impl Node {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            children: Vec::new(),
            enabled: true,
        }
    }

    /// Makes it a group, which opens instead of being chosen.
    #[must_use]
    pub fn children(mut self, children: impl IntoIterator<Item = Self>) -> Self {
        self.children = children.into_iter().collect();
        self
    }

    #[must_use]
    pub const fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

/// Places in the groups on the way to a choice, the outermost first.
type Path = Vec<usize>;

/// The labels on the way to the choice are a signal you own.
#[derive(Clone)]
pub struct Cascader {
    label: String,
    nodes: Rc<[Node]>,
    chosen: Signal<Option<Vec<String>>>,
    placeholder: String,
}

struct Local {
    /// The way to the current row. The columns follow it.
    path: Signal<Path>,
    rows: RefCell<HashMap<Path, FocusNode>>,
}

impl Cascader {
    const COLUMN: f32 = 176.0;
    const HEIGHT: f32 = 232.0;

    /// `label` is what is chosen, such as "Category".
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        nodes: impl IntoIterator<Item = Node>,
        chosen: Signal<Option<Vec<String>>>,
    ) -> Self {
        Self {
            label: label.into(),
            nodes: nodes.into_iter().collect(),
            chosen,
            placeholder: "Choose".to_owned(),
        }
    }

    /// Shown until something is chosen.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// The rows of the column that `path` opens.
    fn column(&self, path: &[usize]) -> &[Node] {
        path.iter().fold(&self.nodes, |nodes, index| {
            nodes.get(*index).map_or(&[], |node| &node.children)
        })
    }

    /// The way to the chosen labels, or to the first row.
    fn start(&self) -> Path {
        let mut path = Path::new();
        for label in self.chosen.get_untracked().iter().flatten() {
            let found = self
                .column(&path)
                .iter()
                .position(|node| node.label == *label && node.enabled);
            let Some(index) = found else { break };
            path.push(index);
        }
        if path.is_empty() {
            path.extend(self.nodes.iter().position(|node| node.enabled));
        }
        path
    }

    fn labels(&self, path: &[usize]) -> Vec<String> {
        (0..path.len())
            .filter_map(|depth| self.column(&path[..depth]).get(path[depth]))
            .map(|node| node.label.clone())
            .collect()
    }

    fn press(&self, local: &Local, path: &Path, popover: &PopoverHandle) {
        let (last, parents) = path.split_last().unwrap_or((&0, &[]));
        let leaf = self
            .column(parents)
            .get(*last)
            .is_some_and(|node| node.children.is_empty());
        if leaf {
            self.chosen.set(Some(self.labels(path)));
            popover.close();
        } else {
            local.path.set(path.clone());
        }
    }

    fn on_key(
        &self,
        local: &Local,
        path: &[usize],
        text: TextDirection,
        event: &KeyboardEvent,
    ) -> bool {
        let Some((current, parents)) = path.split_last() else {
            return false;
        };
        let (into, out) = match text {
            TextDirection::Ltr => (Code::ArrowRight, Code::ArrowLeft),
            TextDirection::Rtl => (Code::ArrowLeft, Code::ArrowRight),
        };
        let next: Path = if event.code == into {
            // The column is there only once its row is the current one.
            let first = self.column(path).iter().position(|node| node.enabled);
            let open = local.path.get_untracked().starts_with(path);
            match first.filter(|_| open) {
                Some(first) => path.iter().copied().chain([first]).collect(),
                None => return false,
            }
        } else if event.code == out {
            if parents.is_empty() {
                return false;
            }
            parents.to_vec()
        } else {
            let column = self.column(parents);
            let enabled: Vec<bool> = column.iter().map(|node| node.enabled).collect();
            let vertical = Direction::Vertical;
            match step(event.code, Some(*current), &enabled, vertical, text) {
                Some(row) => parents.iter().copied().chain([row]).collect(),
                None => return false,
            }
        };
        local.focus(&next).request_focus();
        local.path.set(next);
        true
    }

    fn row(
        &self,
        local: &Rc<Local>,
        path: Path,
        node: &Node,
        text: TextDirection,
        popover: &PopoverHandle,
    ) -> Widget {
        let open = local.path.get();
        let look = Look {
            title: node.label.clone(),
            open: open.starts_with(&path),
            group: !node.children.is_empty(),
            chosen: self.chosen.get() == Some(self.labels(&path)),
            back: text == TextDirection::Rtl,
        };
        let (expanded, group, chosen) = (look.open, look.group, look.chosen);
        let (key, keyed, at) = (self.clone(), local.clone(), path.clone());
        let (press, pressed, popover) = (self.clone(), local.clone(), popover.clone());
        Pressable::new(node.label.clone(), move |theme, state| {
            look.draw(theme, state)
        })
        .enabled(node.enabled)
        .focus_node(local.focus(&path))
        // Tab stops at the current row alone.
        .skip_traversal(open != path)
        .semantics(move |semantics| {
            if group {
                semantics.expanded(expanded)
            } else {
                semantics.selected(chosen)
            }
        })
        .on_key(move |event| key.on_key(&keyed, &at, text, event))
        .on_press(move || press.press(&pressed, &path, &popover))
        .into()
    }

    fn panel(
        &self,
        local: &Rc<Local>,
        context: &BuildContext<'_>,
        popover: &PopoverHandle,
    ) -> Widget {
        let theme = Theme::of(context);
        let text = Directionality::maybe_of(context).unwrap_or_default();
        let path = local.path.get();
        let columns = (0..=path.len())
            .map(|depth| &path[..depth])
            .filter(|parents| !self.column(parents).is_empty());
        let columns = columns.enumerate().map(|(depth, parents)| {
            let rows = self.column(parents).iter().enumerate().map(|(row, node)| {
                let path = parents.iter().copied().chain([row]).collect();
                self.row(local, path, node, text, popover)
            });
            let rows = Column::new(rows)
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch);
            let name = self.labels(parents).pop();
            let list = Semantics::new(rows)
                .role(SemanticRole::List)
                .label(name.unwrap_or_else(|| self.label.clone()))
                .container(true)
                .explicit_child_nodes(true);
            let edge = if depth == 0 {
                Color::TRANSPARENT
            } else {
                theme.border
            };
            let column = Row::new([
                Widget::from(Container::new().width(1.0).color(edge)),
                Expanded::new(ScrollArea::new(Padding::new(EdgeInsets::all(4.0), list))).into(),
            ])
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
            SizedBox::new().width(Self::COLUMN).child(column)
        });
        let columns = Row::new(columns)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        SizedBox::new().height(Self::HEIGHT).child(columns).into()
    }

    fn build(&self, local: &Rc<Local>) -> Widget {
        let chosen = self.chosen.get();
        let shown = chosen.map_or_else(|| self.placeholder.clone(), |labels| labels.join(" / "));
        let trigger = Button::new(format!("{}: {shown}", self.label))
            .variant(ButtonVariant::Outline)
            .trailing(|color| icon(Glyph::ChevronDown, 16.0, color));
        let (this, open, opened) = (self.clone(), self.clone(), local.clone());
        let panel_local = local.clone();
        Popover::new(trigger, move |context, popover| {
            this.panel(&panel_local, context, popover)
        })
        .on_open(move || {
            opened.path.set(open.start());
        })
        .into()
    }
}

impl Local {
    fn focus(&self, path: &[usize]) -> FocusNode {
        self.rows
            .borrow_mut()
            .entry(path.to_vec())
            .or_default()
            .clone()
    }
}

/// How a row is drawn.
struct Look {
    title: String,
    /// Whether it is on the way to the current row.
    open: bool,
    group: bool,
    chosen: bool,
    /// Whether the next column is to the left.
    back: bool,
}

impl Look {
    fn draw(&self, theme: &Theme, state: Interaction) -> Widget {
        let (fill, content) = if self.open || state.hovered {
            (theme.accent, theme.accent_foreground)
        } else {
            (Color::TRANSPARENT, theme.popover_foreground)
        };
        let title = Text::new(self.title.clone())
            .style(Theme::text(content))
            .max_lines(Some(1))
            .overflow(TextOverflow::Ellipsis);
        let mut parts = vec![Widget::from(Expanded::new(title))];
        if self.group {
            let next = if self.back {
                Glyph::ChevronLeft
            } else {
                Glyph::ChevronRight
            };
            parts.push(icon(next, 14.0, theme.muted_foreground));
        } else if self.chosen {
            parts.push(icon(Glyph::Check, 14.0, content));
        }
        let row = Container::new()
            .height(32.0)
            .padding(EdgeInsets::symmetric(8.0, 0.0))
            .decoration(
                BoxDecoration::new()
                    .color(fill)
                    .border_radius(BorderRadius::circular(theme.radius - 4.0)),
            )
            .child(Row::new(parts).spacing(8.0));
        Opacity::new(if state.enabled { 1.0 } else { 0.5 }, row).into()
    }
}

impl From<Cascader> for Widget {
    fn from(value: Cascader) -> Self {
        Self::with_mounted_value(
            || {
                Rc::new(Local {
                    path: Signal::new(Path::new()),
                    rows: RefCell::default(),
                })
            },
            move |local, _| value.build(local),
        )
    }
}

// Adapted from ReUI, <https://github.com/keenthemes/reui>, under the MIT License:
//
// Copyright (c) 2025 Keenthemes Inc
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
