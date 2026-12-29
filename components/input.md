# Input

A text field, single-line unless it is given more lines.

```sh
cargo incular add input
```

- Works with incular 0.1.6
- Also adds: theme

## Usage

```rust
use crate::ui::input::Input;
use incular::prelude::*;

pub fn preview() -> Widget {
    let name = TextEditingController::new();
    Input::new("Name", name).placeholder("Your name").into()
}
```

## Examples

### Label and description

`Field` adds both, and ties them to the input for screen readers.

```rust
use crate::ui::field::Field;
use incular::prelude::*;

pub fn field() -> Widget {
    let user = TextEditingController::new();
    Field::new("Username", move |field| field.input(user.clone()).into())
        .description("Letters and digits, at least three.")
        .into()
}
```

### Password

```rust
use crate::ui::input::Input;
use incular::prelude::*;

pub fn password() -> Widget {
    let password = TextEditingController::with_text("correct horse");
    Input::new("Password", password).obscured(true).into()
}
```

### With an icon

```rust
use crate::ui::{
    icon::{Glyph, icon},
    input::Input, theme::Theme,
};
use incular::prelude::*;

pub fn with_icon() -> Widget {
    let rating = TextEditingController::new();
    Builder::new(move |context| {
        let color = Theme::of(context).muted_foreground;
        Input::new("Favourites", rating.clone())
            .placeholder("Search your favourites")
            .leading(icon(Glyph::Star, 16.0, color))
            .into()
    })
    .into()
}
```

### Invalid

```rust
use crate::ui::input::Input;
use incular::prelude::*;

pub fn invalid() -> Widget {
    let email = TextEditingController::with_text("not-an-address");
    Input::new("Email", email).invalid(true).into()
}
```

### Disabled

```rust
use crate::ui::input::Input;
use incular::prelude::*;

pub fn disabled() -> Widget {
    Input::new("Account", TextEditingController::new())
        .placeholder("Not available")
        .enabled(false)
        .into()
}
```

### With a button

```rust
use crate::ui::{button::Button, input::Input};
use incular::prelude::*;

pub fn with_button() -> Widget {
    let words = TextEditingController::new();
    Row::new([
        Widget::from(Expanded::new(
            Input::new("Search", words).placeholder("Search the docs"),
        )),
        Button::new("Search").into(),
    ])
    .spacing(8.0)
    .into()
}
```

## ui/input.rs

