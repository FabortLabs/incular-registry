use crate::ui::checkbox::Checkbox;
use incular::prelude::*;

pub fn preview() -> Widget {
    Checkbox::new("Accept the terms", Signal::new(true)).into()
}

/// Several
pub fn several() -> Widget {
    Column::new([
        Checkbox::new("Comments", Signal::new(true)),
        Checkbox::new("Mentions", Signal::new(true)),
        Checkbox::new("News", Signal::new(false)),
    ])
    .main_axis_size(MainAxisSize::Min)
    .cross_axis_alignment(CrossAxisAlignment::Start)
    .spacing(12.0)
    .into()
}

/// Indeterminate
///
/// For a box over others, of which some are on.
pub fn indeterminate() -> Widget {
    Checkbox::new("Select all", Signal::new(false))
        .indeterminate(true)
        .into()
}

/// Without a visible label
///
/// Where the place says what it is for, as in a table. Screen readers still
/// say the label.
pub fn label_hidden() -> Widget {
    Checkbox::new("Select invoice 12", Signal::new(false))
        .label_hidden(true)
        .into()
}

/// Disabled
pub fn disabled() -> Widget {
    Column::new([
        Checkbox::new("Not available", Signal::new(false)).enabled(false),
        Checkbox::new("Always on", Signal::new(true)).enabled(false),
    ])
    .main_axis_size(MainAxisSize::Min)
    .cross_axis_alignment(CrossAxisAlignment::Start)
    .spacing(12.0)
    .into()
}
