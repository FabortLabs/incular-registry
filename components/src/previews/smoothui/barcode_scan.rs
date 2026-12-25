use crate::ui::smoothui::barcode_scan::BarcodeScan;
use incular::prelude::*;

pub fn preview() -> Widget {
    BarcodeScan::new("order 4021", "ORDER-4021").into()
}

/// A long code
///
/// The bars become thinner, so that the code fits.
pub fn long() -> Widget {
    BarcodeScan::new("a parcel", "PKG 7731-2026-EU-0048")
        .size(Size::new(320.0, 64.0))
        .into()
}
