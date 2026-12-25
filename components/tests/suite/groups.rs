//! The behaviour of the components ported from other libraries.

use crate::support::{Harness, center};
use incular::{
    prelude::*,
    semantics::{Role, SemanticNode},
};
use incular_registry_components::ui::{
    diceui::gauge::Gauge,
    eightbit::{
        difficulty_select::DifficultySelect,
        hud_bar::{HudBar, HudKind},
    },
    elevenlabs::voice_button::{VoiceButton, VoiceState},
    evilcharts::{
        bar_chart::BarChart,
        chart::{Scale, Series, number},
    },
    figures::grouped,
    kibo::{
        banner::Banner,
        choicebox::{Card, Choicebox},
        comparison::Comparison,
        credit_card::{CreditCard, Details},
        pill::Pill,
        snippet::Snippet,
    },
    magicui::{
        marquee::Marquee, number_ticker::NumberTicker, orbiting_circles::OrbitingCircles,
        shimmer_button::ShimmerButton, typing_animation::TypingAnimation, word_rotate::WordRotate,
    },
    motion::step,
    neobrutalism::checkbox::Checkbox,
    pressable::Pressable,
    theme::Theme,
};
use std::{fs, path::Path, time::Duration};

fn show(content: impl Into<Widget>) -> Harness {
    Harness::new(Theme::light(), content)
}

fn labels(app: &Harness) -> Vec<&str> {
    app.nodes()
        .filter_map(|node| node.label.as_deref())
        .collect()
}

fn block(label: &str) -> Widget {
    Pressable::new(label, |_, _| {
        SizedBox::new().width(100.0).height(40.0).into()
    })
    .into()
}

#[test]
fn every_ported_file_carries_its_licence() {
    let ui = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ui");
    let files = |directory: &Path| -> Vec<_> {
        fs::read_dir(directory)
            .expect("a directory")
            .map(|entry| entry.expect("an entry").path())
            .collect()
    };
    let groups = files(&ui).into_iter().filter(|path| path.is_dir());
    // The icons have their own licence, which `add` writes at the top.
    let groups = groups.filter(|path| !path.ends_with("icons"));
    for file in groups.flat_map(|group| files(&group)) {
        if file.ends_with("mod.rs") {
            continue;
        }
        let source = fs::read_to_string(&file).expect("readable source");
        for part in [
            "// Adapted from ",
            "// Copyright (c) ",
            "// Permission is hereby granted, free of charge",
            "// THE SOFTWARE IS PROVIDED \"AS IS\"",
        ] {
            assert!(source.contains(part), "{file:?} lacks {part:?}");
        }
    }
}

#[test]
fn a_marquee_moves_and_waits_for_the_pointer() {
    let period = Duration::from_secs(10);
    // Bounds are cut off at the edge of the band, so follow the far side.
    let place = |app: &Harness| {
        let bounds = app.node(Role::Button, "Two").bounds;
        bounds.origin.x + bounds.size.width
    };
    let mut app = show(
        Marquee::new([block("One"), block("Two"), block("Three")])
            .period(period)
            .repeat(4)
            .pause_on_hover(true),
    );
    let start = place(&app);
    app.advance(Duration::from_secs(1));
    let moved = start - place(&app);
    // A tenth of three blocks and their gaps.
    assert!((moved - 34.8).abs() < 0.5, "moved {moved}");
    let copies = labels(&app).iter().filter(|label| **label == "Two").count();
    assert_eq!(copies, 1, "the copies are hidden from screen readers");

    app.move_to(Offset::new(320.0, 240.0));
    let held = place(&app);
    app.advance(Duration::from_secs(1));
    assert!((place(&app) - held).abs() < 0.01, "it moved while hovered");
    app.move_to(Offset::new(320.0, 10.0));
    app.advance(Duration::from_secs(1));
    assert!(place(&app) < held - 30.0, "it went on");
}

#[test]
fn orbiting_children_stay_on_their_circle() {
    let mut app = show(
        OrbitingCircles::new([block("Moon")])
            .radius(100.0)
            .child_size(20.0)
            .period(Duration::from_secs(8)),
    );
    let place = |app: &Harness| center(app.node(Role::Button, "Moon").bounds);
    let before = place(&app);
    app.advance(Duration::from_secs(2));
    let after = place(&app);
    for point in [before, after] {
        let distance = (point.x - 320.0).hypot(point.y - 240.0);
        assert!((distance - 100.0).abs() < 0.5, "{distance} from the centre");
    }
    let turned = (after.x - before.x).hypot(after.y - before.y);
    assert!((turned - 141.4).abs() < 1.0, "a quarter turn, not {turned}");
}

#[test]
fn only_the_final_text_of_an_animation_is_read() {
    let app = show(Column::new([
        Widget::from(NumberTicker::new(1234.5).decimals(1).prefix("$")),
        TypingAnimation::new(["Design", "Ship"]).into(),
        WordRotate::new(["Fast", "Native"]).into(),
    ]));
    assert_eq!(labels(&app), ["$1,234.5", "Design, Ship", "Fast, Native"]);
}

