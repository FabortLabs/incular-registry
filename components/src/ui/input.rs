//! A single-line text field.

use super::theme::Theme;
use incular::{
    controls::text_context_menu::default_text_context_menu_builder,
    prelude::*,
    widgets::{ConstrainedBox, EditableText},
};
use std::rc::Rc;

const HEIGHT: f32 = 36.0;
const BORDER: f32 = 1.0;

type TextCallback = Rc<dyn Fn(String)>;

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

    fn build(&self, focus: &FocusNode, theme: &Theme) -> Widget {
        let (resting, focused) = if self.invalid {
            (theme.destructive, theme.destructive)
        } else {
            (theme.input, theme.ring)
        };
        let border = Border::new(BORDER, resting);
        let mut field = EditableText::new(self.controller.clone())
            .focus_node(focus.clone())
            .placeholder(self.placeholder.clone())
            .placeholder_color(theme.muted_foreground)
            .style(Theme::text(theme.foreground))
            .cursor_color(theme.foreground)
            .selection_color(theme.selection())
            .content_padding(EdgeInsets::symmetric(12.0, 0.0))
            .center_single_line_vertically(true)
            .platform_tap_selection(true)
            .context_menu_builder_rc(Some(default_text_context_menu_builder()))
            .obscure_text(self.obscured)
            .enabled(self.enabled)
            // Around the resting border rather than inside it.
            .focused_border(Border::new(2.0 * BORDER, focused), theme.radius)
            .focused_border_outset(border.dimensions());
        if let Some(on_change) = self.on_change.clone() {
            field = field.on_changed(move |text| on_change(text.to_owned()));
        }
        if let Some(on_submit) = self.on_submit.clone() {
            field = field.on_submit(move |text| on_submit(text));
        }
        let height = 2.0f32.mul_add(-BORDER, HEIGHT);
        let field = Container::new()
            .decoration(
                BoxDecoration::new()
                    .color(theme.background)
                    .border(border)
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(ConstrainedBox::new(
                Constraints::new(0.0, f32::INFINITY, height, height),
                field,
            ));
        let field = Semantics::new(field)
            .label(self.label.clone())
            .invalid(self.invalid);
        Opacity::new(if self.enabled { 1.0 } else { 0.5 }, field).into()
    }
}

impl From<Input> for Widget {
    fn from(value: Input) -> Self {
        Self::with_mounted_value_and_deactivate(
            FocusNode::new,
            move |focus, context| value.build(focus, &Theme::of(context)),
            |_| {},
        )
    }
}
