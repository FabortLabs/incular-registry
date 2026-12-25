//! The behaviour of the `SmoothUI` components.

use crate::support::{Harness, center};
use incular::{prelude::*, semantics::Role};
use incular_registry_components::ui::{
    date::Date,
    slider::Scale,
    smoothui::{
        detent_dial::{DetentDial, Mode},
        duration_picker::DurationPicker,
        gantt_chart::{GanttChart, Task},
        number_field::NumberField,
        polar_chart::PolarChart,
        reactions::{Reaction, Reactions},
        rocker_switch::RockerSwitch,
        scrub_value::ScrubValue,
    },
    theme::Theme,
};
use std::time::Duration;

fn show(content: impl Into<Widget>) -> Harness {
    Harness::new(
        Theme::light(),
        SizedBox::new()
            .width(400.0)
            .child(Center::new(content).height_factor(1.0)),
    )
}

fn text(app: &Harness, role: Role, label: &str) -> String {
    app.node(role, label).value.clone().unwrap_or_default()
}

fn is(value: &Signal<f64>, expected: f64) {
    let value = value.get_untracked();
    assert!((value - expected).abs() < 1e-9, "{value} is not {expected}");
}

#[test]
fn a_number_field_takes_numbers_from_keys_buttons_and_text() {
    let value = Signal::new(1.0);
    let field = NumberField::new("Dose", value.clone()).scale(Scale::new(0.0, 2.0, 0.25));
    let mut app = show(field);
    assert_eq!(text(&app, Role::TextField, "Dose"), "1.00");
    app.click(Role::Button, "Increase Dose");
    is(&value, 1.25);
    app.click(Role::TextField, "Dose");
    app.key(Code::ArrowDown);
    app.key(Code::ArrowDown);
    is(&value, 0.75);
    assert_eq!(text(&app, Role::TextField, "Dose"), "0.75");
    app.select_all();
    app.text("1,5");
    is(&value, 1.5);
    app.select_all();
    app.text("9");
    is(&value, 1.5);
    assert!(app.node(Role::TextField, "Dose").state.invalid);
    app.key(Code::Enter);
    assert_eq!(text(&app, Role::TextField, "Dose"), "1.50");
    assert!(!app.node(Role::TextField, "Dose").state.invalid);
    // The app can change it too.
    value.set(2.0);
    app.settle();
    assert_eq!(text(&app, Role::TextField, "Dose"), "2.00");
    app.click(Role::Button, "Increase Dose");
    is(&value, 2.0);
}

#[test]
fn a_scrubbed_value_follows_the_pointer_and_the_keys() {
    let value = Signal::new(0.5);
    let scale = Scale::new(0.0, 1.0, 0.05);
    let mut app = show(ScrubValue::new("Opacity", value.clone(), scale).unit("of 1"));
    assert_eq!(text(&app, Role::Slider, "Opacity"), "0.50 of 1");
    let from = center(app.node(Role::Slider, "Opacity").bounds);
    app.drag(from, Offset::new(from.x + 20.0, from.y));
    is(&value, 0.75);
    app.key(Code::ArrowLeft);
    is(&value, 0.7);
    app.key(Code::End);
    is(&value, 1.0);
}

#[test]
fn a_length_of_time_is_typed_unit_by_unit() {
    let value = Signal::new(Duration::from_secs(59));
    let picker = DurationPicker::new("Timer", value.clone()).longest(Duration::from_hours(3));
    let mut app = show(picker);
    let seconds = |expected| assert_eq!(value.get_untracked().as_secs(), expected);
    app.click(Role::Slider, "Timer, seconds");
    app.key(Code::ArrowUp);
    seconds(60);
    app.key(Code::ArrowLeft);
    app.key(Code::Digit4);
    seconds(14 * 60);
    app.key(Code::Digit5);
    seconds(45 * 60);
    // 56 fits, 69 does not.
    app.key(Code::Digit6);
    seconds(56 * 60);
    app.key(Code::Digit9);
    seconds(9 * 60);
    app.key(Code::Backspace);
    seconds(0);
    app.key(Code::ArrowDown);
    seconds(0);
    app.key(Code::ArrowLeft);
    app.key(Code::Digit9);
    seconds(3 * 3600);
}

#[test]
fn a_dial_turns_by_key_name_and_drag() {
    let selected = Signal::new(0);
    let modes = ["Low", "Middle", "High"].map(|name| Mode::new(name, format!("{name}.")));
    let mut app = show(DetentDial::new("Power", selected.clone(), modes));
    app.click(Role::Button, "Middle");
    assert_eq!(selected.get_untracked(), 1);
    let middle = center(app.node(Role::Slider, "Power").bounds);
    app.drag(middle, Offset::new(middle.x + 30.0, middle.y - 5.0));
    assert_eq!(selected.get_untracked(), 2);
    assert_eq!(text(&app, Role::Slider, "Power"), "High");
    app.key(Code::ArrowRight);
    assert_eq!(selected.get_untracked(), 2);
    app.key(Code::Home);
    assert_eq!(selected.get_untracked(), 0);
}

#[test]
fn a_reaction_counts_the_users_own() {
    let reacted = Signal::new(false);
    let reaction = Reaction::new("+", "Thumbs up", 3, reacted.clone());
    let mut app = show(Reactions::new([reaction]));
    app.click(Role::Button, "Thumbs up, 3");
    assert!(reacted.get_untracked());
    app.click(Role::Button, "Thumbs up, 4");
    assert!(!reacted.get_untracked());
}

#[test]
fn a_rocker_switch_is_a_switch() {
    let on = Signal::new(false);
    let mut app = show(RockerSwitch::new("Pump", on.clone()));
    app.click(Role::Switch, "Pump");
    assert!(on.get_untracked());
    assert_eq!(app.node(Role::Switch, "Pump").state.toggled, Some(true));
}

#[test]
fn charts_say_what_they_show() {
    let day = |day| Date::new(2026, 2, day).expect("a date");
    let task = Task::new("Build", day(20), day(9)).done(0.5);
    let app = show(GanttChart::new("Plan", [task]).today(day(12)));
    let row = "Build: 9 February 2026 to 20 February 2026, 50% done";
    assert!(app.find(Role::ListItem, row).is_some(), "{}", app.dump());
    let app = show(PolarChart::new("Wind", [("North", 8.0), ("East", -2.0)]));
    assert_eq!(text(&app, Role::Image, "Wind"), "North 8; East -2");
    // Nothing to show is fine too.
    show(GanttChart::new("Plan", []));
    show(PolarChart::new("Wind", [("North", 0.0)]));
}

#[test]
fn days_between_dates_cross_months_and_leap_days() {
    let date = |year, month, day| Date::new(year, month, day).expect("a date");
    assert_eq!(date(2028, 2, 28).days_until(date(2028, 3, 1)), 2);
    assert_eq!(date(2026, 1, 1).days_until(date(2025, 12, 31)), -1);
}
