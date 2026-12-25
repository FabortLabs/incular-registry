use crate::ui::{astryx::date_range_input::DateRangeInput, calendar::DateRange, date::Date};
use incular::prelude::*;

fn sample(range: Option<DateRange>, today: Date) -> DateRangeInput {
    DateRangeInput::new("Dates of the stay", Signal::new(range), today)
}

pub fn preview() -> Widget {
    let Some(today) = Date::new(2026, 5, 20) else {
        return SizedBox::shrink().into();
    };
    let back = |days: i32| DateRange {
        start: today.add_days(-days),
        end: Some(today),
    };
    let input = sample(Some(back(6)), today).shortcuts([
        ("Last 7 days", back(6)),
        ("Last 30 days", back(29)),
        ("This month", back(19)),
    ]);
    SizedBox::new().width(320.0).child(input).into()
}

/// Empty
pub fn empty() -> Widget {
    let Some(today) = Date::new(2026, 5, 20) else {
        return SizedBox::shrink().into();
    };
    let input = sample(None, today);
    SizedBox::new().width(320.0).child(input).into()
}
