# Date picker

A field that opens a calendar to pick a date.

```sh
cargo incular add date_picker
```

- Works with incular 0.1.6
- Also adds: calendar, date, field_popover

## Usage

```rust
use crate::ui::{date_picker::DatePicker, now::now};
use incular::prelude::*;

pub fn preview() -> Widget {
    let due = Signal::new(None);
    now(move |now| {
        let today = now.date();
        let picker = DatePicker::new("Due date", due.clone(), today)
            .calendar(|calendar| calendar.min(today));
        SizedBox::new().width(220.0).child(picker).into()
    })
}
```

## Examples

### Nothing picked

```rust
use crate::ui::{date::Date, date_picker::DatePicker};
use incular::prelude::*;

pub fn placeholder() -> Widget {
    let today = Date::new(2026, 3, 5).unwrap_or(Date::MIN);
    let picker = DatePicker::new("Birthday", Signal::new(None), today).placeholder("Pick a day");
    SizedBox::new().width(220.0).child(picker).into()
}
```

### Disabled

```rust
use crate::ui::{date::Date, date_picker::DatePicker};
use incular::prelude::*;

pub fn disabled() -> Widget {
    let today = Date::new(2026, 3, 5).unwrap_or(Date::MIN);
    let picker = DatePicker::new("Issued", Signal::new(Some(today)), today).enabled(false);
    SizedBox::new().width(220.0).child(picker).into()
}
```

## ui/date_picker.rs

```rust
//! A field that opens a calendar to pick a date.

use super::{calendar::Calendar, date::Date, field_popover::FieldPopover};
use incular::prelude::*;
use std::rc::Rc;

/// A date field bound to a signal you own. `None` shows the placeholder.
#[derive(Clone)]
pub struct DatePicker {
    label: String,
    selected: Signal<Option<Date>>,
    placeholder: String,
    enabled: bool,
    calendar: Calendar,
    on_change: Option<Rc<dyn Fn(Date)>>,
}

impl DatePicker {
    /// `label` is the accessible name; it is not drawn. `today` is marked in
    /// the calendar.
    #[must_use]
    pub fn new(label: impl Into<String>, selected: Signal<Option<Date>>, today: Date) -> Self {
        Self {
            label: label.into(),
            calendar: Calendar::new(selected.clone(), today),
            selected,
            placeholder: "Pick a date".into(),
            enabled: true,
            on_change: None,
        }
    }

    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Changes the calendar, such as its first and last day.
    #[must_use]
    pub fn calendar(mut self, change: impl FnOnce(Calendar) -> Calendar) -> Self {
        self.calendar = change(self.calendar);
        self
    }

    /// Called with the date the user picks.
    #[must_use]
    pub fn on_change(mut self, callback: impl Fn(Date) + 'static) -> Self {
        self.on_change = Some(Rc::new(callback));
        self
    }
}

impl From<DatePicker> for Widget {
    fn from(value: DatePicker) -> Self {
        Builder::new(move |_| {
            let (calendar, on_change) = (value.calendar.clone(), value.on_change.clone());
            let shown = value.selected.get().map(Date::long);
            FieldPopover::new(value.label.clone(), shown, move |_, panel| {
                let (panel, on_change) = (panel.clone(), on_change.clone());
                calendar
                    .clone()
                    .autofocus(true)
                    .on_pick(move |date| {
                        panel.close();
                        if let Some(on_change) = &on_change {
                            on_change(date);
                        }
                    })
                    .into()
            })
            .placeholder(value.placeholder.clone())
            .enabled(value.enabled)
            .scrolled(Calendar::WIDTH)
            .into()
        })
        .into()
    }
}
```
