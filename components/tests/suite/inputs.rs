//! Sliders, calendars and date pickers.

use crate::support::{Harness, center};
use incular::{
    prelude::*,
    semantics::{Role, SemanticAction},
};
use incular_registry_components::ui::{
    calendar::{Calendar, DateRange},
    date::{Date, Weekday},
    date_picker::DatePicker,
    slider::Slider,
    theme::Theme,
};
use std::{cell::RefCell, rc::Rc};

fn show(content: impl Into<Widget>) -> Harness {
    Harness::new(Theme::light(), Container::new().width(400.0).child(content))
}

fn log<T: 'static>() -> (Rc<RefCell<Vec<T>>>, impl Fn(T) + Clone + 'static) {
    let log = Rc::new(RefCell::new(Vec::new()));
    let sink = log.clone();
    (log, move |value| sink.borrow_mut().push(value))
}

fn act(app: &mut Harness, role: Role, label: &str, action: SemanticAction) -> bool {
    let id = app.node(role, label).id;
    let done = app.runtime.dispatch_semantic_action(id, action);
    app.settle();
    done
}

#[test]
fn a_slider_works_by_key_pointer_and_screen_reader() {
    let value = Signal::new(50.0);
    let (changes, record) = log();
    let mut app = show(
        Slider::new("Volume", value.clone())
            .scale(0.0, 100.0, 5.0)
            .on_change(record),
    );
    app.key(Code::Tab);
    for (key, expected) in [
        (Code::ArrowRight, "55"),
        (Code::ArrowDown, "50"),
        (Code::PageUp, "100"),
        (Code::Home, "0"),
        (Code::ArrowLeft, "0"),
        (Code::End, "100"),
    ] {
        app.key(key);
        assert_eq!(value.get().to_string(), expected, "{key:?}");
    }
    assert_eq!(changes.borrow().len(), 5, "the stop at 0 is no change");
    assert!(act(
        &mut app,
        Role::Slider,
        "Volume",
        SemanticAction::Decrement
    ));
    assert_eq!(value.get().to_string(), "95");
    // The slider is 400 wide in a 640 window, so its middle is at 320.
    let thumb = center(app.node(Role::Slider, "Volume").bounds);
    app.drag(thumb, Offset::new(320.0, thumb.y));
    assert_eq!(value.get().to_string(), "50");
    app.click_at(Offset::new(130.0, thumb.y));
    assert_eq!(
        value.get().to_string(),
        "0",
        "a press on the track moves the thumb"
    );
}

#[test]
fn a_range_slider_keeps_its_ends_in_order() {
    let range = Signal::new((20.0, 60.0));
    let mut app = show(Slider::range("From", "To", range.clone()));
    app.key(Code::Tab);
    app.key(Code::End);
    assert_eq!(format!("{:?}", range.get()), "(60.0, 60.0)");
    app.key(Code::Tab);
    app.key(Code::Home);
    assert_eq!(format!("{:?}", range.get()), "(60.0, 60.0)");
    app.key(Code::ArrowRight);
    assert_eq!(format!("{:?}", range.get()), "(60.0, 61.0)");
}

#[test]
fn a_right_to_left_slider_is_mirrored() {
    let value = Signal::new(20.0);
    let slider = Slider::new("Volume", value.clone());
    let mut app = show(Directionality::new(TextDirection::Rtl, slider));
    assert!(app.node(Role::Slider, "Volume").bounds.origin.x > 320.0);
    app.key(Code::Tab);
    app.key(Code::ArrowLeft);
    assert_eq!(value.get().to_string(), "21");
}

fn date(text: &str) -> Date {
    text.parse().expect("a date")
}

#[test]
fn dates_are_checked_and_written_in_iso_form() {
    assert_eq!(
        Date::new(2024, 2, 29)
            .map(|date| date.to_string())
            .as_deref(),
        Some("2024-02-29")
    );
    assert_eq!(Date::new(1900, 2, 29), None);
    assert_eq!(Date::new(2026, 0, 1), None);
    assert_eq!(date("0001-01-01"), Date::MIN);
    for wrong in [
        "2026-3-5",
        "2026-02-30",
        "2026/02/03",
        "+026-02-03",
        "",
        "2026-02-é",
    ] {
        assert!(wrong.parse::<Date>().is_err(), "{wrong}");
    }
}

