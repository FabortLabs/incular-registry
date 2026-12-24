use crate::ui::{
    accordion::{Accordion, AccordionItem},
    theme::Theme,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let open = Signal::new(Some("shipping"));
    Accordion::single(
        open,
        [
            question(
                "shipping",
                "How long does shipping take?",
                "Two to four working days. We send a tracking link when your order leaves.",
            ),
            question(
                "returns",
                "Can I return an order?",
                "Yes, within 30 days of delivery.",
            ),
            question(
                "gift",
                "Do you wrap gifts?",
                "Yes. Choose gift wrapping at checkout.",
            ),
        ],
    )
    .into()
}

fn question(
    value: &'static str,
    title: &str,
    answer: &'static str,
) -> AccordionItem<&'static str> {
    AccordionItem::new(value, title, move || {
        Builder::new(move |context| {
            Text::new(answer)
                .style(Theme::text(Theme::of(context).muted_foreground))
                .into()
        })
        .into()
    })
}
