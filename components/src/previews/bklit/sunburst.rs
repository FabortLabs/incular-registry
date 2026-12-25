use crate::ui::bklit::sunburst::{Sunburst, SunburstPart};
use incular::prelude::*;

pub fn preview() -> Widget {
    let part = SunburstPart::new;
    let parts = [
        SunburstPart::of(
            "Food",
            [
                part("Groceries", 420.0),
                part("Eating out", 180.0),
                part("Coffee", 60.0),
            ],
        ),
        SunburstPart::of(
            "Home",
            [
                part("Rent", 900.0),
                SunburstPart::of("Energy", [part("Power", 90.0), part("Heating", 140.0)]),
            ],
        ),
        SunburstPart::of("Travel", [part("Trains", 160.0), part("Bike", 40.0)]),
    ];
    Sunburst::new("Spending in May", parts).into()
}
