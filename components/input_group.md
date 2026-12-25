# Input group

A text field with text, icons or buttons inside its frame.

```sh
cargo incular add input_group
```

- Works with incular 0.1.6
- Also adds: button, input, theme

## Usage

```rust
use crate::ui::{input::Input, input_group::{Addon, InputGroup}};
use incular::prelude::*;

pub fn preview() -> Widget {
    let site = TextEditingController::with_text("example.com");
    InputGroup::new(Input::new("Website", site))
        .leading(Addon::text("https://"))
        .into()
}
```

## Examples

### Text after it

```rust
use crate::ui::{input::Input, input_group::{Addon, InputGroup}};
use incular::prelude::*;

pub fn trailing() -> Widget {
    let price = TextEditingController::with_text("12.50");
    InputGroup::new(Input::new("Price in euros", price))
        .trailing(Addon::text("EUR"))
        .into()
}
```

### Icon

```rust
use crate::ui::{
    icon::{Glyph, icon},
    input::Input, input_group::{Addon, InputGroup},
};
use incular::prelude::*;

pub fn with_icon() -> Widget {
    let folder = TextEditingController::with_text("projects");
    InputGroup::new(Input::new("Folder", folder))
        .leading(Addon::icon(|color| icon(Glyph::Folder, 16.0, color)))
        .into()
}
```

### Button

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    input::Input, input_group::{Addon, InputGroup},
};
use incular::prelude::*;

/// Text after it
pub fn trailing() -> Widget {
    let price = TextEditingController::with_text("12.50");
    InputGroup::new(Input::new("Price in euros", price))
        .trailing(Addon::text("EUR"))
        .into()
}

pub fn button() -> Widget {
    let code = TextEditingController::with_text("SPRING");
    let clear = code.clone();
    InputGroup::new(Input::new("Discount code", code))
        .trailing(Addon::Button(
            Button::new("Clear")
                .variant(ButtonVariant::Ghost)
                .on_press(move || clear.clear()),
        ))
        .into()
}
```

## ui/input_group.rs

```rust
//! A text field with text, icons or buttons inside its frame.

use super::{button::Button, input::Input, theme::Theme};
use incular::prelude::*;
use std::rc::Rc;

/// Something next to the text in an [`InputGroup`].
#[derive(Clone)]
pub enum Addon {
    /// A short fixed text, such as a unit or `https://`.
    Text(String),
    /// A picture drawn in the given colour. It is not announced.
    Icon(Rc<dyn Fn(Color) -> Widget>),
    /// A small button inside the frame.
    Button(Button),
}

impl Addon {
    #[must_use]
    pub fn text(text: impl Into<String>) -> Self {
        Self::Text(text.into())
    }

    #[must_use]
    pub fn icon(icon: impl Fn(Color) -> Widget + 'static) -> Self {
        Self::Icon(Rc::new(icon))
    }

    fn build(self) -> Widget {
        let quiet = |draw: Rc<dyn Fn(Color) -> Widget>| {
            Builder::new(move |context| {
                let color = Theme::of(context).muted_foreground;
                Padding::new(EdgeInsets::symmetric(8.0, 0.0), draw(color)).into()
            })
            .into()
        };
        match self {
            Self::Text(text) => quiet(Rc::new(move |color| {
                Text::new(text.clone()).style(Theme::text(color)).into()
            })),
            Self::Icon(icon) => quiet(icon),
            // The frame is 36 high, so the button leaves room for its ring.
            Self::Button(button) => SizedBox::new().height(28.0).child(button).into(),
        }
    }
}

/// An [`Input`] with addons before and after its text.
#[derive(Clone)]
pub struct InputGroup {
    input: Input,
    leading: Vec<Addon>,
    trailing: Vec<Addon>,
}

impl InputGroup {
    #[must_use]
    pub const fn new(input: Input) -> Self {
        Self {
            input,
            leading: Vec::new(),
            trailing: Vec::new(),
        }
    }

    /// Adds an addon before the text, after earlier ones.
    #[must_use]
    pub fn leading(mut self, addon: Addon) -> Self {
        self.leading.push(addon);
        self
    }

    /// Adds an addon after the text, after earlier ones.
    #[must_use]
    pub fn trailing(mut self, addon: Addon) -> Self {
        self.trailing.push(addon);
        self
    }
}

fn row(addons: Vec<Addon>) -> Option<Row> {
    (!addons.is_empty())
        .then(|| Row::new(addons.into_iter().map(Addon::build)).main_axis_size(MainAxisSize::Min))
}

impl From<InputGroup> for Widget {
    fn from(value: InputGroup) -> Self {
        let mut input = value.input;
        if let Some(leading) = row(value.leading) {
            input = input.leading(leading);
        }
        if let Some(trailing) = row(value.trailing) {
            input = input.trailing(trailing);
        }
        input.into()
    }
}
```
