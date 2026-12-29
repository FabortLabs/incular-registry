# Rating

A rating of one to five stars.

```sh
cargo incular add rating
```

- Works with incular 0.1.6
- Also adds: icon, pressable, roving, roving_group, theme

## Usage

```rust
use crate::ui::rating::Rating;
use incular::prelude::*;

pub fn preview() -> Widget {
    Rating::new("Your rating", Signal::new(3)).into()
}
```

## Examples

### Read only

```rust
use crate::ui::rating::Rating;
use incular::prelude::*;

pub fn read_only() -> Widget {
    Rating::new("Average rating", Signal::new(4))
        .read_only(true)
        .into()
}
```

### Disabled

```rust
use crate::ui::rating::Rating;
use incular::prelude::*;

pub fn disabled() -> Widget {
    Rating::new("Service", Signal::new(2)).enabled(false).into()
}
```

## ui/rating.rs

```rust
//! A rating of one to five stars.

use super::{
    icon::{Glyph, icon},
    pressable::Pressable,
    roving::Direction,
    roving_group::{Choice, RovingGroup},
    theme::Theme,
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::rc::Rc;

const STARS: u8 = 5;
const SIZE: f32 = 24.0;

/// Stars bound to a signal you own. Zero is no rating yet.
#[derive(Clone)]
pub struct Rating {
    label: String,
    stars: Signal<u8>,
    enabled: bool,
    read_only: bool,
    on_change: Option<Rc<dyn Fn(u8)>>,
}

impl Rating {
    /// `label` is the accessible name; it is not drawn.
    #[must_use]
    pub fn new(label: impl Into<String>, stars: Signal<u8>) -> Self {
        Self {
            label: label.into(),
            stars,
            enabled: true,
            read_only: false,
            on_change: None,
        }
    }

    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Only shows the rating, as a picture.
    #[must_use]
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// Called with the new number of stars after the user picks it.
    #[must_use]
    pub fn on_change(mut self, callback: impl Fn(u8) + 'static) -> Self {
        self.on_change = Some(Rc::new(callback));
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let stars = self.stars.get().min(STARS);
        if self.read_only {
            let row = Row::new((1..=STARS).map(|star| draw(theme, star <= stars, false)))
                .main_axis_size(MainAxisSize::Min);
            return Semantics::new(ExcludeSemantics::new(row))
                .role(SemanticRole::Image)
                .label(format!("{}: {stars} of {STARS}", self.label))
                .into();
        }
        let choices = (1..=STARS).map(|star| {
            let (signal, on_change) = (self.stars.clone(), self.on_change.clone());
            Choice {
                enabled: self.enabled,
                control: Rc::new(move |selected| control(star, star <= stars, selected)),
                on_select: Rc::new(move || {
                    signal.set(star);
                    if let Some(on_change) = &on_change {
                        on_change(star);
                    }
                }),
            }
        });
        let selected = stars.checked_sub(1).map(usize::from);
        let group = RovingGroup::new(Direction::Horizontal, choices, selected, |stars| {
            Row::new(stars).main_axis_size(MainAxisSize::Min).into()
        });
        Semantics::new(group)
            .role(SemanticRole::RadioGroup)
            .label(self.label.clone())
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }
}

fn control(star: u8, filled: bool, selected: bool) -> Pressable {
    let label = if star == 1 {
        "1 star".to_owned()
    } else {
        format!("{star} stars")
    };
    Pressable::new(label, move |theme, state| {
        let star = draw(theme, filled, state.hovered);
        Opacity::new(if state.enabled { 1.0 } else { 0.5 }, star).into()
    })
    .radius(4.0)
    .semantics(move |semantics| semantics.role(SemanticRole::Radio).checked(selected))
}

fn draw(theme: &Theme, filled: bool, hovered: bool) -> Widget {
    let (glyph, color) = match (filled, hovered) {
        (true, _) => (Glyph::StarFilled, theme.primary),
        (false, true) => (Glyph::Star, theme.primary),
        (false, false) => (Glyph::Star, theme.input),
    };
    Container::new()
        .padding(EdgeInsets::all(2.0))
        .child(icon(glyph, SIZE, color))
        .into()
}

impl From<Rating> for Widget {
    fn from(value: Rating) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}
```
