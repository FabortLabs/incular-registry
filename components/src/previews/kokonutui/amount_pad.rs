use crate::ui::kokonutui::amount_pad::AmountPad;
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(2_450),
        |amount, _| {
            let pad = AmountPad::new(amount.clone(), |_| {}).presets([1_000, 2_500, 5_000]);
            SizedBox::new().width(280.0).child(pad).into()
        },
    )
}
