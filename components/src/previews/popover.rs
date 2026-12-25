use crate::ui::{
    badge::Badge,
    button::{Button, ButtonVariant},
    input::Input,
    popover::Popover,
    popup::PopupAlign,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let width = TextEditingController::with_text("320");
    let trigger = Button::new("Resize").variant(ButtonVariant::Outline);
    Popover::new(trigger, move |_, popover| {
        let popover = popover.clone();
        Container::new()
            .width(220.0)
            .child(
                Column::new([
                    Widget::from(Input::new("Width", width.clone())),
                    Button::new("Apply")
                        .on_press(move || popover.close())
                        .into(),
                ])
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .spacing(12.0),
            )
            .into()
    })
    .into()
}

/// Aligned
///
/// To the start, the middle or the end of its button.
pub fn aligned() -> Widget {
    let popover = |label: &str, align| {
        Popover::new(
            Button::new(label).variant(ButtonVariant::Outline),
            |_, _| Badge::new("Here").into(),
        )
        .align(align)
    };
    Row::new([
        popover("Start", PopupAlign::Start),
        popover("Center", PopupAlign::Center),
        popover("End", PopupAlign::End),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(12.0)
    .into()
}
