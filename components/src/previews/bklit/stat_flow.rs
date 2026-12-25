use crate::ui::bklit::stat_flow::StatFlow;
use incular::prelude::*;

pub fn preview() -> Widget {
    let months = [
        ("January", 3_120.0),
        ("February", 3_480.0),
        ("March", 3_260.0),
        ("April", 3_910.0),
        ("May", 4_120.0),
        ("June", 3_980.0),
        ("July", 4_640.0),
    ];
    let card = StatFlow::new("Revenue", months).unit("€");
    SizedBox::new().width(300.0).child(card).into()
}
