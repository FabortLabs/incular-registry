# Input otp

A one-time code field that shows each digit in its own cell.

```sh
cargo incular add input_otp
```

- Works with incular 0.1.6
- Also adds: theme

## Usage

```rust
use crate::ui::input_otp::InputOtp;
use incular::prelude::*;

pub fn preview() -> Widget {
    let code = TextEditingController::with_text("4071");
    InputOtp::new("Verification code", code, 6).into()
}
```

## Examples

### Four digits

```rust
use crate::ui::input_otp::InputOtp;
use incular::prelude::*;

pub fn four() -> Widget {
    InputOtp::new("PIN", TextEditingController::new(), 4).into()
}
```

### Invalid

```rust
use crate::ui::input_otp::InputOtp;
use incular::prelude::*;

pub fn invalid() -> Widget {
    let code = TextEditingController::with_text("123456");
    InputOtp::new("Wrong code", code, 6).invalid(true).into()
}
```

### Disabled

```rust
use crate::ui::input_otp::InputOtp;
use incular::prelude::*;

pub fn disabled() -> Widget {
    let code = TextEditingController::with_text("40");
    InputOtp::new("Expired code", code, 6).enabled(false).into()
}
```

## ui/input_otp.rs

```rust
//! A one-time code field that shows each digit in its own cell.

use super::theme::Theme;
use incular::{
    prelude::*,
    text::{TextEditingValue, TextSelection},
    widgets::{EditableText, ExcludeSemantics},
};
use std::rc::Rc;

const WIDTH: f32 = 40.0;
const HEIGHT: f32 = 44.0;
const GAP: f32 = 8.0;

/// A field for a code of digits that edits a [`TextEditingController`] you
/// own.
///
/// The cells are a drawing over one text field, so pasting, deleting and
/// screen readers work as in any other.
#[derive(Clone)]
pub struct InputOtp {
    label: String,
    controller: TextEditingController,
    length: usize,
    enabled: bool,
    invalid: bool,
    on_complete: Option<Rc<dyn Fn(String)>>,
}

/// The state one mounted field keeps between builds.
struct Local {
    focus: FocusNode,
    focused: Signal<bool>,
}

impl InputOtp {
    /// `label` is the accessible name; it is not drawn.
    #[must_use]
    pub fn new(label: impl Into<String>, controller: TextEditingController, length: usize) -> Self {
        Self {
            label: label.into(),
            controller,
            length,
            enabled: true,
            invalid: false,
            on_complete: None,
        }
    }

    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Marks the code as wrong, in colour and to assistive technology.
    #[must_use]
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Called with the code when the user fills the last cell.
    #[must_use]
    pub fn on_complete(mut self, callback: impl Fn(String) + 'static) -> Self {
        self.on_complete = Some(Rc::new(callback));
        self
    }

    fn cells(&self, theme: &Theme, focused: bool) -> Widget {
        let (text, caret) = self
            .controller
            .with_value(|value| (value.text.clone(), value.selection.extent));
        let active = caret.min(self.length.saturating_sub(1));
        let mut digits = text.chars();
        let cells = (0..self.length).map(|index| {
            let digit = digits.next().map_or_else(String::new, String::from);
            let active = focused && index == active;
            let (width, color) = match (self.invalid, active) {
                (true, _) => (if active { 2.0 } else { 1.0 }, theme.destructive),
                (false, true) => (2.0, theme.ring),
                (false, false) => (1.0, theme.input),
            };
            Container::new()
                .width(WIDTH)
                .height(HEIGHT)
                .alignment(Alignment::CENTER)
                .decoration(
                    BoxDecoration::new()
                        .color(theme.background)
                        .border(Border::new(width, color))
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(Text::new(digit).style(Theme::title(theme.foreground)))
        });
        // A code reads left to right in every language.
        Directionality::new(
            TextDirection::Ltr,
            Row::new(cells)
                .main_axis_size(MainAxisSize::Min)
                .spacing(GAP),
        )
        .into()
    }

    fn build(&self, local: &Local, theme: &Theme) -> Widget {
        let length = self.length;
        let mut field = EditableText::new(self.controller.clone())
            .focus_node(local.focus.clone())
            .style(Theme::text(Color::TRANSPARENT))
            .cursor_color(Color::TRANSPARENT)
            .selection_color(Color::TRANSPARENT)
            .platform_tap_selection(true)
            .text_direction(TextDirection::Ltr)
            .enabled(self.enabled)
            .edit_transform(move |_, new| keep_digits(new, length));
        if let Some(on_complete) = self.on_complete.clone() {
            field = field.on_changed(move |text| {
                if text.len() == length {
                    on_complete(text.to_owned());
                }
            });
        }
        let focused = local.focused.clone();
        let watched = Focus::new(
            Semantics::new(field)
                .label(self.label.clone())
                .invalid(self.invalid),
        )
        .can_request_focus(false)
        .skip_traversal(true)
        .include_semantics(false)
        .on_focus_change(move |has_focus| {
            focused.set(has_focus);
        });
        let cells = self.cells(theme, local.focused.get());
        let fill = |child: Widget| -> Widget {
            Positioned::new(child)
                .left(0.0)
                .top(0.0)
                .right(0.0)
                .bottom(0.0)
                .into()
        };
        let layers = Stack::new([
            fill(watched.into()),
            IgnorePointer::new(ExcludeSemantics::new(cells)).into(),
        ]);
        Opacity::new(if self.enabled { 1.0 } else { 0.5 }, layers).into()
    }
}

/// `value` with only its first `length` digits.
#[must_use]
pub fn keep_digits(value: &TextEditingValue, length: usize) -> TextEditingValue {
    let digits = |text: &str| {
        text.chars()
            .filter(char::is_ascii_digit)
            .take(length)
            .collect::<String>()
    };
    let text = digits(&value.text);
    let caret = value
        .text
        .get(..value.selection.extent)
        .map_or(0, |before| digits(before).len());
    TextEditingValue::new(text).with_selection(TextSelection::collapsed(caret))
}

impl From<InputOtp> for Widget {
    fn from(value: InputOtp) -> Self {
        Self::with_mounted_value_and_deactivate(
            || Local {
                focus: FocusNode::new(),
                focused: Signal::new(false),
            },
            move |local, context| value.build(local, &Theme::of(context)),
            |_| {},
        )
    }
}
```
