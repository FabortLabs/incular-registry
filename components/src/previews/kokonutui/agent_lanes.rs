use crate::ui::kokonutui::agent_lanes::{AgentLanes, Lane, LaneStep, StepState};
use incular::prelude::*;

pub fn preview() -> Widget {
    AgentLanes::new(
        "Add search to the docs",
        [
            Lane::new(
                "Planner",
                [
                    LaneStep::new("Read the issue", 0.0, 6.0),
                    LaneStep::new("Split the work", 6.0, 11.0),
                ],
            ),
            Lane::new(
                "Backend",
                [
                    LaneStep::new("Index the pages", 11.0, 24.0),
                    LaneStep::new("Tests", 24.0, 30.0).state(StepState::Failed),
                    LaneStep::new("Fix", 30.0, 38.0),
                ],
            ),
            Lane::new(
                "Interface",
                [
                    LaneStep::new("Search box", 11.0, 27.0),
                    LaneStep::new("Results", 27.0, 40.0).state(StepState::Running),
                ],
            ),
        ],
    )
    .into()
}
