use crate::ui::kokonutui::uptime_card::{Day, UptimeCard};
use incular::prelude::*;

pub fn preview() -> Widget {
    let days = |odd: Vec<(u8, Day)>| {
        (0..45_u8).map(move |index| {
            let found = odd.iter().find(|(day, _)| *day == index);
            found.map_or(Day::Up, |(_, day)| day.clone())
        })
    };
    let card = UptimeCard::new("Status")
        .service(
            "Website",
            days(vec![(20, Day::Down(42, "A disk was full.".into()))]),
        )
        .service(
            "Uploads",
            days(vec![
                (0, Day::Unknown),
                (1, Day::Unknown),
                (31, Day::Degraded(90, "The queue was long.".into())),
            ]),
        );
    SizedBox::new().width(420.0).child(card).into()
}
