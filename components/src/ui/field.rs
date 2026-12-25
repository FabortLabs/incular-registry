//! A form control with its label, help text and error message.

use super::{input::Input, theme::Theme};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::rc::Rc;

/// What a control inside a [`Field`] needs to be tied to it.
#[derive(Clone)]
pub struct FieldState {
    /// The control's accessible name.
    pub label: String,
    /// The error if there is one, else the help text.
    pub description: Option<String>,
    pub invalid: bool,
    /// Focused by a click on the label, when the control uses it.
    pub focus: FocusNode,
}

impl FieldState {
    /// A text field tied to the field.
    #[must_use]
    pub fn input(&self, controller: TextEditingController) -> Input {
        let input = Input::new(self.label.clone(), controller)
            .invalid(self.invalid)
            .focus_node(self.focus.clone());
        match &self.description {
            Some(description) => input.description(description.clone()),
            None => input,
        }
    }
}

type Control = Rc<dyn Fn(&FieldState) -> Widget>;

/// A label above a control, with help or an error under it.
///
/// The label and messages are drawn for sighted users only. The control
/// reports them to assistive technology, so give it everything in the
/// [`FieldState`], as [`FieldState::input`] does.
#[derive(Clone)]
pub struct Field {
    label: String,
    description: Option<String>,
    error: Option<String>,
    focus: Option<FocusNode>,
    action: Option<Widget>,
    control: Control,
}

impl Field {
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        control: impl Fn(&FieldState) -> Widget + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            description: None,
            error: None,
            focus: None,
            action: None,
            control: Rc::new(control),
        }
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// What is wrong with the value. It takes the place of the description.
    #[must_use]
    pub fn error(mut self, error: Option<String>) -> Self {
        self.error = error;
        self
    }

    /// Something at the end of the label's line, such as a link for people who
    /// forgot their password.
    #[must_use]
    pub fn action(mut self, action: impl Into<Widget>) -> Self {
        self.action = Some(action.into());
        self
    }

    /// Uses `node`, so the caller can move focus to the control.
    #[must_use]
    pub fn focus_node(mut self, node: FocusNode) -> Self {
        self.focus = Some(node);
        self
    }

    fn build(&self, focus: &FocusNode, theme: &Theme) -> Widget {
        let state = FieldState {
            label: self.label.clone(),
            description: self.error.clone().or_else(|| self.description.clone()),
            invalid: self.error.is_some(),
            focus: self.focus.clone().unwrap_or_else(|| focus.clone()),
        };
        let clicked = state.focus.clone();
        let label = GestureDetector::new(
            Text::new(self.label.clone()).style(Theme::label(theme.foreground)),
        )
        .exclude_from_semantics(true)
        .on_tap(move || {
            clicked.request_focus();
        });
        let mut label: Widget = ExcludeSemantics::new(label).into();
        if let Some(action) = &self.action {
            label = Row::new([Expanded::new(label).into(), action.clone()])
                .spacing(8.0)
                .into();
        }
        let mut children = vec![label, (self.control)(&state)];
        children.extend(state.description.map(|message| {
            let color = if state.invalid {
                theme.destructive_text()
            } else {
                theme.muted_foreground
            };
            ExcludeSemantics::new(Text::new(message).style(Theme::small(color))).into()
        }));
        Column::new(children)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(6.0)
            .into()
    }
}

impl From<Field> for Widget {
    fn from(value: Field) -> Self {
        Self::with_mounted_value_and_deactivate(
            FocusNode::new,
            move |focus, context| value.build(focus, &Theme::of(context)),
            |_| {},
        )
    }
}
