use crate::ui::kokonutui::receipt_printer::{Bought, ReceiptPrinter};
use incular::prelude::*;

pub fn preview() -> Widget {
    ReceiptPrinter::new(
        "Corner Café",
        "Table 4, 9:12",
        [
            Bought::new("Flat white", 2, 450),
            Bought::new("Almond croissant", 1, 380),
            Bought::new("Oat milk", 2, 60),
        ],
    )
    .tax(112)
    .into()
}
