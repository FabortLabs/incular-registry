use crate::ui::ncdai::work_experience::{Employer, Position, WorkExperience, YearMonth};
use incular::prelude::*;

pub fn preview() -> Widget {
    let fieldnote = [
        Position::new("Design engineer", YearMonth::new(2024, 7))
            .kind("Full-time")
            .about(
                "Builds the design system that three apps share, and moved the oldest of \
                 them onto it without a pause in releases.",
            )
            .skills(["Rust", "Figma", "Accessibility"])
            .open(),
        Position::new("Frontend developer", YearMonth::new(2022, 10))
            .to(YearMonth::new(2024, 6))
            .kind("Full-time")
            .about("Wrote the first version of the editor.")
            .skills(["TypeScript", "CSS"]),
    ];
    let harbor = [Position::new("Intern", YearMonth::new(2022, 3))
        .to(YearMonth::new(2022, 8))
        .kind("Part-time")
        .about("Made the timetable readable on a phone.")
        .skills(["Maps"])];
    WorkExperience::new(
        [
            Employer::new("Fieldnote", fieldnote),
            Employer::new("Harbor Lines", harbor),
        ],
        YearMonth::new(2026, 12),
    )
    .into()
}
