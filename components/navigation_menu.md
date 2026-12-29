# Navigation menu

The main links of a site, some of them in panels with descriptions.

```sh
cargo incular add navigation_menu
```

- Works with incular 0.1.6
- Also adds: button, icon, popover, pressable, theme

## Usage

```rust
use crate::ui::navigation_menu::{NavigationItem, NavigationLink, NavigationMenu};
use incular::prelude::*;

pub fn preview() -> Widget {
    NavigationMenu::new(
        "Main",
        [
            NavigationItem::link("Home", || {}),
            NavigationItem::panel(
                "Products",
                [
                    NavigationLink::new("Editor", "Write and review together.", || {}),
                    NavigationLink::new("Boards", "Plan work and follow it.", || {}),
                    NavigationLink::new("Forms", "Ask people and collect answers.", || {}),
                ],
            ),
            NavigationItem::link("Pricing", || {}),
        ],
    )
    .into()
}
```

## ui/navigation_menu.rs

```rust
//! The main links of a site, some of them in panels with descriptions.

use super::{
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    popover::{Popover, PopoverHandle},
    pressable::Pressable,
    theme::Theme,
};
use incular::prelude::*;
use std::rc::Rc;

/// A link in a panel of a [`NavigationMenu`].
#[derive(Clone)]
pub struct NavigationLink {
    label: String,
    description: String,
    on_open: Rc<dyn Fn()>,
}

impl NavigationLink {
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        description: impl Into<String>,
        on_open: impl Fn() + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            description: description.into(),
            on_open: Rc::new(on_open),
        }
    }

    fn build(&self, panel: &PopoverHandle) -> Widget {
        let (label, description) = (self.label.clone(), self.description.clone());
        let (panel, on_open) = (panel.clone(), self.on_open.clone());
        let hint = self.description.clone();
        Pressable::new(self.label.clone(), move |theme, state| {
            let fill = if state.hovered {
                theme.accent
            } else {
                Color::TRANSPARENT
            };
            let text = [
                Text::new(label.clone()).style(Theme::label(theme.popover_foreground)),
                Text::new(description.clone()).style(Theme::small(theme.muted_foreground)),
            ];
            Container::new()
                .padding(EdgeInsets::all(8.0))
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(
                    Column::new(text)
                        .main_axis_size(MainAxisSize::Min)
                        .cross_axis_alignment(CrossAxisAlignment::Stretch)
                        .spacing(2.0),
                )
                .into()
        })
        .semantics(move |semantics| semantics.role(SemanticRole::Link).hint(hint.clone()))
        .on_press(move || {
            panel.close();
            on_open();
        })
        .into()
    }
}

/// One entry of a [`NavigationMenu`].
#[derive(Clone)]
pub struct NavigationItem {
    label: String,
    opens: Opens,
}

#[derive(Clone)]
enum Opens {
    Page(Rc<dyn Fn()>),
    Panel(Rc<[NavigationLink]>),
}

impl NavigationItem {
    /// A link that calls `on_open`, which goes to the page.
    #[must_use]
    pub fn link(label: impl Into<String>, on_open: impl Fn() + 'static) -> Self {
        Self {
            label: label.into(),
            opens: Opens::Page(Rc::new(on_open)),
        }
    }

    /// A button that opens a panel of links.
    #[must_use]
    pub fn panel(
        label: impl Into<String>,
        links: impl IntoIterator<Item = NavigationLink>,
    ) -> Self {
        Self {
            label: label.into(),
            opens: Opens::Panel(links.into_iter().collect()),
        }
    }

    fn build(&self) -> Widget {
        let button = Button::new(self.label.clone()).variant(ButtonVariant::Ghost);
        match &self.opens {
            Opens::Page(on_open) => {
                let on_open = on_open.clone();
                button
                    .into_pressable()
                    .semantics(|semantics| semantics.role(SemanticRole::Link))
                    .on_press(move || on_open())
                    .into()
            }
            Opens::Panel(links) => {
                let links = links.clone();
                Popover::new(
                    button.trailing(|color| icon(Glyph::ChevronDown, 14.0, color)),
                    move |_, panel| {
                        Container::new()
                            .width(260.0)
                            .child(
                                Column::new(links.iter().map(|link| link.build(panel)))
                                    .main_axis_size(MainAxisSize::Min)
                                    .cross_axis_alignment(CrossAxisAlignment::Stretch)
                                    .spacing(4.0),
                            )
                            .into()
                    },
                )
                .into()
            }
        }
    }
}

/// A row of links and of buttons that open panels of links.
///
/// The app does the navigation: each link calls back.
#[derive(Clone)]
pub struct NavigationMenu {
    label: String,
    items: Vec<NavigationItem>,
}

impl NavigationMenu {
    /// `label` is the accessible name.
    #[must_use]
    pub fn new(label: impl Into<String>, items: impl IntoIterator<Item = NavigationItem>) -> Self {
        Self {
            label: label.into(),
            items: items.into_iter().collect(),
        }
    }
}

impl From<NavigationMenu> for Widget {
    fn from(value: NavigationMenu) -> Self {
        Semantics::new(
            Row::new(value.items.iter().map(NavigationItem::build))
                .main_axis_size(MainAxisSize::Min)
                .spacing(4.0),
        )
        .role(SemanticRole::Navigation)
        .label(value.label)
        .container(true)
        .explicit_child_nodes(true)
        .into()
    }
}
```
