use crate::ui::{
    kokonutui::save_button::{Collection, SaveButton},
    theme::hex,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || {
            let collections = vec![
                Collection::new("Weekend trips", hex(0x00f9_7316), 12),
                Collection::new("Tokyo 2027", hex(0x000e_a5e9), 31),
                Collection::new("Places to eat", hex(0x0010_b981), 48),
            ];
            (Signal::new(collections), Signal::new(None))
        },
        |(collections, saved), _| {
            let button = SaveButton::new(collections.clone(), saved.clone());
            SizedBox::new()
                .height(330.0)
                .child(Align::new(Alignment::TOP_CENTER, button))
                .into()
        },
    )
}
