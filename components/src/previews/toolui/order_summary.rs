use crate::ui::{
    theme::hex,
    toolui::order_summary::{OrderItem, OrderSummary},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let picture = |color| Container::new().color(color);
    let items = [
        OrderItem::new("Desk lamp", "€48.00")
            .detail("Green, 1 piece")
            .picture(picture(hex(0x3c_82_6a))),
        OrderItem::new("Notebook", "€18.00")
            .detail("Lined, 3 pieces")
            .picture(picture(hex(0xc8_78_46))),
    ];
    let summary = OrderSummary::new("Your order", items, "€70.90")
        .costs([("Subtotal", "€66.00"), ("Shipping", "€4.90")]);
    SizedBox::new().width(400.0).child(summary).into()
}
