use crate::ui::diceui::segmented_input::{Segment, SegmentedInput};
use incular::prelude::*;

/// The arrow keys go from field to field.
pub fn preview() -> Widget {
    let parts = [("Red", "59"), ("Green", "130"), ("Blue", "246")];
    let parts = parts.map(|(name, value)| {
        Segment::new(name, TextEditingController::with_text(value)).placeholder("0")
    });
    let input = SegmentedInput::new("Colour", parts);
    SizedBox::new().width(260.0).child(input).into()
}

/// Different widths
pub fn widths() -> Widget {
    let empty = TextEditingController::new;
    let input = SegmentedInput::new(
        "Address",
        [
            Segment::new("Street", empty())
                .placeholder("Street")
                .flex(4),
            Segment::new("Number", empty()).placeholder("No.").flex(2),
        ],
    );
    SizedBox::new().width(300.0).child(input).into()
}

/// Disabled
pub fn disabled() -> Widget {
    let parts = ["192", "168", "0", "1"];
    let parts = (1..).zip(parts).map(|(number, value)| {
        Segment::new(
            format!("Part {number}"),
            TextEditingController::with_text(value),
        )
    });
    let input = SegmentedInput::new("Server", parts).enabled(false);
    SizedBox::new().width(300.0).child(input).into()
}
