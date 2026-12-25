//! The behaviour of the Wigggle UI and Cult UI components.

use crate::support::{Harness, center};
use incular::{
    prelude::*,
    semantics::{Role, SemanticNode},
};
use incular_registry_components::ui::{
    cult::{
        choice_poll::ChoicePoll,
        dynamic_island::{DynamicIsland, IslandSize},
        family_button::FamilyButton,
        loading_carousel::{LoadingCarousel, Tip},
        neumorph_button::NeumorphButton,
        popover_form::PopoverForm,
        shift_card::ShiftCard,
        texture_button::TextureButton,
        vote_tally::{Suggestion, VoteTally},
    },
    date::Date,
    elapsed::elapsed,
    theme::Theme,
    wigggle::{
        alarms::Alarms,
        clock::Clock,
        digital_clock::DigitalClock,
        month::Month,
        now_playing::{NowPlaying, Skip},
        ring::Ring,
        sky::Sky,
        time::Time,
        todo::Todo,
        weather::Weather,
    },
};
use std::{cell::RefCell, rc::Rc, time::Duration};

fn show(content: impl Into<Widget>) -> Harness {
    Harness::new(
        Theme::light(),
        SizedBox::new()
            .width(400.0)
            .child(Center::new(content).height_factor(1.0)),
    )
}

/// Collects what callbacks report.
fn log<T: 'static>() -> (Rc<RefCell<Vec<T>>>, impl Fn(T) + Clone + 'static) {
    let log = Rc::new(RefCell::new(Vec::new()));
    let sink = log.clone();
    (log, move |value| sink.borrow_mut().push(value))
}

fn value(app: &Harness, role: Role, label: &str) -> String {
    app.node(role, label).value.clone().unwrap_or_default()
}

fn block() -> Widget {
    SizedBox::new().height(80.0).into()
}

fn size(node: &SemanticNode) -> [f32; 2] {
    [node.bounds.size.width, node.bounds.size.height]
}

#[test]
fn a_time_has_two_spellings_and_three_hands() {
    assert_eq!(Time::new(24, 0, 0), None);
    assert_eq!(Time::new(0, 60, 0), None);
    let spell =
        |hour, minute| Time::new(hour, minute, 0).map(|time| (time.hours_24(), time.hours_12()));
    let expected = |long: &str, short: &str, half| Some((long.into(), (short.into(), half)));
    assert_eq!(spell(0, 5), expected("00:05", "12:05", "AM"));
    assert_eq!(spell(12, 0), expected("12:00", "12:00", "PM"));
    assert_eq!(spell(23, 59), expected("23:59", "11:59", "PM"));
    assert_eq!(Time::from_seconds(-60), Time::from_seconds(86_340));
    let hands = Time::from_seconds(15 * 3600 + 30 * 60).hands();
    assert!((hands[0] - 3.5 / 12.0).abs() < 1e-6 && (hands[1] - 0.5).abs() < 1e-6);
}

#[test]
fn a_length_of_time_gains_hours_when_it_needs_them() {
    let spell = |seconds| elapsed(Duration::from_secs(seconds));
    assert_eq!(
        [spell(7), spell(75), spell(3600), spell(36_061)],
        ["0:07", "1:15", "1:00:00", "10:01:01"]
    );
}

#[test]
fn tiles_say_what_they_show() {
    let time = Time::from_seconds(17 * 3600 + 300);
    let app = show(Clock::new("London", time));
    assert_eq!(value(&app, Role::Image, "London"), "17:05");
    let app = show(DigitalClock::new("London", time).half_days());
    assert_eq!(value(&app, Role::Image, "London"), "5:05 PM");
    let app = show(Ring::new("Budget", 1.7, "€0", "left"));
    let node = app.node(Role::Meter, "Budget");
    assert_eq!(
        node.state.numeric_value,
        Some(1.0),
        "a full ring stays full"
    );
    let app = show(Weather::new("Oslo", Sky::Snow, "−3°").details([("Wind", "9 km/h")]));
    assert_eq!(
        value(&app, Role::Image, "Weather in Oslo"),
        "−3°, Snow, Wind 9 km/h"
    );
}

#[test]
fn a_month_counts_only_its_own_days() {
    let today = Date::new(2026, 2, 3).expect("a date");
    let app = show(Month::new(today));
    assert!(value(&app, Role::Image, "February 2026").contains('3'));
    let app = show(Month::new(today).counts([1; 40]));
    assert_eq!(value(&app, Role::Image, "February 2026"), "28 in total");
}

#[test]
fn alarms_and_tasks_are_switched_in_place() {
    let (alarm, task) = (Signal::new(false), Signal::new(false));
    let mut app = show(Alarms::new(
        "Alarms",
        [(Time::from_seconds(7 * 3600), alarm.clone())],
    ));
    app.click(Role::Switch, "07:00");
    assert!(alarm.get_untracked());
    let mut app = show(Todo::new("Today", [("Buy bread", task.clone())]));
    app.click(Role::Checkbox, "Buy bread");
    assert!(task.get_untracked());
    app.key(Code::Space);
    assert!(!task.get_untracked());
}

