//! Related buttons joined in one outline.

use super::{
    button::{Button, ButtonVariant},
    separator::Separator,
    theme::Theme,
};
use incular::{prelude::*, widgets::IntrinsicHeight};

/// Buttons side by side, all drawn in the ghost variant.
#[derive(Clone)]
pub struct ButtonGroup {
    label: String,
    buttons: Vec<Button>,
}

impl ButtonGroup {
    /// `label` is the accessible name of the group; it is not drawn.
    #[must_use]
    pub fn new(label: impl Into<String>, buttons: impl IntoIterator<Item = Button>) -> Self {
        Self {
            label: label.into(),
            buttons: buttons.into_iter().collect(),
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        let mut children: Vec<Widget> = Vec::new();
        for button in &self.buttons {
            if !children.is_empty() {
                children.push(Separator::vertical().into());
            }
            children.push(button.clone().variant(ButtonVariant::Ghost).into());
        }
        let row = Row::new(children)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        let outlined = Container::new()
            .padding(EdgeInsets::all(1.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.background)
                    .border(Border::new(1.0, theme.input))
                    .border_radius(BorderRadius::circular(theme.radius + 1.0)),
            )
            .child(IntrinsicHeight::new(row));
        Semantics::new(outlined)
            .role(SemanticRole::Group)
            .label(self.label.clone())
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }
}

impl From<ButtonGroup> for Widget {
    fn from(value: ButtonGroup) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}
