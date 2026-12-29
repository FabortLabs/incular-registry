use crate::ui::assistantui::research_report::{Progress, ResearchReport, Section};
use incular::prelude::*;

pub fn preview() -> Widget {
    let sections = [
        Section::new("How tides work", Progress::Done, 6)
            .text("The moon pulls the water on the near side a little more than the earth."),
        Section::new("Tide tables, then and now", Progress::Writing, 3)
            .text("The first printed tables were sold in harbours."),
        Section::new("Power from the tides", Progress::Waiting, 0),
    ];
    ResearchReport::new("The tides of the North Sea", sections).into()
}
