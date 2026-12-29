# Menubar

A row of menus across the top of an app.

```sh
cargo incular add menubar
```

- Works with incular 0.1.6
- Also adds: list_popup, menu, pressable, roving, theme

## Usage

```rust
use crate::ui::{
    menu::{MenuEntry, MenuItem},
    menubar::{Menubar, MenubarMenu},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Menubar::new(
        "Main menu",
        [
            MenubarMenu::new(
                "File",
                [
                    MenuItem::new("New window", || {}).shortcut("Ctrl+N").into(),
                    MenuItem::new("Open", || {}).shortcut("Ctrl+O").into(),
                    MenuEntry::Separator,
                    MenuItem::new("Print", || {}).shortcut("Ctrl+P").into(),
                ],
            ),
            MenubarMenu::new(
                "Edit",
                [
                    MenuItem::new("Undo", || {}).shortcut("Ctrl+Z"),
                    MenuItem::new("Redo", || {}).enabled(false),
                ],
            ),
            MenubarMenu::new(
                "View",
                [MenuItem::new("Full screen", || {}).shortcut("F11")],
            ),
        ],
    )
    .into()
}
```

## ui/menubar.rs

```rust
//! A row of menus across the top of an app.

use super::{
    list_popup::{List, ListRow, ListState},
    menu::MenuEntry,
    pressable::{Interaction, Pressable},
    roving::{Direction, step},
    theme::Theme,
};
use incular::{prelude::*, widgets::BuildContext};
use std::{cell::RefCell, rc::Rc};

/// One menu of a [`Menubar`].
#[derive(Clone)]
pub struct MenubarMenu {
    label: String,
    list: List,
}

impl MenubarMenu {
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        entries: impl IntoIterator<Item = impl Into<MenuEntry>>,
    ) -> Self {
        Self {
            label: label.into(),
            list: List::new(entries.into_iter().map(|entry| ListRow::from(entry.into()))),
        }
    }
}

/// Menus side by side, with one Tab stop. Left and Right move between them,
/// and open the next menu when one is open.
#[derive(Clone)]
pub struct Menubar {
    label: String,
    menus: Rc<[MenubarMenu]>,
}

/// The state one mounted menu bar keeps between builds.
struct Local {
    states: RefCell<Vec<ListState>>,
    /// The menu Tab goes to: the last one used.
    current: Signal<usize>,
}

impl Menubar {
    /// `label` is the accessible name.
    #[must_use]
    pub fn new(label: impl Into<String>, menus: impl IntoIterator<Item = MenubarMenu>) -> Self {
        Self {
            label: label.into(),
            menus: menus.into_iter().collect(),
        }
    }

    fn build(&self, local: &Local, context: &BuildContext<'_>) -> Widget {
        let theme = Theme::of(context);
        let text = Directionality::maybe_of(context).unwrap_or_default();
        let states: Rc<[ListState]> = {
            let mut states = local.states.borrow_mut();
            states.resize_with(self.menus.len(), ListState::default);
            states.iter().cloned().collect()
        };
        let stop = local.current.get().min(self.menus.len().saturating_sub(1));
        let names = self.menus.iter().enumerate().map(|(index, menu)| {
            let state = &states[index];
            let open = state.open.get();
            let label = menu.label.clone();
            let (bar, all, current) = (self.clone(), states.clone(), local.current.clone());
            let name = Pressable::new(menu.label.clone(), move |theme, interaction| {
                draw(theme, &label, interaction, open)
            })
            .radius(theme.radius - 2.0)
            .skip_traversal(index != stop)
            .semantics(|semantics| semantics.role(SemanticRole::MenuItem))
            .on_key(move |event| bar.on_key(&all, &current, index, text, event));
            menu.list.trigger(state, name, context)
        });
        Semantics::new(
            Container::new()
                .padding(EdgeInsets::all(4.0))
                .decoration(
                    BoxDecoration::new()
                        .color(theme.background)
                        .border(Border::new(1.0, theme.border))
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(
                    Row::new(names)
                        .main_axis_size(MainAxisSize::Min)
                        .spacing(4.0),
                ),
        )
        .role(SemanticRole::MenuBar)
        .label(self.label.clone())
        .container(true)
        .explicit_child_nodes(true)
        .into()
    }

    fn on_key(
        &self,
        states: &[ListState],
        current: &Signal<usize>,
        index: usize,
        text: TextDirection,
        event: &KeyboardEvent,
    ) -> bool {
        let open = states[index].controller.is_open();
        let sideways = matches!(event.code, Code::ArrowLeft | Code::ArrowRight);
        // In an open menu, Home and End move through its items.
        if open && !sideways {
            return self.menus[index].list.on_key(&states[index], event);
        }
        let enabled = vec![true; states.len()];
        let next = step(
            event.code,
            Some(index),
            &enabled,
            Direction::Horizontal,
            text,
        );
        let Some(next) = next else {
            return self.menus[index].list.on_key(&states[index], event);
        };
        current.set(next);
        if open {
            states[index].controller.close();
            let list = &self.menus[next].list;
            list.open(&states[next], list.first(), None);
        } else {
            states[next].focus.request_focus();
        }
        true
    }
}

fn draw(theme: &Theme, label: &str, state: Interaction, open: bool) -> Widget {
    let (fill, text) = if open || state.hovered {
        (theme.accent, theme.accent_foreground)
    } else {
        (Color::TRANSPARENT, theme.foreground)
    };
    Container::new()
        .padding(EdgeInsets::symmetric(12.0, 4.0))
        .decoration(
            BoxDecoration::new()
                .color(fill)
                .border_radius(BorderRadius::circular(theme.radius - 2.0)),
        )
        .child(
            Text::new(label)
                .style(Theme::label(text))
                .max_lines(Some(1)),
        )
        .into()
}

impl From<Menubar> for Widget {
    fn from(value: Menubar) -> Self {
        Self::with_mounted_value_and_deactivate(
            || Local {
                states: RefCell::default(),
                current: Signal::new(0),
            },
            move |local, context| value.build(local, context),
            |local| {
                for state in local.states.borrow().iter() {
                    state.controller.close();
                }
            },
        )
    }
}
```
