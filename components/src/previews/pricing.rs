use crate::ui::pricing::{Period, Plan, Pricing};
use incular::prelude::*;

pub fn preview() -> Widget {
    let plans = [
        Plan::new("Dinghy", "$0", "$0")
            .about("To try it out.")
            .features(["1 boat", "Tides for a day"])
            .action("Start"),
        Plan::new("Sloop", "$12", "$9")
            .about("For one crew.")
            .features(["5 boats", "Tides for a month", "Logbook"])
            .best(),
        Plan::new("Fleet", "$48", "$39")
            .about("For a harbour.")
            .features(["Any number of boats", "Tides for a year", "Roles"]),
    ];
    let pricing = Pricing::new(plans, Signal::new(Period::Year), |_| {}).saving("Save 20 %");
    Padding::new(EdgeInsets::all(24.0), pricing).into()
}
