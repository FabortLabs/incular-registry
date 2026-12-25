use crate::ui::wigggle::goals::Goals;
use incular::prelude::*;

pub fn preview() -> Widget {
    Goals::new("This week")
        .goal("Kilometres", 32, 40)
        .goal("Pages", 210, 250)
        .goal("Early nights", 2, 7)
        .into()
}
