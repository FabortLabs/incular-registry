use crate::ui::kokonutui::status_island::{IslandTask, StatusIsland, TaskState};
use incular::prelude::*;

pub fn preview() -> Widget {
    StatusIsland::new([
        IslandTask::new("Uploading photos", TaskState::Running(Some(64))),
        IslandTask::new("Making thumbnails", TaskState::Running(None)),
        IslandTask::new("Backup", TaskState::Done),
    ])
    .into()
}

/// Something failed
pub fn failed() -> Widget {
    StatusIsland::new([
        IslandTask::new("Uploading photos", TaskState::Done),
        IslandTask::new("Publishing the album", TaskState::Failed),
    ])
    .into()
}
