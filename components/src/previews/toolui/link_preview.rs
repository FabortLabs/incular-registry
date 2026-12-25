use crate::ui::{theme::hex, toolui::link_preview::LinkPreview};
use incular::prelude::*;

pub fn preview() -> Widget {
    // Your picture goes here.
    let sky = LinearGradient::new(
        Offset::ZERO,
        Offset::new(360.0, 140.0),
        GradientStops::even(&[hex(0x38_64_b4), hex(0xf0_aa_78)]),
    );
    let card = LinkPreview::new("A week on the coast", "travel.example", || {})
        .description("Seven walks between lighthouses, with trains back.")
        .picture(Container::new().background(sky));
    SizedBox::new().width(360.0).child(card).into()
}
