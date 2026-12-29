use crate::ui::{
    marks::{Mark, mark},
    wigggle::habit::Habit,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Habit::new("Write a page", 12, Signal::new(false), |color, size| {
        mark(Mark::Pencil, size, color)
    })
    .into()
}
