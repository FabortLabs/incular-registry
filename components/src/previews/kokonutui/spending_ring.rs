use crate::ui::kokonutui::spending_ring::SpendingRing;
use incular::prelude::*;

pub fn preview() -> Widget {
    let ring = SpendingRing::new(
        "November",
        [
            ("Rent", 92_000),
            ("Food", 41_250),
            ("Travel", 23_800),
            ("Books", 8_600),
            ("Other", 12_340),
        ],
    );
    SizedBox::new().width(300.0).child(ring).into()
}
