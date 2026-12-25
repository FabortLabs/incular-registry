use crate::ui::smoothui::undo_list::{Entry, UndoList};
use incular::prelude::*;

pub fn preview() -> Widget {
    let entries = Signal::new(vec![
        Entry::new(1, "Harbour plan.pdf", "2.4 MB, today"),
        Entry::new(2, "Tide table.csv", "18 kB, yesterday"),
        Entry::new(3, "Crew photo.jpg", "5.1 MB, last week"),
    ]);
    let list = UndoList::new("Recent files", entries, |_| {});
    SizedBox::new().width(360.0).child(list).into()
}
