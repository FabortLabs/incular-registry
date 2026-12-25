use crate::ui::kokonutui::tool_approval::ToolApproval;
use incular::prelude::*;

pub fn preview() -> Widget {
    let test = ToolApproval::new("terminal", "Run the tests?", "cargo test --all", |_| {})
        .reason("To check that the change works.");
    SizedBox::new().width(400.0).child(test).into()
}

/// Destructive
pub fn destructive() -> Widget {
    let delete = ToolApproval::new(
        "database",
        "Delete old records?",
        "DELETE FROM logs WHERE year < 2020",
        |_| {},
    )
    .destructive();
    SizedBox::new().width(400.0).child(delete).into()
}
