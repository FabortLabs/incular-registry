//! The tiles of Wigggle UI that can be pressed, and what they work out.

use crate::support::Harness;
use incular::prelude::*;
use incular_registry_components::ui::{
    date::Date,
    theme::Theme,
    wigggle::{
        albums::Albums,
        app_usage::AppUsage,
        box_score::BoxScore,
        control_wheel::{Control, ControlWheel},
        day_strip::DayStrip,
        deployment::{Deployment, Health},
        direction_pad::{DirectionPad, Way},
        email_offer::{EmailOffer, looks_like_an_address},
        event::Event,
        facts::Facts,
        habit::Habit,
        innings::{Batting, Innings},
        playlist::{Playlist, Song},
        quick_task::QuickTask,
        scratch_card::ScratchCard,
        timer::Timer,
        up_next::UpNext,
        visitors::Visitors,
    },
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

fn show(widget: impl Into<Widget>) -> Harness {
    Harness::new(Theme::light(), widget)
}

/// Collects what callbacks report.
fn log<T: 'static>() -> (Rc<RefCell<Vec<T>>>, impl Fn(T) + 'static) {
    let log = Rc::new(RefCell::new(Vec::new()));
    let sink = log.clone();
    (log, move |value| sink.borrow_mut().push(value))
}

const MINUTE: Duration = Duration::from_mins(1);

#[test]
fn a_timer_is_set_by_the_minute_and_runs_out() {
    let (left, running) = (Signal::new(MINUTE * 2), Signal::new(false));
    let ended = Rc::new(Cell::new(0));
    let end = ended.clone();
    let timer = Timer::new(left.clone(), running.clone(), MINUTE * 2)
        .on_end(move || end.set(end.get() + 1));
    let mut app = show(timer);
    app.click(SemanticRole::Button, "One minute more");
    assert_eq!(left.get(), MINUTE * 3);
    app.click(SemanticRole::Button, "One minute less");
    app.click(SemanticRole::Button, "One minute less");
    app.click(SemanticRole::Button, "One minute less");
    assert_eq!(left.get(), MINUTE, "less than a minute cannot be set");
    app.click(SemanticRole::Button, "Start");
    assert!(running.get());
    for _ in 0..70 {
        app.advance(Duration::from_secs(1));
        app.advance(Duration::from_millis(20));
    }
    assert_eq!((left.get(), running.get()), (Duration::ZERO, false));
    assert_eq!(ended.get(), 1);
    app.click(SemanticRole::Button, "Start over");
    assert_eq!(left.get(), MINUTE * 2);
}

#[test]
fn a_task_needs_words() {
    let (added, add) = log();
    let task = QuickTask::new("New task", ["To do", "Doing"], move |text, state| {
        add((text, state));
    });
    let mut app = show(task);
    app.click(SemanticRole::Button, "Add");
    assert!(added.borrow().is_empty());
    app.click(SemanticRole::TextArea, "Task");
    app.text("Buy rope");
    app.click(SemanticRole::Button, "Add");
    assert_eq!(*added.borrow(), [("Buy rope".to_owned(), 0)]);
}

#[test]
fn a_habit_counts_today() {
    let done = Signal::new(false);
    let mut app = show(Habit::new("Read", 0, done.clone(), |_, _| {
        SizedBox::shrink().into()
    }));
    assert!(app.dump().contains("0 days in a row"));
    app.click(SemanticRole::Button, "Mark as done");
    assert!(done.get() && app.dump().contains("1 day in a row"));
}

#[test]
fn a_playlist_goes_around() {
    let (chosen, playing) = (Signal::new(0), Signal::new(false));
    let song = |title: &str| Song::new(title, "Mara", SizedBox::shrink());
    let songs = [song("One"), song("Two"), song("Three")];
    let mut app = show(Playlist::new(songs, chosen.clone(), playing.clone()));
    app.click(SemanticRole::Button, "Previous");
    assert_eq!(chosen.get(), 2);
    app.click(SemanticRole::Button, "Next");
    assert_eq!((chosen.get(), playing.get()), (0, false));
    app.click(SemanticRole::Button, "Two by Mara");
    assert_eq!((chosen.get(), playing.get()), (1, true));
}

#[test]
fn an_empty_playlist_says_so() {
    let app = show(Playlist::new([], Signal::new(0), Signal::new(false)));
    assert!(app.dump().contains("Nothing chosen"));
}

#[test]
fn a_pad_and_a_wheel_report_what_was_pressed() {
    let (ways, way) = log();
    let mut app = show(DirectionPad::new("Camera", way));
    for name in ["Camera up", "Camera left", "Camera right", "Camera down"] {
        app.click(SemanticRole::Button, name);
    }
    assert_eq!(*ways.borrow(), [Way::Up, Way::Left, Way::Right, Way::Down]);

    let (controls, control) = log();
    let playing = Signal::new(false);
    let mut app = show(ControlWheel::new(playing.clone(), control));
    for name in ["Louder", "Quieter", "Previous", "Next", "Play"] {
        app.click(SemanticRole::Button, name);
    }
    let all = [
        Control::Louder,
        Control::Quieter,
        Control::Previous,
        Control::Next,
    ];
    assert_eq!(*controls.borrow(), all);
    assert!(playing.get());
}

#[test]
fn an_address_has_a_name_and_a_host() {
    for good in ["a@b.de", "ada.l@mail.example.com"] {
        assert!(looks_like_an_address(good), "{good}");
    }
    for bad in [
        "", "a", "a@b", "@b.de", "a@.de", "a@b.", "a b@c.de", "a@b@c.de",
    ] {
        assert!(!looks_like_an_address(bad), "{bad}");
    }
}

