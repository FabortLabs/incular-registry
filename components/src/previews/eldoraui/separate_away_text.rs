use crate::ui::eldoraui::separate_away_text::SeparateAwayText;
use incular::prelude::*;

pub fn preview() -> Widget {
    SeparateAwayText::new("Here comes", "the rain").into()
}
