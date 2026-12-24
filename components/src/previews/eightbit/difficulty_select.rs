use crate::ui::eightbit::difficulty_select::DifficultySelect;
use incular::prelude::*;

pub fn preview() -> Widget {
    let difficulty = Signal::new(1);
    let options = [(0, "Easy"), (1, "Normal"), (2, "Hard"), (3, "Nightmare")];
    let menu = DifficultySelect::new("DIFFICULTY", difficulty, options);
    SizedBox::new().width(260.0).child(menu).into()
}
