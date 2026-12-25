use crate::ui::toolui::approval_card::{ApprovalCard, Decision};
use incular::prelude::*;

pub fn preview() -> Widget {
    let decision = Signal::new(None);
    let card = ApprovalCard::new("Send the invoice?", decision)
        .description("It goes out by email right away.")
        .facts([("To", "accounts@example.com"), ("Amount", "€1,240.00")])
        .labels("Send", "Not now")
        .on_decide(|decision| {
            if decision == Decision::Approved {
                // Send it here.
            }
        });
    SizedBox::new().width(400.0).child(card).into()
}
