use crate::ui::diceui::listbox::{Listbox, ListboxItem};
use incular::prelude::*;
use std::collections::BTreeSet;

fn example(width: f32, picked: usize, build: fn(Signal<BTreeSet<usize>>) -> Listbox) -> Widget {
    Widget::with_mounted_value(
        move || Signal::new(BTreeSet::from([picked])),
        move |picked, _| {
            let list = build(picked.clone());
            SizedBox::new().width(width).child(list).into()
        },
    )
}

pub fn preview() -> Widget {
    example(320.0, 1, |picked| {
        let items = [
            ListboxItem::new("Everyone").about("Anyone with the link can open it"),
            ListboxItem::new("Your team").about("The 12 people of Northside"),
            ListboxItem::new("Only you").about("Nobody else can open it"),
            ListboxItem::new("Guests")
                .about("Comes with the Team plan")
                .enabled(false),
        ];
        Listbox::new("Who can see this", items, picked)
    })
}

/// Groups
pub fn groups() -> Widget {
    example(320.0, 0, |picked| {
        let items = [
            ListboxItem::new("Mentions").group("Messages"),
            ListboxItem::new("Replies").group("Messages"),
            ListboxItem::new("Weekly summary").group("Email"),
            ListboxItem::new("Product news").group("Email"),
        ];
        Listbox::new("Tell me about", items, picked).several()
    })
}

/// Grid
pub fn grid() -> Widget {
    example(520.0, 4, |picked| {
        let items = [
            ListboxItem::new("Espresso").about("Short and strong"),
            ListboxItem::new("Filter").about("Light, by the pot"),
            ListboxItem::new("Cold brew").about("Steeped overnight"),
            ListboxItem::new("Flat white").about("A double, with milk"),
            ListboxItem::new("Cortado").about("Half milk, half coffee"),
            ListboxItem::new("Mocha").about("With dark chocolate"),
        ];
        Listbox::new("Drinks", items, picked).columns(3).several()
    })
}
