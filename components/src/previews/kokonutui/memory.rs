use crate::ui::kokonutui::memory::{Fact, MemoryList};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || {
            Signal::new(vec![
                Fact::new("About you", "Lives in Lisbon"),
                Fact::new("Food", "Does not eat meat"),
                Fact::new("Food", "Likes it very spicy"),
                Fact::new("Work", "Wants short answers"),
            ])
        },
        |facts, _| {
            SizedBox::new()
                .width(360.0)
                .child(MemoryList::new(facts.clone()))
                .into()
        },
    )
}
