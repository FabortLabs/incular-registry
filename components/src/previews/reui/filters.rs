use crate::ui::reui::filters::{Comparison, Filter, FilterField, Filters};
use incular::prelude::*;

pub fn preview() -> Widget {
    let fields = [
        FilterField::choice("Status", ["Open", "Done", "Cancelled"]),
        FilterField::choice("Owner", ["Ada", "Grace", "Linus"]),
        FilterField::text("Title"),
    ];
    let filters = Signal::new(vec![
        Filter {
            field: 0,
            comparison: Comparison::IsNot,
            value: "Done".to_owned(),
        },
        Filter {
            field: 2,
            comparison: Comparison::Contains,
            value: "invoice".to_owned(),
        },
    ]);
    SizedBox::new()
        .width(460.0)
        .child(Filters::new(fields, filters))
        .into()
}
