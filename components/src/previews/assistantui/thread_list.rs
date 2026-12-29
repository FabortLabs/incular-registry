use crate::ui::assistantui::thread_list::{Thread, ThreadList};
use incular::prelude::*;

pub fn preview() -> Widget {
    let threads = [
        Thread::new("A trip around the islands", "Pinned"),
        Thread::new("High water this week", "Today").unread(),
        Thread::new("Which berth fits my boat?", "Today"),
        Thread::new("Old charts of the bay", "Last week"),
    ];
    let list = ThreadList::new(threads, Signal::new(Some(2)));
    SizedBox::new().width(280.0).child(list).into()
}
