use crate::ui::{
    button::{Button, ButtonVariant},
    smoothui::parcel_stack::ParcelStack,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(3_usize),
        |count, _| {
            let more = count.clone();
            let add = Button::new("One more")
                .variant(ButtonVariant::Outline)
                .enabled(count.get() < 4)
                .on_press(move || {
                    more.update(|count| *count += 1);
                });
            let pile = ParcelStack::new("Send the top parcel", count.clone(), 4);
            Column::new([Widget::from(pile), add.into()])
                .main_axis_size(MainAxisSize::Min)
                .spacing(16.0)
                .into()
        },
    )
}
