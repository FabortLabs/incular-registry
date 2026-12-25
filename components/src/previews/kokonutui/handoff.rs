use crate::ui::{
    kokonutui::handoff::{Handoff, HandoffState},
    timer::every,
};
use incular::prelude::*;
use std::time::Duration;

const PEOPLE: [&str; 3] = ["Nora Lind", "Theo Marsh", "Ama Boateng"];

fn handoff(state: HandoffState) -> Handoff {
    Handoff::new("Billing team", PEOPLE, state).shared([
        "Two charges of $24.00 on 3 November",
        "One of them is to be paid back",
    ])
}

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || (Signal::new(3_u16), Signal::new(true)),
        |(place, waiting), _| {
            // Stands in for the line moving on.
            let (next, stop, stay) = (place.clone(), waiting.clone(), waiting.clone());
            let tick = move || {
                next.update(|place| *place -= 1);
                if next.get_untracked() == 0 {
                    stop.set(false);
                }
            };
            let state = match place.get() {
                0 => HandoffState::Joined("Nora Lind".to_owned()),
                place => HandoffState::Waiting(place),
            };
            let card = handoff(state).on_stay(move || {
                stay.set(false);
            });
            let card = SizedBox::new().width(360.0).child(card);
            every(Duration::from_secs(3), waiting.clone(), tick, card)
        },
    )
}

/// Someone joined
pub fn joined() -> Widget {
    let card = handoff(HandoffState::Joined("Nora Lind".to_owned()));
    SizedBox::new().width(360.0).child(card).into()
}
