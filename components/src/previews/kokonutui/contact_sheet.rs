use crate::ui::{kokonutui::contact_sheet::ContactSheet, theme::hex};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};
use std::collections::BTreeSet;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(BTreeSet::from([1, 6])),
        |picked, _| {
            let frames = (0..8_u8).map(|index| {
                let tone = 0x30 + index * 0x14;
                let from = Offset::new(0.0, f32::from(index % 3) * 20.0);
                let light = tone.saturating_add(0x50);
                let light = Color::rgba(light, light, light, 255);
                let dark = GradientStops::even(&[light, hex(0x0026_2626)]);
                let picture = Container::new()
                    .background(LinearGradient::new(from, Offset::new(90.0, 62.0), dark))
                    .child(SizedBox::expand());
                (format!("Frame {}", index + 1), picture)
            });
            let sheet = ContactSheet::new("Roll 14", frames, picked.clone(), |_| {});
            SizedBox::new().width(420.0).child(sheet).into()
        },
    )
}
