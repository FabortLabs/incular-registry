use crate::ui::{neobrutalism::accordion::Accordion, theme::Theme};
use incular::prelude::*;

fn answer(text: &'static str) -> Widget {
    Builder::new(move |context| {
        let color = Theme::of(context).foreground;
        Text::new(text).style(Theme::text(color)).into()
    })
    .into()
}

pub fn preview() -> Widget {
    Accordion::new(Signal::new(Some(0)))
        .section("Is it loud?", || {
            answer("Yes. Thick lines, hard shadows and strong colours.")
        })
        .section("Can I change the colour?", || {
            answer("Edit the colours in brutal.rs, once for the whole group.")
        })
        .into()
}
