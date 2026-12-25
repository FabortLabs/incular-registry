use crate::ui::neobrutalism::{
    button::{Button, ButtonVariant},
    dialog::Dialog,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let open = Signal::new(false);
    let show = open.clone();
    let dialog = Dialog::new(
        "Throw it all away?",
        "Your three drafts go with it.",
        open.clone(),
        move || {
            let (keep, throw) = (open.clone(), open.clone());
            vec![
                Button::new("Keep")
                    .variant(ButtonVariant::Neutral)
                    .on_press(move || {
                        keep.set(false);
                    })
                    .into(),
                Button::new("Throw away")
                    .on_press(move || {
                        throw.set(false);
                    })
                    .into(),
            ]
        },
    );
    let button = Button::new("Empty the bin").on_press(move || {
        show.set(true);
    });
    Row::new([Widget::from(button), dialog.into()])
        .main_axis_size(MainAxisSize::Min)
        .into()
}
