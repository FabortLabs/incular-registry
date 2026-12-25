# Marker

A quiet line between messages: a date, a status or what an assistant did.

```sh
cargo incular add marker
```

- Works with incular 0.1.6
- Also adds: letters, pressable, theme

## Usage

```rust
use crate::ui::{icons::lucide, marker::Marker, vector::vector};
use incular::prelude::*;

pub fn preview() -> Widget {
    Marker::new("Read 4 files and ran the tests")
        .icon(|color| vector(lucide::SEARCH, 16.0, color))
        .into()
}
```

Its icons: `cargo incular add icons/lucide/search`

## Examples

### Separator

Divides what is above from what is below.

```rust
use crate::ui::marker::{Marker, MarkerVariant};
use incular::prelude::*;

pub fn separator() -> Widget {
    Marker::new("Today")
        .variant(MarkerVariant::Separator)
        .into()
}
```

### Border

```rust
use crate::ui::{
    icons::lucide, marker::{Marker, MarkerVariant},
    vector::vector,
};
use incular::prelude::*;

pub fn border() -> Widget {
    Marker::new("Ada joined the conversation")
        .icon(|color| vector(lucide::USER_PLUS, 16.0, color))
        .variant(MarkerVariant::Border)
        .into()
}
```

Its icons: `cargo incular add icons/lucide/user-plus`

### Busy

For something that goes on now.

```rust
use crate::ui::marker::Marker;
use incular::prelude::*;

pub fn busy() -> Widget {
    Marker::new("Looking through the archive").busy(true).into()
}
```

### Pressable

```rust
use crate::ui::{icons::lucide, marker::Marker, vector::vector};
use incular::prelude::*;

pub fn pressable() -> Widget {
    Marker::new("Switched to the branch fix-login")
        .icon(|color| vector(lucide::GIT_BRANCH, 16.0, color))
        .on_press(|| {})
        .into()
}
```

Its icons: `cargo incular add icons/lucide/git-branch`

## ui/marker.rs

```rust
//! A quiet line between messages: a date, a status or what an assistant did.

use super::{
    letters::shimmer,
    pressable::{Interaction, Pressable},
    theme::Theme,
};
use incular::prelude::*;
use std::{rc::Rc, time::Duration};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum MarkerVariant {
    #[default]
    Plain,
    /// In the middle of a line, to divide what is above from what is below.
    Separator,
    /// With a line under it.
    Border,
}

type Icon = Rc<dyn Fn(Color) -> Widget>;

#[derive(Clone)]
pub struct Marker {
    text: String,
    icon: Option<Icon>,
    variant: MarkerVariant,
    busy: bool,
    on_press: Option<Rc<dyn Fn()>>,
}

impl Marker {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            icon: None,
            variant: MarkerVariant::default(),
            busy: false,
            on_press: None,
        }
    }

    /// An icon before the text, 16 wide.
    #[must_use]
    pub fn icon(mut self, icon: impl Fn(Color) -> Widget + 'static) -> Self {
        self.icon = Some(Rc::new(icon));
        self
    }

    #[must_use]
    pub fn variant(mut self, variant: MarkerVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Lets a light pass over the text, for something that goes on.
    #[must_use]
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    /// Makes the text a button, to show more about it.
    #[must_use]
    pub fn on_press(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_press = Some(Rc::new(callback));
        self
    }

    fn content(&self, theme: &Theme, state: Interaction) -> Widget {
        let color = if state.hovered {
            theme.foreground
        } else {
            theme.muted_foreground
        };
        let mut parts: Vec<Widget> = Vec::new();
        parts.extend(self.icon.as_ref().map(|icon| icon(color)));
        let text: Widget = if self.busy {
            let style = Theme::text(theme.muted_foreground);
            shimmer(&self.text, &style, theme.foreground, Duration::from_secs(2))
        } else {
            let mut style = Theme::text(color);
            if self.on_press.is_some() {
                style = style.decoration(TextDecoration::UNDERLINE);
            }
            Text::new(self.text.clone()).style(style).into()
        };
        parts.push(Flexible::new(text).into());
        Row::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .spacing(8.0)
            .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let content = self.on_press.clone().map_or_else(
            || self.content(theme, Interaction::default()),
            |on_press| {
                let drawn = self.clone();
                Pressable::new(self.text.clone(), move |theme, state| {
                    let content = drawn.content(theme, state);
                    // High enough to press with a finger.
                    Padding::new(EdgeInsets::symmetric(0.0, 2.0), content).into()
                })
                .radius(4.0)
                .on_press(move || on_press())
                .into()
            },
        );
        let line = || Expanded::new(Container::new().height(1.0).color(theme.border));
        match self.variant {
            MarkerVariant::Plain => Row::new([Flexible::new(content)]).into(),
            MarkerVariant::Separator => Row::new([line().into(), content, line().into()])
                .spacing(12.0)
                .into(),
            MarkerVariant::Border => Column::new([
                Row::new([Flexible::new(content)]).into(),
                Widget::from(Container::new().height(1.0).color(theme.border)),
            ])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(8.0)
            .into(),
        }
    }
}

impl From<Marker> for Widget {
    fn from(value: Marker) -> Self {
        Builder::new(move |context| {
            let marker = value.build(&Theme::of(context));
            if value.busy {
                Semantics::new(marker)
                    .role(SemanticRole::Status)
                    .busy(true)
                    .into()
            } else {
                marker
            }
        })
        .into()
    }
}
```
