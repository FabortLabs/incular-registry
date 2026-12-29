use crate::ui::wigggle::event::Event;
use incular::prelude::*;

pub fn preview() -> Widget {
    let notes = Signal::new("Bring the old X-rays, and ask about the night guard.".to_owned());
    Event::new("12 June", "Dentist", "8:45", "Quay Street 4", notes, |_| {}).into()
}
