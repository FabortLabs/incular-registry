use crate::ui::wigggle::quick_task::QuickTask;
use incular::prelude::*;

pub fn preview() -> Widget {
    QuickTask::new("New task", ["To do", "Doing", "Done"], |_, _| {}).into()
}
