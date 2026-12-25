# Accordion

A stack of titled sections, of which one or several can be open.

```sh
cargo incular add accordion
```

- Works with incular 0.1.6
- Also adds: collapsible, separator

## Usage

```rust
use crate::ui::{
    accordion::{Accordion, AccordionItem},
    theme::Theme,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let open = Signal::new(Some("shipping"));
    Accordion::single(
        open,
        [
            question(
                "shipping",
                "How long does shipping take?",
                "Two to four working days. We send a tracking link when your order leaves.",
            ),
            question(
                "returns",
                "Can I return an order?",
                "Yes, within 30 days of delivery.",
            ),
            question(
                "gift",
                "Do you wrap gifts?",
                "Yes. Choose gift wrapping at checkout.",
            ),
        ],
    )
    .into()
}

fn question(value: &'static str, title: &str, answer: &'static str) -> AccordionItem<&'static str> {
    AccordionItem::new(value, title, move || {
        Builder::new(move |context| {
            Text::new(answer)
                .style(Theme::text(Theme::of(context).muted_foreground))
                .into()
        })
        .into()
    })
}
```

## Examples

### Several at once

With `multiple`, opening one section leaves the others open.

```rust
use crate::ui::{
    accordion::{Accordion, AccordionItem},
    theme::Theme,
};
use incular::prelude::*;

fn question(value: &'static str, title: &str, answer: &'static str) -> AccordionItem<&'static str> {
    AccordionItem::new(value, title, move || {
        Builder::new(move |context| {
            Text::new(answer)
                .style(Theme::text(Theme::of(context).muted_foreground))
                .into()
        })
        .into()
    })
}

pub fn multiple() -> Widget {
    let open = Signal::new(vec!["email", "push"]);
    Accordion::multiple(
        open,
        [
            question("email", "Email", "We write when someone answers you."),
            question("push", "Push", "For what cannot wait, on this device."),
            question("digest", "Digest", "Every Monday, what you missed."),
        ],
    )
    .into()
}
```

### Disabled

A section that is not enabled stays as it is.

```rust
use crate::ui::{
    accordion::{Accordion, AccordionItem},
    theme::Theme,
};
use incular::prelude::*;

fn question(value: &'static str, title: &str, answer: &'static str) -> AccordionItem<&'static str> {
    AccordionItem::new(value, title, move || {
        Builder::new(move |context| {
            Text::new(answer)
                .style(Theme::text(Theme::of(context).muted_foreground))
                .into()
        })
        .into()
    })
}

pub fn disabled() -> Widget {
    Accordion::single(
        Signal::new(None),
        [
            question("plan", "Change your plan", "It starts next month."),
            question("team", "Invite your team", "").enabled(false),
        ],
    )
    .into()
}
```

## ui/accordion.rs

```rust
//! A stack of titled sections, of which one or several can be open.

use super::{
    collapsible::{section, trigger},
    separator::Separator,
};
use incular::prelude::*;
use std::rc::Rc;

/// One section of an [`Accordion`].
#[derive(Clone)]
pub struct AccordionItem<T> {
    value: T,
    title: String,
    enabled: bool,
    content: Rc<dyn Fn() -> Widget>,
}

impl<T> AccordionItem<T> {
    /// `content` is built while the section is open.
    #[must_use]
    pub fn new(value: T, title: impl Into<String>, content: impl Fn() -> Widget + 'static) -> Self {
        Self {
            value,
            title: title.into(),
            enabled: true,
            content: Rc::new(content),
        }
    }

    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

/// Which sections are open.
#[derive(Clone)]
enum Open<T> {
    Single(Signal<Option<T>>),
    Multiple(Signal<Vec<T>>),
}

impl<T: Clone + PartialEq + 'static> Open<T> {
    fn contains(&self, value: &T) -> bool {
        match self {
            Self::Single(open) => open.get().as_ref() == Some(value),
            Self::Multiple(open) => open.get().contains(value),
        }
    }

    fn toggle(&self, value: &T) {
        match self {
            Self::Single(open) => {
                let next = (open.get().as_ref() != Some(value)).then(|| value.clone());
                open.set(next);
            }
            Self::Multiple(open) => {
                let mut next = open.get();
                if next.contains(value) {
                    next.retain(|open| open != value);
                } else {
                    next.push(value.clone());
                }
                open.set(next);
            }
        }
    }
}

/// Sections bound to a signal you own. It fills the width it is given.
#[derive(Clone)]
pub struct Accordion<T> {
    open: Open<T>,
    items: Rc<[AccordionItem<T>]>,
}

impl<T: Clone + PartialEq + 'static> Accordion<T> {
    /// Opening a section closes the others.
    #[must_use]
    pub fn single(
        open: Signal<Option<T>>,
        items: impl IntoIterator<Item = AccordionItem<T>>,
    ) -> Self {
        Self {
            open: Open::Single(open),
            items: items.into_iter().collect(),
        }
    }

    /// Any number of sections can be open.
    #[must_use]
    pub fn multiple(
        open: Signal<Vec<T>>,
        items: impl IntoIterator<Item = AccordionItem<T>>,
    ) -> Self {
        Self {
            open: Open::Multiple(open),
            items: items.into_iter().collect(),
        }
    }

    fn build(&self) -> Widget {
        let sections = self.items.iter().flat_map(|item| {
            let open = self.open.contains(&item.value);
            let (state, value) = (self.open.clone(), item.value.clone());
            let trigger = trigger(&item.title, open)
                .enabled(item.enabled)
                .on_press(move || state.toggle(&value));
            [
                section(trigger, open.then(|| (item.content)())),
                Separator::horizontal().into(),
            ]
        });
        Column::new(sections)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .into()
    }
}

impl<T: Clone + PartialEq + 'static> From<Accordion<T>> for Widget {
    fn from(value: Accordion<T>) -> Self {
        Builder::new(move |_| value.build()).into()
    }
}
```