#[test]
fn an_offer_waits_for_an_address() {
    let (claimed, claim) = log();
    let mut app = show(EmailOffer::new("Wait", "15 % off", "Claim", claim));
    app.click(SemanticRole::Button, "Claim");
    assert!(claimed.borrow().is_empty());
    app.click(SemanticRole::TextField, "E-mail");
    app.text("ada@example.com");
    app.click(SemanticRole::Button, "Claim");
    assert_eq!(*claimed.borrow(), ["ada@example.com"]);
}

#[test]
fn the_side_that_chases_is_told_what_it_needs() {
    let state = |runs: u16, wickets: u8, balls: u16| {
        let first = Batting::new("Harbour", 200, 8, "50");
        let second = Batting::new("Mill", runs, wickets, "30");
        Innings::new("Game", first, second, balls).status()
    };
    assert_eq!(state(150, 4, 60), "Mill needs 51 from 60");
    assert_eq!(state(200, 4, 6), "Mill needs 1 from 6");
    assert_eq!(state(201, 4, 6), "Mill won");
    assert_eq!(state(150, 10, 60), "Harbour won");
    assert_eq!(state(199, 4, 0), "Harbour won");
    assert_eq!(state(200, 4, 0), "A tie");
}

#[test]
fn a_box_score_adds_up() {
    let app = show(BoxScore::new(("HAR", [27, 34, 33]), ("OLD", [31, 39])));
    let dump = app.dump();
    assert!(dump.contains("\"94\"") && dump.contains("\"70\""));
}

#[test]
fn a_day_shows_its_plans() {
    let today = Date::new(2026, 6, 12).expect("a day");
    let plans = |day: Date| match day.day() {
        12 => vec![("Swim".to_owned(), "7:00".to_owned())],
        13 => ["A", "B", "C", "D"]
            .map(|name| (name.to_owned(), String::new()))
            .into(),
        _ => Vec::new(),
    };
    let chosen = Signal::new(0);
    let mut app = show(DayStrip::new(today, chosen.clone(), plans));
    assert!(app.dump().contains("Swim"));
    app.key(Code::Tab);
    app.key(Code::ArrowRight);
    assert_eq!(chosen.get(), 1);
    assert!(app.dump().contains("and 2 more"));
    app.key(Code::ArrowRight);
    assert!(app.dump().contains("Nothing planned"));
}

#[test]
fn the_other_tiles_say_what_they_show() {
    let visitors = show(
        Visitors::new("Visitors")
            .kind("Phone", 1500)
            .kind("Other", 500),
    );
    assert!(visitors.dump().contains("2,000"));
    let facts = show(Facts::new("db", 0.64).fact("Tables", "42"));
    facts.node(SemanticRole::Image, "64 % full");

    let visited = Rc::new(Cell::new(false));
    let visit = visited.clone();
    let deployment = Deployment::new("site", Health::Failed, "A change", "main", move || {
        visit.set(true);
    });
    let mut app = show(deployment);
    app.node(SemanticRole::Image, "Failed");
    app.click(SemanticRole::Button, "Visit");
    assert!(visited.get());

    let joined = Rc::new(Cell::new(false));
    let join = joined.clone();
    let today = Date::new(2026, 6, 12).expect("a day");
    let next = UpNext::new(today, "Stand-up", "now").action("Join", move || join.set(true));
    let mut app = show(next);
    assert!(app.dump().contains("Friday"));
    app.click(SemanticRole::Button, "Join");
    assert!(joined.get());
}

#[test]
fn a_card_is_scratched_off() {
    let shown = Rc::new(Cell::new(0));
    let reveal = shown.clone();
    let card = ScratchCard::new("A code", "Scratch", "TIDE25", move || {
        reveal.set(reveal.get() + 1);
    });
    let mut app = show(card.clone());
    assert!(!app.dump().contains("TIDE25"), "it is told too early");
    let (left, top) = (320.0 - 160.0, 240.0 - 10.0);
    for line in [0.0, 22.0, 44.0, 66.0] {
        let from = Offset::new(left, top + line);
        app.drag(from, Offset::new(left + 320.0, top + line));
    }
    app.settle();
    assert!(app.dump().contains("TIDE25"));
    assert_eq!(shown.get(), 1);

    let mut app = show(card);
    app.click(SemanticRole::Button, "Show it");
    assert!(app.dump().contains("TIDE25"));
}

#[test]
fn albums_go_around() {
    let cover = |name: &'static str| (name, SizedBox::shrink());
    let covers = ["A", "B", "C", "D", "E"].map(cover);
    let mut app = show(Albums::new("Top", covers));
    app.click(SemanticRole::Button, "Previous");
    for name in ["E", "A", "B", "C"] {
        app.node(SemanticRole::Image, name);
    }
    assert!(app.find(SemanticRole::Image, "D").is_none());
    assert!(app.dump().contains("5 of 5"));
}

#[test]
fn an_event_keeps_new_notes() {
    let (saved, save) = log();
    let notes = Signal::new("Old".to_owned());
    let event = Event::new("12 June", "Dentist", "8:45", "Quay", notes.clone(), save);
    let mut app = show(event);
    app.click(SemanticRole::Button, "Edit");
    app.click(SemanticRole::TextArea, "Notes");
    app.select_all();
    app.text("New");
    app.click(SemanticRole::Button, "Save");
    assert_eq!(notes.get(), "New");
    assert_eq!(*saved.borrow(), ["New"]);
    app.node(SemanticRole::Button, "Edit");
}

#[test]
fn time_with_apps_is_added_up() {
    let app = show(
        AppUsage::new(["9", "10"])
            .app("Mail", [40, 25])
            .app("Maps", [3]),
    );
    assert!(app.dump().contains("1 h 5 min") && app.dump().contains("3 min"));
}
