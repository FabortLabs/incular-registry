use crate::ui::eightbit::{
    button::{Button, ButtonVariant},
    dialog::Dialog,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let open = Signal::new(false);
    let show = open.clone();
    let dialog = Dialog::new(
        "Leave the dungeon?",
        "What you did not save is lost.",
        open.clone(),
        move || {
            let (stay, leave) = (open.clone(), open.clone());
            vec![
                Button::new("Stay")
                    .variant(ButtonVariant::Outline)
                    .on_press(move || {
                        stay.set(false);
                    })
                    .into(),
                Button::new("Leave")
                    .variant(ButtonVariant::Destructive)
                    .on_press(move || {
                        leave.set(false);
                    })
                    .into(),
            ]
        },
    );
    let button = Button::new("Go up").on_press(move || {
        show.set(true);
    });
    Row::new([Widget::from(button), dialog.into()])
        .main_axis_size(MainAxisSize::Min)
        .into()
}
