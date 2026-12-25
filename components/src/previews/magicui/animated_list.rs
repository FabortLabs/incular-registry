use crate::ui::{item::Item, magicui::animated_list::AnimatedList};
use incular::prelude::*;

pub fn preview() -> Widget {
    let news = [
        ("Payment received", "€42 from Grace"),
        ("New member", "Alan joined the team"),
        ("Comment", "Radia answered you"),
        ("Order shipped", "It comes on Tuesday"),
        ("Meeting", "Starts in ten minutes"),
    ];
    let items = news.map(|(title, text)| Item::new(title).description(text).outlined(true));
    let items = items.map(|item| Padding::new(EdgeInsets::only(0.0, 0.0, 0.0, 8.0), item));
    SizedBox::new()
        .width(340.0)
        .child(AnimatedList::new(76.0, items))
        .into()
}