#[test]
fn numbers_are_grouped_in_threes() {
    let cases = [
        (0.0, 0, "0"),
        (999.0, 0, "999"),
        (1000.0, 0, "1,000"),
        (1_234_567.891, 2, "1,234,567.89"),
        (-1234.0, 0, "-1,234"),
        (-0.4, 0, "0"),
        (f64::NAN, 0, "NaN"),
    ];
    for (value, decimals, expected) in cases {
        assert_eq!(grouped(value, decimals), expected);
    }
}

#[test]
fn text_is_typed_then_deleted() {
    let typing = TypingAnimation::new(["añb", "x"])
        .per_character(Duration::from_millis(100))
        .pause(Duration::from_millis(1000));
    let at = |millis| typing.at(Duration::from_millis(millis));
    assert_eq!(at(0), "");
    assert_eq!(at(100), "a");
    assert_eq!(at(250), "añ");
    assert_eq!(at(300), "añb");
    assert_eq!(at(1200), "añb");
    assert_eq!(at(1340), "añ", "deleting is twice as fast");
    assert_eq!(at(1449), "");
    assert_eq!(at(1550), "x");
    assert_eq!(at(60_000), "", "after the last text");
}

#[test]
fn a_phase_is_split_into_steps() {
    assert_eq!(step(0.0, 4), (0, 0.0));
    assert_eq!(step(0.375, 4), (1, 0.5));
    assert_eq!(step(1.0, 4), (3, 1.0));
    assert_eq!(step(0.5, 0), (0, 0.0));
}

#[test]
fn decorated_buttons_are_still_buttons() {
    let presses = Signal::new(0);
    let count = presses.clone();
    let mut app = show(ShimmerButton::new("Start").on_press(move || {
        count.set(count.get_untracked() + 1);
    }));
    app.click(Role::Button, "Start");
    app.key(Code::Enter);
    assert!(app.activate(Role::Button, "Start"));
    assert_eq!(presses.get_untracked(), 3);
}

#[test]
fn a_banner_closes_and_acts() {
    let (visible, acted) = (Signal::new(true), Signal::new(false));
    let act = acted.clone();
    let mut app = show(
        Banner::new(visible.clone(), "News").action("More", move || {
            act.set(true);
        }),
    );
    app.click(Role::Button, "More");
    assert!(acted.get_untracked());
    app.click(Role::Button, "Close");
    assert!(!visible.get_untracked());
    assert!(app.find(Role::Button, "More").is_none());
}

#[test]
fn a_choicebox_follows_the_arrow_keys() {
    let plan = Signal::new(Some(1));
    let mut app = show(Choicebox::new(
        "Plan",
        plan.clone(),
        [
            Card::new(1, "Solo", "Alone"),
            Card::new(2, "Team", "Together").enabled(false),
            Card::new(3, "Company", "Everyone"),
        ],
    ));
    app.key(Code::Tab);
    assert_eq!(app.focused(), Some("Solo, Alone"));
    app.key(Code::ArrowDown);
    assert_eq!(plan.get_untracked(), Some(3), "it skips the disabled card");
    app.click(Role::Radio, "Solo, Alone");
    assert_eq!(plan.get_untracked(), Some(1));
}

#[test]
fn a_comparison_is_dragged_and_stepped() {
    let position = Signal::new(0.5);
    let picture = |color| Container::new().color(color);
    let comparison = Comparison::new(
        "Before and after",
        position.clone(),
        picture(Color::BLACK),
        picture(Color::WHITE),
    );
    let mut app = show(SizedBox::new().width(200.0).height(100.0).child(comparison));
    // The box spans 220 to 420.
    app.drag(Offset::new(320.0, 240.0), Offset::new(270.0, 240.0));
    assert!((position.get_untracked() - 0.25).abs() < 0.01);
    app.drag(Offset::new(270.0, 240.0), Offset::new(10.0, 240.0));
    assert!(
        position.get_untracked().abs() < 0.001,
        "it stops at the edge"
    );
    app.key(Code::ArrowRight);
    assert!((position.get_untracked() - 0.05).abs() < 0.001);
    app.key(Code::End);
    let value = |node: &SemanticNode| node.value.clone();
    assert_eq!(
        value(app.node(Role::Slider, "Before and after")).as_deref(),
        Some("100%")
    );
}

#[test]
fn a_credit_card_shows_its_code_only_on_the_back() {
    let mut app = show(CreditCard::new(Details {
        issuer: "Bank".into(),
        number: "4242".into(),
        holder: "Ada".into(),
        expiry: "12/30".into(),
        code: "987".into(),
    }));
    let front = "Bank card 4242, Ada, expires 12/30";
    assert!(!app.dump().contains("987"));
    app.click(Role::Button, front);
    assert!(
        app.find(Role::Button, "Bank card, back, security code 987")
            .is_some()
    );
    app.key(Code::Space);
    assert!(app.find(Role::Button, front).is_some());
}

