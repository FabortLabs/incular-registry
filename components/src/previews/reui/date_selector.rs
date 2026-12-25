use crate::ui::{
    date::Date,
    reui::date_selector::{DateRule, DateSelector, Span, Unit, When},
};
use incular::prelude::*;

fn sample(when: When, unit: Unit, from: (u16, u8, u8), to: Option<(u16, u8, u8)>) -> Widget {
    let span = |(year, month, day)| Date::new(year, month, day).map(|date| Span::of(unit, date));
    let Some(today) = Date::new(2026, 5, 20) else {
        return SizedBox::shrink().into();
    };
    let rule = DateRule {
        when,
        unit,
        from: span(from),
        to: to.and_then(span),
    };
    DateSelector::new(Signal::new(rule), today).into()
}

pub fn preview() -> Widget {
    sample(When::Between, Unit::Day, (2026, 5, 11), Some((2026, 5, 15)))
}

/// Quarters
pub fn quarters() -> Widget {
    sample(When::After, Unit::Quarter, (2026, 1, 1), None)
}

/// Months
pub fn months() -> Widget {
    sample(When::Between, Unit::Month, (2026, 2, 1), Some((2026, 4, 1)))
}
