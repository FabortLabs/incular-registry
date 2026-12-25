use crate::ui::{
    button::{Button, ButtonSize, ButtonVariant},
    kokonutui::stack_trace::{Frame, StackTrace},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let trace = StackTrace::new(
        "ParseError",
        "A price was empty in row 14",
        [
            Frame::new("parse_price", "src/csv.rs", 42).code([
                "fn parse_price(cell: &str) -> Result<u64> {",
                "    let cell = cell.trim();",
                "    let first = cell.chars().next().ok_or(Empty)?;",
                "    if first == '$' {",
                "        return cents(&cell[1..]);",
            ]),
            Frame::new("Iterator::map", "core/src/iter/map.rs", 88).library(),
            Frame::new("read_rows", "src/csv.rs", 17).code([
                "    rows.enumerate()",
                "        .map(|(at, row)| parse_row(at, &row?))",
                "        .collect()",
            ]),
            Frame::new("main", "src/main.rs", 9),
        ],
    )
    .actions([
        Button::new("Try again").size(ButtonSize::Small),
        Button::new("Copy")
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Small),
    ]);
    SizedBox::new().width(420.0).child(trace).into()
}
