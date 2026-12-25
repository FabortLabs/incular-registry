use crate::ui::{
    astryx::metadata_list::MetadataList,
    badge::{Badge, BadgeVariant},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let order = MetadataList::new("Order")
        .item(
            "Status",
            Badge::new("Shipped").variant(BadgeVariant::Secondary),
        )
        .text("Order", "4821")
        .text("Placed", "3 March 2026")
        .text("Carrier", "Royal Mail")
        .text("Weight", "1.2 kg")
        .limit(4);
    SizedBox::new().width(320.0).child(order).into()
}
