use crate::ui::{
    button::{Button, ButtonSize},
    input::Input,
    motionprimitives::morphing_popover::MorphingPopover,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let name = TextEditingController::with_text("Atlas");
    MorphingPopover::new("Rename", move |_, handle| {
        let handle = handle.clone();
        let save = Button::new("Save")
            .size(ButtonSize::Small)
            .on_press(move || handle.close());
        let form = Column::new([Widget::from(Input::new("Name", name.clone())), save.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::End)
            .spacing(10.0);
        Container::new()
            .width(260.0)
            .padding(EdgeInsets::all(12.0))
            .child(form)
            .into()
    })
    .into()
}
