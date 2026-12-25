use crate::ui::astryx::transfer_list::TransferList;
use incular::prelude::*;

pub fn preview() -> Widget {
    let columns = [
        "Name", "Status", "Owner", "Due date", "Priority", "Estimate",
    ];
    let chosen = Signal::new(vec![0, 1]);
    SizedBox::new()
        .width(460.0)
        .child(TransferList::new("Columns", columns, chosen).height(240.0))
        .into()
}
