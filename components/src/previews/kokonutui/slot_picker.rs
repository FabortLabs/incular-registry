use crate::ui::kokonutui::slot_picker::{SlotDay, SlotPicker};
use incular::prelude::*;

pub fn preview() -> Widget {
    let days = [
        SlotDay::new("Mon", "12", [(540, 660), (840, 960)]),
        SlotDay::new("Tue", "13", [(600, 690)]),
        SlotDay::new("Wed", "14", []),
        SlotDay::new("Thu", "15", [(540, 720)]),
        SlotDay::new("Fri", "16", [(780, 900)]),
    ];
    SizedBox::new()
        .width(380.0)
        .child(SlotPicker::new(days, |_| {}))
        .into()
}
