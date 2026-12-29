# Collapsible

A heading that shows and hides the content under it.

```sh
cargo incular add collapsible
```

- Works with incular 0.1.6
- Also adds: icon, pressable, theme

## Usage

```rust
use crate::ui::{collapsible::Collapsible, theme::Theme};
use incular::prelude::*;

pub fn preview() -> Widget {
    let open = Signal::new(true);
    Collapsible::new("Advanced settings", open, || {
        Builder::new(|context| {
            Text::new("These change how the project is built. Most projects never need them.")
                .style(Theme::text(Theme::of(context).muted_foreground))
                .into()
        })
        .into()
    })
    .into()
}
```

## Examples

### Closed at first

```rust
use crate::ui::{badge::Badge, collapsible::Collapsible};
use incular::prelude::*;

pub fn closed() -> Widget {
    let open = Signal::new(false);
    Collapsible::new("Show the details", open, || {
        Badge::new("Here they are").into()
    })
    .into()
}
```

### Disabled

```rust
use crate::ui::collapsible::Collapsible;
use incular::prelude::*;

pub fn disabled() -> Widget {
    let open = Signal::new(false);
    Collapsible::new("Needs a paid plan", open, || SizedBox::shrink().into())
        .enabled(false)
        .into()
}
```

## ui/collapsible.rs

```rust
//! A heading that shows and hides the content under it.

use super::{
    icon::{Glyph, icon},
    pressable::{Interaction, Pressable},
    theme::Theme,
};
use incular::prelude::*;
use std::rc::Rc;

/// A section bound to a signal you own. It fills the width it is given.
#[derive(Clone)]
pub struct Collapsible {
    title: String,
    open: Signal<bool>,
    enabled: bool,
    content: Rc<dyn Fn() -> Widget>,
    on_change: Option<Rc<dyn Fn(bool)>>,
}

impl Collapsible {
    /// `content` is built while the section is open.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        open: Signal<bool>,
        content: impl Fn() -> Widget + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            open,
            enabled: true,
            content: Rc::new(content),
            on_change: None,
        }
    }

    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Called after the user opens or closes the section.
    #[must_use]
    pub fn on_change(mut self, callback: impl Fn(bool) + 'static) -> Self {
        self.on_change = Some(Rc::new(callback));
        self
    }
}

impl From<Collapsible> for Widget {
    fn from(value: Collapsible) -> Self {
        Builder::new(move |_| {
            let open = value.open.get();
            let (signal, on_change) = (value.open.clone(), value.on_change.clone());
            let trigger = trigger(&value.title, open)
                .enabled(value.enabled)
                .on_press(move || {
                    signal.set(!open);
                    if let Some(on_change) = &on_change {
                        on_change(!open);
                    }
                });
            section(trigger, open.then(|| (value.content)()))
        })
        .into()
    }
}

/// The button of a section, without what it does.
#[must_use]
pub fn trigger(title: &str, open: bool) -> Pressable {
    let text = title.to_owned();
    Pressable::new(title, move |theme, state| draw(theme, &text, open, state))
        .semantics(move |semantics| semantics.expanded(open))
}

/// A trigger with the content under it when open.
#[must_use]
pub fn section(trigger: Pressable, content: Option<Widget>) -> Widget {
    let content = content.map(|content| {
        Container::new()
            .padding(EdgeInsets::only(0.0, 4.0, 0.0, 16.0))
            .child(content)
            .into()
    });
    let children: Vec<Widget> = std::iter::once(trigger.into()).chain(content).collect();
    Column::new(children)
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .into()
}

fn draw(theme: &Theme, title: &str, open: bool, state: Interaction) -> Widget {
    let mut style = Theme::label(theme.foreground);
    if state.hovered {
        style = style.decoration(TextDecoration::UNDERLINE);
    }
    let glyph = if open {
        Glyph::ChevronUp
    } else {
        Glyph::ChevronDown
    };
    let row = Row::new([
        Widget::from(Expanded::new(Text::new(title).style(style))),
        icon(glyph, 16.0, theme.muted_foreground),
    ])
    .spacing(12.0);
    let row = Container::new()
        .padding(EdgeInsets::symmetric(0.0, 12.0))
        .child(row);
    Opacity::new(if state.enabled { 1.0 } else { 0.5 }, row).into()
}
```