```rust
//! A text field, single-line unless it is given more lines.

use super::theme::Theme;
use incular::{
    config::StackFit,
    controls::text_context_menu::default_text_context_menu_builder,
    gestures::KeyEventResult,
    prelude::*,
    text::TextEditingValue,
    widgets::{ConstrainedBox, EditableText},
};
use std::rc::Rc;

const HEIGHT: f32 = 36.0;
const BORDER: f32 = 1.0;
/// The space between the frame and the text.
const PADDING: f32 = 12.0;
/// The space between the frame and leading or trailing content.
const INSET: f32 = 4.0;

type TextCallback = Rc<dyn Fn(String)>;
type Transform = Rc<dyn Fn(&TextEditingValue, &TextEditingValue) -> TextEditingValue>;
type KeyHandler = Rc<dyn Fn(&KeyboardEvent) -> bool>;

/// A text field that edits a [`TextEditingController`] you own.
///
/// Create the controller outside the build closure, or the text is lost when
/// the app rebuilds.
#[derive(Clone)]
pub struct Input {
    controller: TextEditingController,
    label: String,
    placeholder: String,
    enabled: bool,
    invalid: bool,
    obscured: bool,
    on_change: Option<TextCallback>,
    on_submit: Option<TextCallback>,
    description: Option<String>,
    leading: Option<Widget>,
    trailing: Option<Widget>,
    transform: Option<Transform>,
    focus: Option<FocusNode>,
    on_key: Option<KeyHandler>,
    /// The fewest and most lines shown; one line when absent.
    lines: Option<(usize, usize)>,
}

/// The state one mounted input keeps between builds.
struct Local {
    focus: FocusNode,
    focused: Signal<bool>,
}

impl Input {
    /// `label` is the accessible name; it is not drawn.
    #[must_use]
    pub fn new(label: impl Into<String>, controller: TextEditingController) -> Self {
        Self {
            controller,
            label: label.into(),
            placeholder: String::new(),
            enabled: true,
            invalid: false,
            obscured: false,
            on_change: None,
            on_submit: None,
            description: None,
            leading: None,
            trailing: None,
            transform: None,
            focus: None,
            on_key: None,
            lines: None,
        }
    }

    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Marks the text as wrong, in colour and to assistive technology.
    #[must_use]
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    #[must_use]
    pub fn on_change(mut self, callback: impl Fn(String) + 'static) -> Self {
        self.on_change = Some(Rc::new(callback));
        self
    }

    /// Hides the text, for passwords.
    #[must_use]
    pub fn obscured(mut self, obscured: bool) -> Self {
        self.obscured = obscured;
        self
    }

    /// Called with the text when Enter is pressed.
    #[must_use]
    pub fn on_submit(mut self, callback: impl Fn(String) + 'static) -> Self {
        self.on_submit = Some(Rc::new(callback));
        self
    }

    /// Help or an error that assistive technology reads after the label. It
    /// is not drawn.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Content inside the frame, before the text.
    #[must_use]
    pub fn leading(mut self, leading: impl Into<Widget>) -> Self {
        self.leading = Some(leading.into());
        self
    }

    /// Content inside the frame, after the text.
    #[must_use]
    pub fn trailing(mut self, trailing: impl Into<Widget>) -> Self {
        self.trailing = Some(trailing.into());
        self
    }

    /// Rewrites each user edit, given the value before and after it.
    #[must_use]
    pub fn edit_transform(
        mut self,
        transform: impl Fn(&TextEditingValue, &TextEditingValue) -> TextEditingValue + 'static,
    ) -> Self {
        self.transform = Some(Rc::new(transform));
        self
    }

    /// Uses `node`, so the caller can move focus here.
    #[must_use]
    pub fn focus_node(mut self, node: FocusNode) -> Self {
        self.focus = Some(node);
        self
    }

    /// Sees key presses before the text field does; returns whether it used
    /// the key.
    #[must_use]
    pub fn on_key(mut self, handler: impl Fn(&KeyboardEvent) -> bool + 'static) -> Self {
        self.on_key = Some(Rc::new(handler));
        self
    }

    /// Takes several lines of text, growing from `min` to `max` lines before
    /// it scrolls. Enter starts a new line.
    #[must_use]
    pub fn lines(mut self, min: usize, max: usize) -> Self {
        let min = min.max(1);
        self.lines = Some((min, max.max(min)));
        self
    }

    fn text_field(&self, local: &Local, theme: &Theme) -> Widget {
        let framed = self.leading.is_some() || self.trailing.is_some();
        let horizontal = if framed { PADDING - INSET } else { PADDING };
        let vertical = if self.lines.is_some() { 8.0 } else { 0.0 };
        let node = self.focus.clone().unwrap_or_else(|| local.focus.clone());
        let mut field = EditableText::new(self.controller.clone())
            .focus_node(node)
            .placeholder(self.placeholder.clone())
            .placeholder_color(theme.muted_foreground)
            .style(Theme::text(theme.foreground))
            .cursor_color(theme.foreground)
            .selection_color(theme.selection())
            .content_padding(EdgeInsets::symmetric(horizontal, vertical))
            .center_single_line_vertically(self.lines.is_none())
            .platform_tap_selection(true)
            .context_menu_builder_rc(Some(default_text_context_menu_builder()))
            .obscure_text(self.obscured)
            .enabled(self.enabled);
        if let Some((min, max)) = self.lines {
            field = field
                .multiline(true)
                .min_lines(Some(min))
                .max_lines(Some(max));
        }
        if let Some(transform) = self.transform.clone() {
            field = field.edit_transform(move |old, new| transform(old, new));
        }
        if let Some(on_change) = self.on_change.clone() {
            field = field.on_changed(move |text| on_change(text.to_owned()));
        }
        if let Some(on_submit) = self.on_submit.clone() {
            field = field.on_submit(move |text| on_submit(text));
        }
        let mut semantics = Semantics::new(field)
            .label(self.label.clone())
            .invalid(self.invalid);
        if let Some(description) = self.description.clone() {
            semantics = semantics.description(description);
        }
        let focused = local.focused.clone();
        let mut watched = Focus::new(semantics)
            .can_request_focus(false)
            .skip_traversal(true)
            .include_semantics(false)
            .on_focus_change(move |has_focus| {
                focused.set(has_focus);
            });
        if let Some(on_key) = self.on_key.clone() {
            watched = watched.on_key_event(move |_, event| {
                if event.state.is_down() && !event.is_composing && on_key(&event) {
                    KeyEventResult::Handled
                } else {
                    KeyEventResult::Ignored
                }
            });
        }
        watched.into()
    }

    fn build(&self, local: &Local, theme: &Theme) -> Widget {
        let (resting, focused) = if self.invalid {
            (theme.destructive, theme.destructive)
        } else {
            (theme.input, theme.ring)
        };
        let field = self.text_field(local, theme);
        let content: Widget = if self.leading.is_some() || self.trailing.is_some() {
            let mut children: Vec<Widget> = Vec::new();
            children.extend(self.leading.clone());
            children.push(Expanded::new(field).into());
            children.extend(self.trailing.clone());
            Padding::new(EdgeInsets::symmetric(INSET, 0.0), Row::new(children)).into()
        } else {
            field
        };
        let height = 2.0f32.mul_add(-BORDER, HEIGHT);
        let most = if self.lines.is_some() {
            f32::INFINITY
        } else {
            height
        };
        let outline = |width, color| {
            BoxDecoration::new()
                .border(Border::new(width, color))
                .border_radius(BorderRadius::circular(theme.radius))
        };
        let mut layers: Vec<Widget> = vec![
            Container::new()
                .decoration(outline(BORDER, resting).color(theme.background))
                .child(ConstrainedBox::new(
                    Constraints::new(0.0, f32::INFINITY, height, most),
                    content,
                ))
                .into(),
        ];
        if local.focused.get() {
            let ring = Container::new().decoration(outline(2.0 * BORDER, focused));
            layers.push(
                Positioned::new(IgnorePointer::new(ring))
                    .left(0.0)
                    .top(0.0)
                    .right(0.0)
                    .bottom(0.0)
                    .into(),
            );
        }
        let frame = Stack::new(layers).fit(StackFit::Passthrough);
        Opacity::new(if self.enabled { 1.0 } else { 0.5 }, frame).into()
    }
}

impl From<Input> for Widget {
    fn from(value: Input) -> Self {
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
