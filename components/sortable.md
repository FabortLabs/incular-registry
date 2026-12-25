# Sortable

A list the user puts in order, by dragging or with the arrow keys.

```sh
cargo incular add sortable
```

- Works with incular 0.1.6
- Also adds: icon, pressable, theme

## Usage

```rust
use crate::ui::{sortable::Sortable, theme::Theme};
use incular::prelude::*;

pub fn preview() -> Widget {
    let tasks = ["Write the outline", "Draw the figures", "Ask for a review"];
    let tasks = Signal::new(tasks.map(String::from).to_vec());
    let list = Sortable::new("Tasks", tasks, String::clone, |task| {
        let task = task.clone();
        Builder::new(move |context| {
            let color = Theme::of(context).foreground;
            Text::new(task.clone()).style(Theme::text(color)).into()
        })
        .into()
    });
    SizedBox::new().width(320.0).child(list).into()
}
```

## ui/sortable.rs

```rust
//! A list the user puts in order, by dragging or with the arrow keys.

use super::{
    icon::{Glyph, icon},
    pressable::Pressable,
    theme::Theme,
};
use incular::{
    config::{Clip, StackFit},
    prelude::*,
    widgets::{DragDropContext, DragTarget, Draggable},
};
use std::{cell::RefCell, rc::Rc};

type Describe<T> = Rc<dyn Fn(&T) -> String>;
type Draw<T> = Rc<dyn Fn(&T) -> Widget>;
type Callback<T> = Rc<dyn Fn(Vec<T>)>;

/// Items in an order the user can change, bound to a signal you own.
#[derive(Clone)]
pub struct Sortable<T: 'static> {
    label: String,
    items: Signal<Vec<T>>,
    name: Describe<T>,
    draw: Draw<T>,
    by_grip: bool,
    on_change: Option<Callback<T>>,
}

/// The state one mounted list keeps between builds.
struct Local {
    drag: DragDropContext<usize>,
    /// One for the grip in each place, whatever item is there.
    grips: RefCell<Vec<FocusNode>>,
}

impl<T: Clone + PartialEq + 'static> Sortable<T> {
    /// `label` is the accessible name of the list, `name` that of an item,
    /// and `draw` returns what an item shows.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        items: Signal<Vec<T>>,
        name: impl Fn(&T) -> String + 'static,
        draw: impl Fn(&T) -> Widget + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            items,
            name: Rc::new(name),
            draw: Rc::new(draw),
            by_grip: false,
            on_change: None,
        }
    }

    /// Whether only the grip moves an item, not the rest of its row. Items with
    /// text fields need it.
    #[must_use]
    pub fn by_grip(mut self, by_grip: bool) -> Self {
        self.by_grip = by_grip;
        self
    }

    /// Called with the items in their new order after the user changes it.
    #[must_use]
    pub fn on_change(mut self, callback: impl Fn(Vec<T>) + 'static) -> Self {
        self.on_change = Some(Rc::new(callback));
        self
    }

    fn relocate(&self, from: usize, to: usize) {
        let mut items = self.items.get_untracked();
        if from == to || from.max(to) >= items.len() {
            return;
        }
        let item = items.remove(from);
        items.insert(to, item);
        self.items.set(items.clone());
        if let Some(on_change) = &self.on_change {
            on_change(items);
        }
    }

    fn row(
        &self,
        theme: &Theme,
        local: &Local,
        grips: &[FocusNode],
        index: usize,
        item: &T,
    ) -> Widget {
        let count = grips.len();
        let (list, nodes) = (self.clone(), grips.to_vec());
        let place = format!("{} of {count}", index + 1);
        let handle = grip(&(self.name)(item), place, move |event| {
            let to = match event.code {
                Code::ArrowUp => index.checked_sub(1),
                Code::ArrowDown => Some(index + 1).filter(|to| *to < count),
                Code::Home => Some(0),
                Code::End => count.checked_sub(1),
                _ => return false,
            };
            if let Some(to) = to {
                // Focus goes along with the item.
                nodes[to].request_focus();
                list.relocate(index, to);
            }
            true
        })
        .focus_node(grips[index].clone());
        let (theme, content) = (*theme, (self.draw)(item));
        let row = card(&theme, handle.clone(), content.clone());
        let (list, context) = (self.clone(), local.drag.clone());
        LayoutBuilder::new(move |_, constraints| {
            let width = constraints.max_width();
            let lifted = Container::new()
                .width(width)
                .decoration(theme.popover_decoration())
                .child(row.clone());
            let drag = |child: Widget| {
                Draggable::new(context.clone(), index, child.clone())
                    .axis(Axis::Vertical)
                    .affinity(Axis::Vertical)
                    .feedback_widget(lifted.clone())
                    .child_when_dragging(Opacity::new(0.4, child))
            };
            let source: Widget = if list.by_grip {
                card(&theme, drag(handle.clone().into()), content.clone())
            } else {
                drag(row.clone()).into()
            };
            let list = list.clone();
            DragTarget::builder(context.clone(), move |coming, _| {
                let edge = coming.first().map(|from| {
                    if *from < index {
                        Edge::After
                    } else {
                        Edge::Before
                    }
                });
                landing(&theme, source.clone(), edge)
            })
            .on_will_accept(move |from| from != index)
            .on_drop(move |from| list.relocate(from, index))
            .into()
        })
        .into()
    }

    fn build(&self, local: &Local, theme: &Theme) -> Widget {
        let items = self.items.get();
        let grips = {
            let mut grips = local.grips.borrow_mut();
            grips.resize_with(items.len(), FocusNode::new);
            grips.clone()
        };
        let rows = items
            .iter()
            .enumerate()
            .map(|(index, item)| self.row(theme, local, &grips, index, item));
        let list = Column::new(rows)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(GAP);
        Semantics::new(list)
            .role(SemanticRole::List)
            .label(self.label.clone())
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }
}

/// The space between rows, where the line shows.
pub const GAP: f32 = 8.0;

/// Which side of an item another will land on.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Edge {
    Before,
    After,
}

/// Draws a line beside `child` where a dragged item will land.
#[must_use]
pub fn landing(theme: &Theme, child: Widget, edge: Option<Edge>) -> Widget {
    let mut layers = vec![child];
    layers.extend(edge.map(|edge| {
        let line = Container::new().height(2.0).color(theme.ring);
        let line = Positioned::new(IgnorePointer::new(line))
            .left(0.0)
            .right(0.0);
        let outside = -GAP / 2.0 - 1.0;
        match edge {
            Edge::Before => line.top(outside),
            Edge::After => line.bottom(outside),
        }
        .into()
    }));
    Stack::new(layers)
        .fit(StackFit::Passthrough)
        .clip_behavior(Clip::None)
        .into()
}

/// The handle that moves the item called `name`. It says its `place` and
/// takes the arrow keys.
#[must_use]
pub fn grip(
    name: &str,
    place: String,
    on_key: impl Fn(&KeyboardEvent) -> bool + 'static,
) -> Pressable {
    Pressable::new(format!("Move {name}"), |theme, state| {
        let color = if state.hovered || state.pressed {
            theme.foreground
        } else {
            theme.muted_foreground
        };
        Container::new()
            .width(24.0)
            .height(24.0)
            .alignment(Alignment::CENTER)
            .child(icon(Glyph::Grip, 16.0, color))
            .into()
    })
    .radius(4.0)
    .semantics(move |semantics| semantics.value(place.clone()))
    .on_key(on_key)
}

/// An item with the handle that moves it.
#[must_use]
pub fn card(theme: &Theme, handle: impl Into<Widget>, content: Widget) -> Widget {
    let row = Row::new([handle.into(), Widget::from(Expanded::new(content))]).spacing(8.0);
    Container::new()
        .padding(EdgeInsets::symmetric(8.0, 8.0))
        .decoration(
            BoxDecoration::new()
                .color(theme.card)
                .border(Border::new(1.0, theme.border))
                .border_radius(BorderRadius::circular(theme.radius)),
        )
        .child(row)
        .into()
}

impl<T: Clone + PartialEq + 'static> From<Sortable<T>> for Widget {
    fn from(value: Sortable<T>) -> Self {
        Self::with_mounted_value(
            || Local {
                drag: DragDropContext::new(),
                grips: RefCell::default(),
            },
            move |local, context| value.build(local, &Theme::of(context)),
        )
    }
}
```
