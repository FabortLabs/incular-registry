use crate::ui::toolui::{
    plan::{Plan, Task},
    task_state::TaskState,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let tasks = [
        Task::new("Read the old reports", TaskState::Done),
        Task::new("Collect this year's numbers", TaskState::Done),
        Task::new("Write the summary", TaskState::Running).detail("Two of five pages"),
        Task::new("Draw the charts", TaskState::Pending),
        Task::new("Check the spelling", TaskState::Pending),
        Task::new("Print it", TaskState::Cancelled),
    ];
    let plan = Plan::new("Yearly report", tasks).description("Ready by Friday.");
    SizedBox::new().width(400.0).child(plan).into()
}
