use crate::ui::smoothui::pinned_list::{PinItem, PinnedList};
use incular::prelude::*;

pub fn preview() -> Widget {
    let items = [
        PinItem::new("Harbour", "12 boats"),
        PinItem::new("Workshop", "3 people"),
        PinItem::new("Kitchen", "Closed today"),
        PinItem::new("Library", "Open until six"),
    ];
    let list = PinnedList::new(items, Signal::new(vec![2])).most(3);
    SizedBox::new().width(340.0).child(list).into()
}
