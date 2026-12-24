use crate::ui::{
    button::{Button, ButtonVariant},
    input::Input,
    popover::Popover,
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
