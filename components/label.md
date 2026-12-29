# Label

The visible name of a form control.

```sh
cargo incular add label
```

- Works with incular 0.1.6
- Also adds: theme

## Usage

```rust
use crate::ui::{input::Input, label::Label};
use incular::prelude::*;

pub fn preview() -> Widget {
    let email = TextEditingController::new();
    Column::new([
        Widget::from(Label::new("Email").required(true)),
        Input::new("Email", email)
            .placeholder("you@example.com")
            .into(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .cross_axis_alignment(CrossAxisAlignment::Start)
    .spacing(8.0)
    .into()
}

/// Required
///
/// A star after the text. Screen readers say that it is required.
pub fn required() -> Widget {
    Label::new("Email").required(true).into()
}
```

## Examples

### Required

A star after the text. Screen readers say that it is required.

```rust
use crate::ui::label::Label;
use incular::prelude::*;

pub fn required() -> Widget {
    Label::new("Email").required(true).into()
}
```

### Disabled

```rust
use crate::ui::label::Label;
use incular::prelude::*;

pub fn disabled() -> Widget {
    Label::new("Not available").enabled(false).into()
}
```

## ui/label.rs

```rust
//! The visible name of a form control.

use super::theme::Theme;
use incular::{prelude::*, widgets::ExcludeSemantics};

/// Text to put above a control.
///
/// Controls carry their own accessible name, so assistive technology skips
/// this text rather than reading the name twice: give both the same words.
#[derive(Clone, Debug)]
pub struct Label {
    text: String,
    required: bool,
    enabled: bool,
}

impl Label {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            required: false,
            enabled: true,
        }
    }

    /// Adds an asterisk.
    #[must_use]
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Fades the label of a disabled control.
    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let mut parts = vec![Text::new(self.text.clone()).style(Theme::label(theme.foreground))];
        if self.required {
            parts.push(Text::new("*").style(Theme::label(theme.destructive_text())));
        }
        let text = Wrap::new(parts).spacing(3.0);
        ExcludeSemantics::new(Opacity::new(if self.enabled { 1.0 } else { 0.5 }, text)).into()
    }
}

impl From<Label> for Widget {
    fn from(value: Label) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}
```
