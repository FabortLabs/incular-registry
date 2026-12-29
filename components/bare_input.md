# Bare input

A text field without a look of its own: what the styled groups put their frames around.

```sh
cargo incular add bare_input
```

- Works with incular 0.1.6
- Also adds: theme

## ui/bare_input.rs

```rust
//! A text field without a look of its own: what the styled groups put their
//! frames around.

use super::theme::Theme;
use incular::{
    controls::text_context_menu::default_text_context_menu_builder, prelude::*,
    widgets::EditableText,
};
use std::rc::Rc;

type Frame = Rc<dyn Fn(&Theme, Widget, bool) -> Widget>;

/// The text is in a controller you own.
#[derive(Clone)]
pub struct BareInput {
    label: String,
    controller: TextEditingController,
    placeholder: String,
    style: Option<TextStyle>,
    enabled: bool,
    lines: Option<(usize, usize)>,
    on_submit: Option<Rc<dyn Fn(String)>>,
    frame: Frame,
}

impl BareInput {
    /// `label` is the accessible name. `frame` is put around the field, told
    /// whether it has focus.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        controller: TextEditingController,
        frame: impl Fn(&Theme, Widget, bool) -> Widget + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            controller,
            placeholder: String::new(),
            style: None,
            enabled: true,
            lines: None,
            on_submit: None,
            frame: Rc::new(frame),
        }
    }

    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Defaults to the theme's text.
    #[must_use]
    pub fn style(mut self, style: TextStyle) -> Self {
        self.style = Some(style);
        self
    }

    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Takes several lines, growing from `min` to `max` before it scrolls.
    #[must_use]
    pub fn lines(mut self, min: usize, max: usize) -> Self {
        self.lines = Some((min.max(1), max.max(min).max(1)));
        self
    }

    /// Called with the text on Enter, in a field of one line.
    #[must_use]
    pub fn on_submit(mut self, callback: impl Fn(String) + 'static) -> Self {
        self.on_submit = Some(Rc::new(callback));
        self
    }

    fn build(&self, focus: &FocusNode, focused: &Signal<bool>, theme: &Theme) -> Widget {
        let style = self.style.clone();
        let style = style.unwrap_or_else(|| Theme::text(theme.foreground));
        let vertical = if self.lines.is_some() { 8.0 } else { 0.0 };
        let mut field = EditableText::new(self.controller.clone())
            .focus_node(focus.clone())
            .placeholder(self.placeholder.clone())
            .placeholder_color(theme.muted_foreground)
            .style(style)
            .cursor_color(theme.foreground)
            .selection_color(theme.selection())
            .content_padding(EdgeInsets::symmetric(12.0, vertical))
            .center_single_line_vertically(self.lines.is_none())
            .platform_tap_selection(true)
            .context_menu_builder_rc(Some(default_text_context_menu_builder()))
            .enabled(self.enabled);
        if let Some((min, max)) = self.lines {
            field = field
                .multiline(true)
                .min_lines(Some(min))
                .max_lines(Some(max));
        }
        if let Some(on_submit) = self.on_submit.clone() {
            field = field.on_submit(move |text| on_submit(text));
        }
        let changed = focused.clone();
        let watched = Focus::new(Semantics::new(field).label(self.label.clone()))
            .can_request_focus(false)
            .skip_traversal(true)
            .include_semantics(false)
            .on_focus_change(move |has_focus| {
                changed.set(has_focus);
            });
        let content = if self.lines.is_some() {
            watched.into()
        } else {
            SizedBox::new().height(36.0).child(watched).into()
        };
        let framed = (self.frame)(theme, content, focused.get());
        Opacity::new(if self.enabled { 1.0 } else { 0.5 }, framed).into()
    }
}

impl From<BareInput> for Widget {
    fn from(value: BareInput) -> Self {
        Self::with_mounted_value_and_deactivate(
            || (FocusNode::new(), Signal::new(false)),
            move |(focus, focused), context| value.build(focus, focused, &Theme::of(context)),
            |_| {},
        )
    }
}
```
