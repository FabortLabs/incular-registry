use crate::ui::{
    kibo::grouped_list::{GroupedItem, GroupedList, ListGroup},
    theme::hex,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let items = [
        ("Write the release notes", 0),
        ("Draw the new icon", 0),
        ("Fix the scrollbar", 1),
        ("Answer the survey", 2),
    ];
    let items = items.map(|(title, group)| GroupedItem::new(title, group));
    let groups = [
        ListGroup::new("Planned", hex(0x6b_72_80)),
        ListGroup::new("In progress", hex(0xf5_9e_0b)),
        ListGroup::new("Done", hex(0x10_b9_81)),
    ];
    SizedBox::new()
        .width(360.0)
        .child(GroupedList::new(groups, Signal::new(items.to_vec())))
        .into()
}
