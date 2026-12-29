use crate::ui::cult::instructions::{Instruction, Instructions};
use incular::prelude::*;

pub fn preview() -> Widget {
    let instructions = vec![
        Instruction::new("Short answers", "Answer in three sentences at most.").on(),
        Instruction::new(
            "Metric units",
            "Give every length in meters and every weight in kilograms.",
        ),
        Instruction::new(
            "Explain the code",
            "Say in plain words what each block of code does.",
        ),
    ];
    Instructions::new(Signal::new(instructions)).into()
}