#[test]
fn a_snippet_copies_the_tab_on_show() {
    let copied = Signal::new(String::new());
    let clipboard = copied.clone();
    let mut app = show(Snippet::new(
        Signal::new(0),
        [("Cargo", "cargo add x"), ("Git", "git clone x")],
        move |text| {
            clipboard.set(text.to_owned());
            true
        },
    ));
    app.click(Role::Tab, "Git");
    app.click(Role::Button, "Copy");
    assert_eq!(copied.get_untracked(), "git clone x");
    assert!(app.find(Role::Button, "Copied").is_some());
    app.move_to(Offset::new(5.0, 5.0));
    assert!(app.find(Role::Button, "Copy").is_some());
}

#[test]
fn a_pill_is_removed_by_name() {
    let removed = Signal::new(false);
    let remove = removed.clone();
    let mut app = show(Pill::new("rust").on_remove(move || {
        remove.set(true);
    }));
    app.click(Role::Button, "Remove rust");
    assert!(removed.get_untracked());
}

#[test]
fn a_brutal_checkbox_toggles() {
    let checked = Signal::new(false);
    let mut app = show(Checkbox::new("Agree", checked.clone()));
    app.click(Role::Checkbox, "Agree");
    assert!(checked.get_untracked());
    app.key(Code::Space);
    assert!(!checked.get_untracked());
}

#[test]
fn a_game_menu_wraps_with_the_arrow_keys() {
    let level = Signal::new('a');
    let options = [('a', "Easy"), ('b', "Hard")];
    let mut app = show(DifficultySelect::new("LEVEL", level.clone(), options));
    app.key(Code::Tab);
    app.key(Code::ArrowDown);
    assert_eq!(level.get_untracked(), 'b');
    app.key(Code::ArrowDown);
    assert_eq!(level.get_untracked(), 'a');
}

#[test]
fn figures_are_reported_within_their_range() {
    let app = show(Column::new([
        Widget::from(HudBar::new(HudKind::Health, 250.0, 100.0)),
        HudBar::new(HudKind::Mana, f32::NAN, 0.0).into(),
        Gauge::new("Speed", -20.0, 0.0, 140.0).into(),
    ]));
    let value = |role, label| app.node(role, label).value.clone();
    assert_eq!(
        value(Role::ProgressBar, "Health").as_deref(),
        Some("100 of 100")
    );
    assert_eq!(value(Role::ProgressBar, "Mana").as_deref(), Some("0 of 1"));
    assert_eq!(value(Role::Meter, "Speed").as_deref(), Some("0"));
}

#[test]
fn a_voice_button_waits_while_processing() {
    for (state, name, expected) in [
        (VoiceState::Idle, "Talk", true),
        (VoiceState::Recording, "Talk, recording", true),
        (VoiceState::Processing, "Talk, processing", false),
    ] {
        let pressed = Signal::new(false);
        let press = pressed.clone();
        let mut app = show(VoiceButton::new("Talk", state).on_press(move || {
            press.set(true);
        }));
        app.click(Role::Button, name);
        assert_eq!(pressed.get_untracked(), expected, "{state:?}");
    }
}

#[test]
fn a_chart_can_be_read() {
    let app = show(BarChart::new(
        "Sales",
        ["Jan", "Feb"],
        [
            Series::new("Books", [12.0, 1500.0]),
            Series::new("Games", [8.5]),
        ],
    ));
    assert_eq!(
        app.node(Role::Image, "Sales").value.as_deref(),
        Some("Jan: Books 12, Games 8.5; Feb: Books 1,500, Games 0")
    );
}

#[test]
fn scales_are_round_and_hold_zero() {
    let ticks =
        |values: &[f32]| -> Vec<f32> { Scale::around(values.iter().copied()).ticks().collect() };
    assert_eq!(ticks(&[305.0, 80.0]), [0.0, 100.0, 200.0, 300.0, 400.0]);
    assert_eq!(ticks(&[-5.0, 12.0]), [-5.0, 0.0, 5.0, 10.0, 15.0]);
    assert_eq!(ticks(&[]), [0.0, 0.25, 0.5, 0.75, 1.0]);
    assert_eq!(ticks(&[f32::NAN, 4.0]), [0.0, 1.0, 2.0, 3.0, 4.0]);
}

#[test]
fn chart_numbers_are_short() {
    let cases = [
        (0.0, "0"),
        (-0.001, "0"),
        (0.25, "0.25"),
        (1500.0, "1,500"),
        (-1234.5, "-1,234.5"),
        (12_500.0, "12.5K"),
        (3_000_000.0, "3M"),
        (2.5e9, "2.5B"),
    ];
    for (value, expected) in cases {
        assert_eq!(number(value), expected);
    }
}