#[test]
fn a_player_pauses_and_skips() {
    let playing = Signal::new(true);
    let (skipped, skip) = log();
    let player = NowPlaying::new("Song", "Band", block(), playing.clone(), skip)
        .time(Duration::from_secs(30), Duration::from_mins(2));
    let mut app = show(player);
    assert_eq!(value(&app, Role::ProgressBar, "0:30 of 2:00"), "25%");
    app.click(Role::Button, "Pause");
    assert!(!playing.get_untracked());
    app.click(Role::Button, "Next");
    app.click(Role::Button, "Previous");
    assert_eq!(*skipped.borrow(), [Skip::Next, Skip::Previous]);
    app.click(Role::Button, "Play");
    assert!(playing.get_untracked());
}

#[test]
fn a_poll_counts_one_vote() {
    let vote = Signal::new(None);
    let (voted, on_vote) = log();
    let poll = ChoicePoll::new("Where?", vote.clone(), [("Lake", 2), ("Sea", 1)]);
    let mut app = show(poll.on_vote(on_vote));
    app.click(Role::Button, "Sea");
    assert_eq!(vote.get_untracked(), Some(1));
    assert_eq!(*voted.borrow(), [1]);
    assert!(app.find(Role::ListItem, "Lake: 50%").is_some());
    assert!(app.find(Role::ListItem, "Sea: 50%, your vote").is_some());
    assert!(app.find(Role::Button, "Lake").is_none());
}

#[test]
fn a_poll_without_votes_has_no_shares() {
    // The answer is gone, but the poll still draws.
    let app = show(ChoicePoll::new(
        "Where?",
        Signal::new(Some(7)),
        [("Lake", 0)],
    ));
    assert!(app.find(Role::ListItem, "Lake: 0%").is_some());
}

#[test]
fn a_vote_is_taken_back_with_a_second_press() {
    let voted = Signal::new(false);
    let suggestion = Suggestion::new("Dark mode", "At night", 0, voted.clone());
    let mut app = show(VoteTally::new("Next", [suggestion]));
    app.click(Role::Button, "Vote for Dark mode, 0 votes");
    assert!(voted.get_untracked());
    let node = app.node(Role::Button, "Vote for Dark mode, 1 vote");
    assert_eq!(node.state.toggled, Some(true));
    app.click(Role::Button, "Vote for Dark mode, 1 vote");
    assert!(!voted.get_untracked());
}

#[test]
fn an_island_grows_around_new_content() {
    let ringing = Signal::new(false);
    let signal = ringing.clone();
    let mut app = show(Builder::new(move |_| {
        if signal.get() {
            DynamicIsland::new("Call", IslandSize::Long, Text::new("Ada")).into()
        } else {
            DynamicIsland::new("Timer", IslandSize::Compact, Text::new("4:59")).into()
        }
    }));
    assert_eq!(size(app.node(Role::Status, "Timer")), [150.0, 40.0]);
    ringing.set(true);
    app.settle();
    assert_eq!(size(app.node(Role::Status, "Call")), [370.0, 84.0]);
}

#[test]
fn a_family_button_unfolds_and_escape_folds_it() {
    let mut app = show(FamilyButton::new("Notes", || Text::new("Buy milk").into()));
    assert!(!app.dump().contains("Buy milk"));
    app.click(Role::Button, "Notes");
    assert!(app.dump().contains("Buy milk"));
    assert_eq!(app.focused(), Some("Notes"));
    app.key(Code::Escape);
    assert!(!app.dump().contains("Buy milk"));
}

#[test]
fn a_popover_form_sends_text_once_and_says_thanks() {
    let (sent, send) = log();
    let mut app = show(PopoverForm::new("Feedback", send));
    app.click(Role::Button, "Feedback");
    app.click(Role::Button, "Send");
    assert!(sent.borrow().is_empty(), "there is nothing to send");
    app.click(Role::TextArea, "Feedback");
    app.text(" Nice ");
    app.click(Role::Button, "Send");
    assert_eq!(*sent.borrow(), ["Nice"]);
    assert!(app.dump().contains("Thank you!"));
    app.click(Role::Button, "Close");
    assert!(!app.dump().contains("Thank you!"));
}

#[test]
fn cards_and_shaded_buttons_can_be_pressed() {
    let (pressed, press) = log();
    let on_press = move |name: &'static str| {
        let press = press.clone();
        move || press(name)
    };
    let mut app = show(
        Column::new([
            Widget::from(TextureButton::new("Texture").on_press(on_press("texture"))),
            NeumorphButton::new("Neumorph")
                .on_press(on_press("neumorph"))
                .into(),
            ShiftCard::new("Card", "Details", block(), on_press("card")).into(),
        ])
        .main_axis_size(MainAxisSize::Min),
    );
    for name in ["Texture", "Neumorph", "Card"] {
        app.click(Role::Button, name);
    }
    assert_eq!(*pressed.borrow(), ["texture", "neumorph", "card"]);
    let mut app = show(TextureButton::new("Off").enabled(false).on_press(|| {
        unreachable!("it is disabled");
    }));
    app.click(Role::Button, "Off");
}

#[test]
fn a_loading_carousel_says_all_its_tips() {
    let tips = [Tip::new("One.", block()), Tip::new("Two.", block())];
    let mut app = show(LoadingCarousel::new(tips).each(Duration::from_millis(400)));
    let spoken = |app: &Harness| {
        app.nodes()
            .any(|node| node.label.as_deref() == Some("One. Two."))
    };
    assert!(spoken(&app));
    let position = center(Rect::from_origin_size(
        Offset::ZERO,
        Size::new(640.0, 480.0),
    ));
    app.move_to(position);
    app.advance(Duration::from_secs(1));
    assert!(spoken(&app));
}
