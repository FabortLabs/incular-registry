//! Fields that are checked together when the user submits them.

use super::{
    button::Button,
    field::{Field, FieldState},
};
use incular::prelude::*;
use std::rc::Rc;

type Check = Rc<dyn Fn() -> Option<String>>;

/// One field of a [`Form`].
#[derive(Clone)]
pub struct FormField {
    field: Field,
    focus: FocusNode,
    check: Check,
}

impl FormField {
    /// Any control. `check` reads its state and returns what is wrong.
    ///
    /// The control has to use [`FieldState::focus`] for the form to focus it.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        control: impl Fn(&FieldState) -> Widget + 'static,
        check: impl Fn() -> Option<String> + 'static,
    ) -> Self {
        let focus = FocusNode::new();
        Self {
            field: Field::new(label, control).focus_node(focus.clone()),
            focus,
            check: Rc::new(check),
        }
    }

    /// A text field. `check` gets its text and returns what is wrong.
    #[must_use]
    pub fn text(
        label: impl Into<String>,
        controller: TextEditingController,
        check: impl Fn(&str) -> Option<String> + 'static,
    ) -> Self {
        let checked = controller.clone();
        Self::new(
            label,
            move |field| field.input(controller.clone()).into(),
            move || check(&checked.text()),
        )
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.field = self.field.description(description);
        self
    }
}

/// A column of fields with a submit button.
///
/// Errors show after the first try to submit and then follow what the user
/// types. A failed try focuses the first wrong field. Create the form
/// outside the build closure: its fields keep their focus.
#[derive(Clone)]
pub struct Form {
    label: String,
    fields: Rc<[FormField]>,
    submit: String,
    on_submit: Rc<dyn Fn()>,
}

impl Form {
    /// `label` is the accessible name; `on_submit` runs when every field is
    /// right.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        fields: impl IntoIterator<Item = FormField>,
        on_submit: impl Fn() + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            fields: fields.into_iter().collect(),
            submit: "Submit".into(),
            on_submit: Rc::new(on_submit),
        }
    }

    /// The text of the submit button.
    #[must_use]
    pub fn submit_label(mut self, label: impl Into<String>) -> Self {
        self.submit = label.into();
        self
    }

    fn submit(&self, tried: &Signal<bool>) {
        let wrong = self.fields.iter().find(|field| (field.check)().is_some());
        tried.set(wrong.is_some());
        if let Some(wrong) = wrong {
            wrong.focus.request_focus();
        } else {
            (self.on_submit)();
        }
    }

    fn build(&self, tried: &Signal<bool>) -> Widget {
        let show_errors = tried.get();
        let mut children: Vec<Widget> = self
            .fields
            .iter()
            .map(|field| {
                let error = if show_errors { (field.check)() } else { None };
                field.field.clone().error(error).into()
            })
            .collect();
        let (form, tried) = (self.clone(), tried.clone());
        let submit = Button::new(self.submit.clone()).on_press(move || form.submit(&tried));
        children.push(submit.into());
        Semantics::new(
            Column::new(children)
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .spacing(16.0),
        )
        .role(SemanticRole::Form)
        .label(self.label.clone())
        .container(true)
        .explicit_child_nodes(true)
        .into()
    }
}

impl From<Form> for Widget {
    fn from(value: Form) -> Self {
        Self::with_mounted_value_and_deactivate(
            || Signal::new(false),
            move |tried, _| value.build(tried),
            |_| {},
        )
    }
}
