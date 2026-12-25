use crate::ui::kokonutui::tip_selector::{Tip, TipSelector};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(Some(Tip::Percent(15))),
        |tip, _| {
            SizedBox::new()
                .width(300.0)
                .child(TipSelector::new(4250, tip.clone(), |_| {}))
                .into()
        },
    )
}
