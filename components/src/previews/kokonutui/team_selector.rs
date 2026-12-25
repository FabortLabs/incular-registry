use crate::ui::kokonutui::team_selector::TeamSelector;
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(4),
        |seats, _| {
            let people = [
                "Ines Duarte",
                "Tom Brandt",
                "Aiko Mori",
                "Sam Okafor",
                "Lena Fischer",
            ];
            TeamSelector::new("How large is the team?", seats.clone(), people)
                .most(8)
                .into()
        },
    )
}
