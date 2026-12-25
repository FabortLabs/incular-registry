use crate::ui::{drawing::scatter, kokonutui::activity_terrain::ActivityTerrain};
use incular::prelude::*;

pub fn preview() -> Widget {
    // More in the middle of the week and of the year.
    let days = (0..26 * 7_u16).map(|day| {
        let busy = [3, 9, 11, 10, 8, 5, 1][usize::from(day % 7)];
        let season = if (60..130).contains(&day) { 2 } else { 1 };
        let some = scatter(day * 7 + 3);
        if some < 0.25 {
            0
        } else if some < 0.6 {
            busy * season / 2
        } else {
            busy * season
        }
    });
    let terrain = ActivityTerrain::new("Commits", days);
    SizedBox::new().width(430.0).child(terrain).into()
}
