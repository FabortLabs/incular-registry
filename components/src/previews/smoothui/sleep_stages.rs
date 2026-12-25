use crate::ui::smoothui::sleep_stages::{SleepStages, Stage};
use incular::prelude::*;

pub fn preview() -> Widget {
    SleepStages::new(
        "Last night",
        (22, 48),
        [
            (Stage::Awake, 14),
            (Stage::Light, 38),
            (Stage::Deep, 62),
            (Stage::Light, 30),
            (Stage::Dreaming, 18),
            (Stage::Light, 52),
            (Stage::Deep, 46),
            (Stage::Awake, 6),
            (Stage::Light, 34),
            (Stage::Dreaming, 41),
            (Stage::Light, 58),
            (Stage::Dreaming, 55),
            (Stage::Awake, 9),
        ],
    )
    .into()
}
