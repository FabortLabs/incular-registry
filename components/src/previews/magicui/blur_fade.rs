use crate::ui::{card::Card, magicui::blur_fade::BlurFade};
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    let cards = [
        ("First", "This one comes at once."),
        ("Second", "This one waits a little."),
        ("Third", "And this one a little more."),
    ];
    let mut delay = Duration::ZERO;
    let cards = cards.map(|(title, text)| {
        delay += Duration::from_millis(200);
        BlurFade::new(Card::new().title(title).description(text)).delay(delay)
    });
    let cards = Column::new(cards)
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(12.0);
    SizedBox::new().width(320.0).child(cards).into()
}
