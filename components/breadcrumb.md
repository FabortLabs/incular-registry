# Breadcrumb

The path to the current page, with a link to each page above it.

```sh
cargo incular add breadcrumb
```

- Works with incular 0.1.6
- Also adds: icon, pressable, theme

## Usage

```rust
use crate::ui::breadcrumb::Breadcrumb;
use incular::prelude::*;

pub fn preview() -> Widget {
    Breadcrumb::new("Breadcrumb", "Billing")
        .link("Home", || {})
        .link("Settings", || {})
        .into()
}
```

## Examples

### Long paths

They wrap where there is no more room.

```rust
use crate::ui::breadcrumb::Breadcrumb;
use incular::prelude::*;

pub fn long() -> Widget {
    let path = Breadcrumb::new("Path", "Marketing plan")
        .link("Documents", || {})
        .link("Projects", || {})
        .link("Website", || {})
        .link("Spring campaign", || {});
    SizedBox::new().width(300.0).child(path).into()
}
```

## ui/breadcrumb.rs

```rust
//! The path to the current page, with a link to each page above it.

use super::{
    icon::{Glyph, icon},
    pressable::Pressable,
    theme::Theme,
};
use incular::{prelude::*, widgets::BuildContext};
use std::rc::Rc;

/// A page above the current one.
#[derive(Clone)]
struct Crumb {
    label: String,
    on_press: Rc<dyn Fn()>,
}

/// Links that wrap onto more lines when there is no room.
#[derive(Clone)]
pub struct Breadcrumb {
    label: String,
    current: String,
    crumbs: Vec<Crumb>,
}

impl Breadcrumb {
    /// `label` is the accessible name of the path, such as "Breadcrumb".
    /// `current` is the page the user is on.
    #[must_use]
    pub fn new(label: impl Into<String>, current: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            current: current.into(),
            crumbs: Vec::new(),
        }
    }

    /// Adds a link to a page above, the topmost first.
    #[must_use]
    pub fn link(mut self, label: impl Into<String>, on_press: impl Fn() + 'static) -> Self {
        self.crumbs.push(Crumb {
            label: label.into(),
            on_press: Rc::new(on_press),
        });
        self
    }

    fn build(&self, context: &BuildContext<'_>) -> Widget {
        let theme = Theme::of(context);
        let glyph = match Directionality::maybe_of(context).unwrap_or_default() {
            TextDirection::Ltr => Glyph::ChevronRight,
            TextDirection::Rtl => Glyph::ChevronLeft,
        };
        let mut children: Vec<Widget> = Vec::new();
        for crumb in &self.crumbs {
            children.push(link(crumb));
            children.push(icon(glyph, 14.0, theme.muted_foreground));
        }
        children.push(
            text(&self.current)
                .style(Theme::text(theme.foreground))
                .into(),
        );
        let path = Wrap::new(children)
            .spacing(6.0)
            .run_spacing(4.0)
            .cross_axis_alignment(WrapCrossAlignment::Center);
        Semantics::new(path)
            .role(SemanticRole::Navigation)
            .label(self.label.clone())
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }
}

fn text(label: &str) -> Text {
    Text::new(label).max_lines(Some(1))
}

fn link(crumb: &Crumb) -> Widget {
    let (label, on_press) = (crumb.label.clone(), crumb.on_press.clone());
    Pressable::new(crumb.label.clone(), move |theme, state| {
        let color = if state.hovered {
            theme.foreground
        } else {
            theme.muted_foreground
        };
        // Tall and wide enough to tap.
        Container::new()
            .constraints(Constraints::new(24.0, f32::INFINITY, 24.0, f32::INFINITY))
            .padding(EdgeInsets::symmetric(0.0, 2.0))
            .child(text(&label).style(Theme::text(color)))
            .into()
    })
    .radius(4.0)
    .semantics(|semantics| semantics.role(SemanticRole::Link))
    .on_press(move || on_press())
    .into()
}

impl From<Breadcrumb> for Widget {
    fn from(value: Breadcrumb) -> Self {
        Builder::new(move |context| value.build(context)).into()
    }
}
```
