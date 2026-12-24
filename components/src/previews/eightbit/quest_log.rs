use crate::ui::eightbit::quest_log::{Quest, QuestLog, QuestStatus};
use incular::prelude::*;

pub fn preview() -> Widget {
    QuestLog::new(
        "QUESTS",
        [
            Quest::new("Slay the dragon", "It sleeps at noon.", QuestStatus::Active),
            Quest::new("Find the key", "Under the mill.", QuestStatus::Completed),
            Quest::new("Meet the king", "Needs level 10.", QuestStatus::Pending),
        ],
    )
    .into()
}
