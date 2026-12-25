use crate::ui::eightbit::game_menu::GameMenu;
use incular::prelude::*;

pub fn preview() -> Widget {
    GameMenu::new("Barrel Quest")
        .note("Version 1.4")
        .line("New game", || {})
        .line("Continue", || {})
        .line("Options", || {})
        .line("Quit", || {})
        .into()
}

/// While the game waits
///
/// A line can be locked.
pub fn paused() -> Widget {
    GameMenu::new("Paused")
        .line("Resume", || {})
        .locked("Save, not in a fight")
        .line("Leave", || {})
        .into()
}
