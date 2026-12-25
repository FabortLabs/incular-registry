use crate::ui::{
    button::{Button, ButtonVariant},
    diceui::responsive_dialog::ResponsiveDialog,
    input::Input,
};
use incular::prelude::*;

fn example(narrow: f32) -> Widget {
    let (open, name) = (Signal::new(false), TextEditingController::with_text("Ada"));
    let start = open.clone();
    let button = Button::new("Edit your name").on_press(move || {
        start.set(true);
    });
    let close = open.clone();
    let dialog = ResponsiveDialog::new("Your name", open, move |_| {
        Input::new("Name", name.clone()).into()
    })
    .description("Everyone in your team can see it.")
    .actions(move || {
        let (cancel, save) = (close.clone(), close.clone());
        vec![
            Button::new("Cancel")
                .variant(ButtonVariant::Outline)
                .on_press(move || {
                    cancel.set(false);
                })
                .into(),
            Button::new("Save")
                .on_press(move || {
                    save.set(false);
                })
                .into(),
        ]
    })
    .narrow_below(narrow);
    Column::new([Widget::from(button), dialog.into()])
        .main_axis_size(MainAxisSize::Min)
        .into()
}

/// In a wide window it is a dialog.
pub fn preview() -> Widget {
    example(300.0)
}

/// In a narrow window
pub fn narrow() -> Widget {
    example(4000.0)
}