#[test]
fn date_arithmetic_follows_the_calendar() {
    assert_eq!(date("2026-03-05").weekday(), Weekday::Thursday);
    assert_eq!(date("2000-01-01").weekday(), Weekday::Saturday);
    assert_eq!(date("2024-02-28").add_days(2), date("2024-03-01"));
    assert_eq!(date("2026-01-01").add_days(-1), date("2025-12-31"));
    assert_eq!(date("2024-01-31").add_months(1), date("2024-02-29"));
    assert_eq!(date("2026-01-15").add_months(-13), date("2024-12-15"));
    assert_eq!(Date::MIN.add_days(-1), Date::MIN);
    assert_eq!(Date::MIN.add_months(-1), Date::MIN);
    assert_eq!(Date::MAX.add_days(1), Date::MAX);
    assert_eq!(Date::MAX.add_months(i32::MAX), Date::MAX);
    // Every day of 800 years follows the one before it.
    let (mut day, mut weekday) = (date("1600-01-01"), 5);
    for _ in 0..292_194 {
        let next = day.add_days(1);
        assert!(next > day && next.add_days(-1) == day, "{day} {next}");
        weekday = (weekday + 1) % 7;
        assert_eq!(next.weekday(), Weekday::ALL[weekday], "{next}");
        day = next;
    }
    assert_eq!(day, date("2400-01-01"));
}

#[test]
fn a_calendar_moves_by_key_across_months() {
    let selected = Signal::new(Some(date("2026-01-31")));
    let calendar = Calendar::new(selected.clone(), date("2026-03-05"))
        .min(date("2026-01-10"))
        .max(date("2026-03-20"));
    let mut app = show(calendar);
    for _ in 0..3 {
        app.key(Code::Tab);
    }
    // The previous month cannot be picked, so its button is skipped.
    app.shift_tab();
    assert_eq!(app.focused(), Some("31 January 2026"));
    for (key, day) in [
        (Code::ArrowRight, "1 February 2026"),
        (Code::Home, "26 January 2026"),
        (Code::ArrowDown, "2 February 2026"),
        (Code::End, "8 February 2026"),
        (Code::PageDown, "8 March 2026"),
        (Code::ArrowLeft, "7 March 2026"),
        (Code::PageDown, "20 March 2026"),
        (Code::ArrowUp, "13 March 2026"),
    ] {
        app.key(key);
        assert_eq!(app.focused(), Some(day), "{key:?}");
    }
    app.key(Code::Enter);
    assert_eq!(selected.get(), Some(date("2026-03-13")));
    app.click(Role::Button, "21 March 2026");
    assert_eq!(selected.get(), Some(date("2026-03-13")), "too late");
}

#[test]
fn a_calendar_picks_a_range() {
    let range = Signal::new(None);
    let mut app = show(Calendar::range(range.clone(), date("2026-03-05")));
    app.click(Role::Button, "10 March 2026");
    app.click(Role::Button, "Next month");
    app.click(Role::Button, "2 April 2026");
    let (start, end) = (date("2026-03-10"), Some(date("2026-04-02")));
    assert_eq!(range.get(), Some(DateRange { start, end }));
    app.click(Role::Button, "1 April 2026");
    let start = date("2026-04-01");
    assert_eq!(range.get(), Some(DateRange { start, end: None }));
}

#[test]
fn a_date_picker_closes_with_the_date() {
    let due = Signal::new(None);
    let mut app = show(DatePicker::new("Due", due.clone(), date("2026-03-05")));
    app.click(Role::Button, "Due");
    app.click(Role::Button, "12 March 2026");
    assert_eq!(due.get(), Some(date("2026-03-12")));
    assert!(app.find(Role::Button, "12 March 2026").is_none());
    assert_eq!(
        app.node(Role::Button, "Due").value.as_deref(),
        Some("12 March 2026")
    );
    assert_eq!(app.focused(), Some("Due"));
}
