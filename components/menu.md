# Menu

A dropdown menu of actions.

```sh
cargo incular add menu
```

- Works with incular 0.1.6
- Also adds: button, list_popup, popup, theme

## Usage

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    menu::{Menu, MenuEntry, MenuItem},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let trigger = Button::new("File")
        .variant(ButtonVariant::Outline)
        .trailing(|color| icon(Glyph::ChevronDown, 16.0, color));
    Menu::new(
        trigger,
        [
            MenuEntry::Label("Document".into()),
            MenuItem::new("Rename", || {}).shortcut("F2").into(),
            MenuItem::new("Duplicate", || {}).shortcut("Ctrl+D").into(),
            MenuItem::new("Share", || {}).enabled(false).into(),
            MenuEntry::Separator,
            MenuItem::new("Delete", || {}).destructive().into(),
        ],
    )
    .into()
}
```

## Examples

### Plain actions

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    menu::{Menu, MenuItem},
};
use incular::prelude::*;

pub fn basic() -> Widget {
    Menu::new(
        Button::new("Account").variant(ButtonVariant::Outline),
        [
            MenuItem::new("Profile", || {}),
            MenuItem::new("Billing", || {}),
            MenuItem::new("Sign out", || {}),
        ],
    )
    .into()
}
```

### Shortcuts

It only shows them: your app listens for the keys.

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    menu::{Menu, MenuItem},
};
use incular::prelude::*;

pub fn shortcuts() -> Widget {
    Menu::new(
        Button::new("Edit").variant(ButtonVariant::Outline),
        [
            MenuItem::new("Undo", || {}).shortcut("Ctrl+Z"),
            MenuItem::new("Redo", || {}).shortcut("Ctrl+Y"),
        ],
    )
    .into()
}
```

### Aligned to the end

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    menu::{Menu, MenuItem},
    popup::PopupAlign,
};
use incular::prelude::*;

pub fn aligned() -> Widget {
    Menu::new(
        Button::icon("More", |color| icon(Glyph::Ellipsis, 16.0, color))
            .variant(ButtonVariant::Outline),
        [
            MenuItem::new("Rename", || {}),
            MenuItem::new("Delete", || {}).destructive(),
        ],
    )
    .align(PopupAlign::End)
    .into()
}
```

## ui/menu.rs

```rust
//! A dropdown menu of actions.

use super::{
    button::Button,
    list_popup::{ListItem, ListPopup, ListRow},
    popup::PopupAlign,
    theme::Theme,
};
use incular::prelude::*;
use std::rc::Rc;

/// An action in a [`Menu`].
#[derive(Clone)]
pub struct MenuItem {
    label: String,
    shortcut: Option<String>,
    enabled: bool,
    destructive: bool,
    on_select: Rc<dyn Fn()>,
}

impl MenuItem {
    #[must_use]
    pub fn new(label: impl Into<String>, on_select: impl Fn() + 'static) -> Self {
        Self {
            label: label.into(),
            shortcut: None,
            enabled: true,
            destructive: false,
            on_select: Rc::new(on_select),
        }
    }

    /// Shows a shortcut on the right. The menu does not bind it.
    #[must_use]
    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Marks an action that deletes or cannot be undone.
    #[must_use]
    pub fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }

    fn draw(&self, theme: &Theme, highlighted: bool) -> Widget {
        let color = match (self.destructive, highlighted) {
            (true, _) => theme.destructive_text(),
            (false, true) => theme.accent_foreground,
            (false, false) => theme.popover_foreground,
        };
        let mut children: Vec<Widget> = vec![
            Text::new(self.label.clone())
                .style(Theme::text(color))
                .max_lines(Some(1))
                .into(),
        ];
        children.extend(self.shortcut.clone().map(|shortcut| {
            Text::new(shortcut)
                .style(Theme::small(theme.muted_foreground))
                .max_lines(Some(1))
                .into()
        }));
        Row::new(children)
            .main_axis_alignment(MainAxisAlignment::SpaceBetween)
            .spacing(32.0)
            .into()
    }
}

/// One line of a [`Menu`].
#[derive(Clone)]
pub enum MenuEntry {
    Item(MenuItem),
    /// A heading for the items under it.
    Label(String),
    Separator,
}

impl From<MenuItem> for MenuEntry {
    fn from(item: MenuItem) -> Self {
        Self::Item(item)
    }
}

impl From<MenuEntry> for ListRow {
    fn from(entry: MenuEntry) -> Self {
        match entry {
            MenuEntry::Item(item) => {
                let on_choose = item.on_select.clone();
                Self::Item(ListItem {
                    label: item.label.clone(),
                    enabled: item.enabled,
                    describe: Rc::new(|semantics| semantics.role(SemanticRole::MenuItem)),
                    draw: Rc::new(move |theme, highlighted| item.draw(theme, highlighted)),
                    on_choose,
                })
            }
            MenuEntry::Label(label) => Self::Fixed {
                height: 28.0,
                draw: Rc::new(move |theme| {
                    Container::new()
                        .padding(EdgeInsets::symmetric(8.0, 6.0))
                        .child(
                            Text::new(label.clone())
                                .style(
                                    Theme::small(theme.muted_foreground)
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .max_lines(Some(1)),
                        )
                        .into()
                }),
            },
            MenuEntry::Separator => Self::Fixed {
                height: 9.0,
                draw: Rc::new(|theme| {
                    Container::new()
                        .margin(EdgeInsets::symmetric(0.0, 4.0))
                        .color(theme.border)
                        .into()
                }),
            },
        }
    }
}

/// A button that opens a menu.
#[derive(Clone)]
pub struct Menu {
    trigger: Button,
    entries: Vec<MenuEntry>,
    align: PopupAlign,
}

impl Menu {
    /// `trigger` opens the menu; its own `on_press` is not called.
    #[must_use]
    pub fn new(trigger: Button, entries: impl IntoIterator<Item = impl Into<MenuEntry>>) -> Self {
        Self {
            trigger,
            entries: entries.into_iter().map(Into::into).collect(),
            align: PopupAlign::default(),
        }
    }

    #[must_use]
    pub fn align(mut self, align: PopupAlign) -> Self {
        self.align = align;
        self
    }
}

impl From<Menu> for Widget {
    fn from(value: Menu) -> Self {
        let trigger = value.trigger;
        ListPopup::new(
            move |_| trigger.clone().into_pressable(),
            value.entries.into_iter().map(ListRow::from),
        )
        .align(value.align)
        .into()
    }
}
```
