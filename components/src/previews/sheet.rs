use crate::ui::{
    button::{Button, ButtonVariant},
    input::Input,
    sheet::Sheet,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let open = Signal::new(false);
    let (show, save) = (open.clone(), open.clone());
    let name = TextEditingController::with_text("Ada Lovelace");
    let sheet = Sheet::new("Edit profile", open, move |_| {
        Input::new("Name", name.clone()).into()
    })
    .description("Others see this name.")
    .extent(300.0)
    .actions(move || {
        let save = save.clone();
        vec![
            Button::new("Save")
                .on_press(move || {
                    save.set(false);
                })
                .into(),
        ]
    });
    Row::new([
        Widget::from(
            Button::new("Edit profile")
                .variant(ButtonVariant::Outline)
                .on_press(move || {
                    show.set(true);
                }),
        ),
        sheet.into(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .into()
}
