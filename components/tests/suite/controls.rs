//! The behaviour of the second part of the SmoothUI components.

use crate::support::{Harness, center};
use incular::{prelude::*, semantics::Role};
use incular_registry_components::ui::{
    smoothui::{
        caffeine_trace::{CaffeineTrace, Cup, left_at},
        count_badge::CountBadge,
        exposure_slider::ExposureSlider,
        filament_timer::FilamentTimer,
        helpful_pulse::{Answer, HelpfulPulse},
        latch_key::LatchKey,
        mixing_rail::MixingRail,
        paper_fan::PaperFan,
        relay_code::RelayCode,
        route_matrix::{RouteMatrix, Strategy},
    },
    theme::Theme,
};
use std::{cell::RefCell, rc::Rc};

fn show(content: impl Into<Widget>) -> Harness {
    Harness::sized(
        Theme::light(),
        [600, 500],
        Center::new(SizedBox::new().width(400.0).child(content)),
    )
}

#[test]
fn a_badge_says_how_many() {
    let count = Signal::new(3);
    let mut app = show(CountBadge::new(count.clone(), Text::new("Mail")));
    assert!(app.find(Role::Status, "3 notifications").is_some());
    count.set(1);
    app.settle();
    assert!(app.find(Role::Status, "1 notification").is_some());
    count.set(0);
    app.settle();
    assert!(app.find(Role::Status, "1 notification").is_none());
}

#[test]
fn a_timer_counts_while_it_runs() {
    let (seconds, running) = (Signal::new(59), Signal::new(true));
    let mut app = show(FilamentTimer::new(
        "Recording",
        seconds.clone(),
        running.clone(),
    ));
    app.settle();
    app.settle();
    let count = seconds.get();
    assert!((60..=61).contains(&count), "{count}");
    let node = app.node(Role::Status, "Recording");
    assert_eq!(node.value.as_deref(), Some("1:00"));
    running.set(false);
    app.settle();
    app.settle();
    app.settle();
    assert_eq!(seconds.get(), count, "it stands still");
}

#[test]
fn a_vote_is_explained_and_taken_back() {
    let answers = Rc::new(RefCell::new(Vec::new()));
    let own = answers.clone();
    let mut app = show(HelpfulPulse::new("Did it help?", move |answer| {
        own.borrow_mut().push(answer);
    }));
    app.click(Role::Button, "Not helpful");
    app.click(Role::Button, "Send the comment");
    app.click(Role::TextField, "Comment");
    app.text("Too short");
    app.click(Role::Button, "Send the comment");
    assert!(app.find(Role::Text, "Thanks for your feedback").is_some());
    app.click(Role::Button, "Undo");
    assert!(app.find(Role::Button, "Helpful").is_some());
    let text = "Too short".to_string();
    let expected = [
        Answer::Vote(false),
        Answer::Comment {
            helpful: false,
            text,
        },
        Answer::Undone,
    ];
    assert_eq!(*answers.borrow(), expected);
}

#[test]
fn a_key_and_a_fan_stay_as_they_are_put() {
    let (down, open) = (Signal::new(false), Signal::new(false));
    let mut app = show(LatchKey::new("Lights", down.clone(), |size, _| {
        SizedBox::new().width(size).height(size).into()
    }));
    app.click(Role::Button, "Lights");
    assert!(down.get());
    let mut app = show(PaperFan::new(
        "Photos",
        [Text::new("A"), Text::new("B")],
        open.clone(),
    ));
    app.click(Role::Button, "Photos");
    assert!(open.get());
}

#[test]
fn rails_and_strips_move_by_key_and_by_drag() {
    let close = |value: &Signal<f64>, to: f64| {
        let value = value.get();
        assert!((value - to).abs() < 0.01, "{value} and not {to}");
    };
    let level = Signal::new(50.0);
    let mut app = show(MixingRail::new("Voice", level.clone()));
    let middle = center(app.node(Role::Slider, "Voice").bounds);
    app.drag(middle, middle + Offset::new(400.0, 0.0));
    close(&level, 100.0);
    app.key(Code::ArrowLeft);
    close(&level, 99.0);
    let light = Signal::new(0.0);
    let mut app = show(ExposureSlider::new("Light", light.clone()));
    let middle = center(app.node(Role::Slider, "Light").bounds);
    app.drag(middle, middle + Offset::new(-52.0, 0.0));
    close(&light, 4.0);
    app.key(Code::ArrowRight);
    close(&light, 5.0);
    app.drag(middle, middle + Offset::new(-2_000.0, 0.0));
    close(&light, 50.0);
}

#[test]
fn a_new_code_is_asked_for() {
    let code = Signal::new("AB-1".to_string());
    let own = code.clone();
    let mut app = show(RelayCode::new(code, move || {
        own.set("CD-2".into());
    }));
    assert!(app.find(Role::Text, "Code AB-1").is_some());
    app.click(Role::Button, "New code");
    assert!(app.find(Role::Text, "Code CD-2").is_some());
    app.click(Role::Button, "Copy code");
    assert!(
        app.find(Role::Button, "Copied").is_none(),
        "without a clipboard"
    );
}

#[test]
fn a_strategy_changes_the_shares() {
    let strategy = |name: &str, shares: [u8; 2]| Strategy {
        name: name.into(),
        cost: format!("{name} cost"),
        shares: shares.to_vec(),
    };
    let strategies = [strategy("Cheap", [90, 10]), strategy("Best", [0, 100])];
    let chosen = Signal::new(0);
    let matrix = RouteMatrix::new("Which", ["Small", "Large"], strategies, chosen.clone());
    let mut app = show(matrix);
    assert!(app.find(Role::Text, "90 %").is_some());
    app.click(Role::Radio, "Best");
    assert_eq!(chosen.get(), 1);
    assert!(app.find(Role::Text, "100 %").is_some());
    assert!(app.find(Role::Text, "Best cost").is_some());
}

#[test]
fn cups_wear_off_and_move() {
    let cup = [Cup::new("Tea", 100.0, 8.0)];
    assert!(left_at(&cup, 7.9).abs() < 0.01, "before it there is none");
    let half = left_at(&cup, 13.0);
    assert!((half - 50.0).abs() < 0.5, "{half}");
    let cups = Signal::new(cup.to_vec());
    let hour = || cups.get().first().map(|cup| cup.hour);
    let mut app = show(CaffeineTrace::new(cups.clone()));
    let place = center(app.node(Role::Slider, "Tea").bounds);
    app.drag(place, place + Offset::new(92.0, 0.0));
    assert_eq!(hour(), Some(14.0));
    app.key(Code::ArrowLeft);
    assert_eq!(hour(), Some(13.75));
    let value = app.node(Role::Slider, "Tea").value.clone();
    assert_eq!(value.as_deref(), Some("13:45"));
}
