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

/// Only the line, with the change since the period before
pub fn with_change() -> Widget {
    let days = [
        ("Monday", 812.0),
        ("Tuesday", 930.0),
        ("Wednesday", 1_104.0),
        ("Thursday", 988.0),
        ("Friday", 1_240.0),
        ("Saturday", 1_020.0),
        ("Sunday", 1_318.0),
    ];
    let card = StatFlow::new("Sessions", days).plain().change(12.4);
    SizedBox::new().width(300.0).child(card).into()
}
