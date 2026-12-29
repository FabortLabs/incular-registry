use crate::ui::assistantui::worked_steps::{Term, WorkedSteps};
use incular::prelude::*;

pub fn preview() -> Widget {
    let plain = Term::plain;
    let speed = || Term::fraction([plain("2 · 24 km")], [plain("1.5 h + 2.5 h")]);
    WorkedSteps::new("The mean speed there and back")
        .step([
            plain("v ="),
            Term::fraction(
                [plain("2 · s")],
                [
                    plain("t"),
                    Term::below("1"),
                    plain(" + t"),
                    Term::below("2"),
                ],
            ),
        ])
        .because([plain("v ="), speed()], "24 km each way")
        .because([plain("v = 12 km/h")], "48 km in 4 hours")
        .into()
}
