//! Dice UI's log, command stack, lists, time picker and small pieces.

use crate::support::Harness;
use incular::{prelude::*, semantics::Role};
use incular_registry_components::ui::{
    diceui::{
        circular_progress::CircularProgress,
        command_stack::{CommandPage, CommandStack},
        kbd_shortcut::caps,
        listbox::{Listbox, ListboxItem},
        swap::{Swap, SwapMotion},
        tail_view::{Level, LogLine, TailView},
        time_picker::{TimeOfDay, TimePicker},
    },
    icon::{Glyph, icon},
    theme::Theme,
};
use std::{cell::RefCell, collections::BTreeSet, rc::Rc};

fn top(child: impl Into<Widget>) -> Harness {
    let child = Align::new(Alignment::TOP_CENTER, child);
    Harness::new(Theme::light(), child)
}

#[test]
fn a_log_follows_its_end_until_you_look_back() {
    let line = |index: usize| LogLine::new("09:00", Level::Info, format!("line {index}"));
    let lines = Signal::new((0..100).map(line).collect::<Vec<_>>());
    let mut harness = top(TailView::new("Log", lines.clone()));
    harness.settle();
    let shows = |harness: &Harness, text: &str| harness.dump().contains(text);
    assert!(shows(&harness, "line 99"));
    lines.update(|lines| lines.push(line(100)));
    harness.settle();
    assert!(shows(&harness, "line 100"));

    let middle = Offset::new(400.0, 150.0);
    harness.wheel(middle, -400.0);
    harness.settle();
    assert!(shows(&harness, "Paused"));
    lines.update(|lines| lines.extend([line(101), line(102)]));
    harness.settle();
    assert!(!shows(&harness, "line 102"));
    harness.click(Role::Button, "2 new lines");
    harness.settle();
    assert!(shows(&harness, "line 102"));
    assert!(shows(&harness, "Following"));
}

#[test]
fn a_log_is_filtered_by_words_and_level() {
    let lines = Signal::new(vec![
        LogLine::new("09:00", Level::Info, "all well"),
        LogLine::new("09:01", Level::Error, "no answer"),
    ]);
    let mut harness = top(TailView::new("Log", lines));
    harness.click(Role::TextField, "Filter lines");
    harness.text("ERROR");
    harness.settle();
    let dump = harness.dump();
    assert!(dump.contains("no answer") && !dump.contains("all well"));
    assert!(dump.contains("1 of 2"));
    harness.text("x");
    harness.settle();
    assert!(harness.dump().contains("No lines match"));
}

#[test]
fn a_command_opens_a_page_and_backspace_goes_back() {
    let done = Rc::new(RefCell::new(Vec::new()));
    let log = |text: &'static str| {
        let done = done.clone();
        move || done.borrow_mut().push(text)
    };
    let opened = done.clone();
    let stack = CommandStack::new([
        CommandPage::new("Home", "Search")
            .open("Teams…", "Teams")
            .command("Quit", log("quit")),
        CommandPage::new("Teams", "Search teams").command("Design", log("design")),
    ])
    .on_page(move |_| opened.borrow_mut().push("opened"));
    let mut harness = top(stack);
    harness.click(Role::TextField, "Search");
    harness.key(Code::Enter);
    harness.settle();
    assert!(harness.find(Role::Button, "Back to Home").is_some());
    harness.click(Role::TextField, "Search teams");
    harness.key(Code::Enter);
    assert_eq!(*done.borrow(), ["opened", "design"]);
    harness.text("d");
    harness.key(Code::Backspace);
    assert!(harness.find(Role::Button, "Back to Home").is_some());
    harness.key(Code::Backspace);
    harness.settle();
    assert!(harness.find(Role::Button, "Back to Home").is_none());
    assert!(harness.find(Role::TextField, "Search").is_some());
}

#[test]
fn a_page_that_loads_says_so() {
    let harness = top(CommandStack::new([
        CommandPage::new("Home", "Search").loading(true)
    ]));
    assert!(harness.dump().contains("Loading…"));
    let nothing = top(CommandStack::new([]));
    assert!(nothing.find(Role::TextField, "Search").is_none());
}

fn listbox(build: impl Fn(Listbox) -> Listbox) -> (Harness, Signal<BTreeSet<usize>>) {
    let picked = Signal::new(BTreeSet::new());
    let items = ["A", "B", "C", "D", "E"];
    let items = items.map(|name| ListboxItem::new(name).enabled(name != "B"));
    let harness = top(build(Listbox::new("Letters", items, picked.clone())));
    (harness, picked)
}

#[test]
fn a_listbox_skips_what_is_disabled_and_picks_one() {
    let (mut harness, picked) = listbox(|list| list);
    harness.key(Code::Tab);
    assert_eq!(harness.focused(), Some("A"));
    harness.key(Code::Space);
    harness.key(Code::ArrowDown);
    assert_eq!(harness.focused(), Some("C"));
    harness.key(Code::Space);
    assert_eq!(picked.get_untracked(), BTreeSet::from([2]));
    harness.key(Code::Space);
    assert_eq!(picked.get_untracked(), BTreeSet::from([2]));
}

#[test]
fn a_grid_goes_up_and_down_its_columns_and_picks_several() {
    let (mut harness, picked) = listbox(|list| list.columns(2).several());
    harness.key(Code::Tab);
    harness.key(Code::Space);
    harness.key(Code::ArrowDown);
    assert_eq!(harness.focused(), Some("C"));
    harness.key(Code::ArrowRight);
    assert_eq!(harness.focused(), Some("D"));
    // What is above it is disabled.
    harness.key(Code::ArrowUp);
    assert_eq!(harness.focused(), Some("D"));
    harness.key(Code::Space);
    assert_eq!(picked.get_untracked(), BTreeSet::from([0, 3]));
    harness.key(Code::Space);
    assert_eq!(picked.get_untracked(), BTreeSet::from([0]));
}

#[test]
fn a_time_is_typed_part_by_part() {
    let time = Signal::new(None);
    let mut harness = top(TimePicker::new("Start", time.clone()));
    harness.key(Code::Tab);
    assert_eq!(harness.focused(), Some("Hour"));
    harness.character(Code::Digit1, "1");
    harness.character(Code::Digit4, "4");
    assert_eq!(harness.focused(), Some("Minute"));
    harness.character(Code::Digit7, "7");
    assert_eq!(time.get_untracked(), TimeOfDay::new(14, 7, 0));
    harness.key(Code::ArrowUp);
    assert_eq!(time.get_untracked(), TimeOfDay::new(14, 8, 0));
    harness.key(Code::Backspace);
    assert_eq!(time.get_untracked(), None);
}

#[test]
fn a_time_has_two_halves_and_steps() {
    let time = Signal::new(TimeOfDay::new(12, 20, 0));
    let picker = TimePicker::new("Start", time.clone())
        .twelve_hours()
        .minute_step(15);
    let mut harness = top(picker);
    let value = |harness: &Harness, name| harness.node(Role::Slider, name).value.clone();
    assert_eq!(value(&harness, "Hour").as_deref(), Some("12"));
    assert_eq!(value(&harness, "AM or PM").as_deref(), Some("PM"));
    harness.key(Code::Tab);
    harness.key(Code::ArrowRight);
    harness.key(Code::ArrowUp);
    assert_eq!(time.get_untracked(), TimeOfDay::new(12, 30, 0));
    harness.key(Code::ArrowRight);
    harness.character(Code::KeyA, "a");
    assert_eq!(time.get_untracked(), TimeOfDay::new(0, 30, 0));

    harness.click(Role::Button, "Pick a time");
    harness.settle();
    harness.click(Role::Radio, "03");
    assert_eq!(time.get_untracked(), TimeOfDay::new(3, 30, 0));
}

#[test]
fn there_is_no_such_time() {
    assert_eq!(TimeOfDay::new(24, 0, 0), None);
    let time = TimeOfDay::new(7, 5, 9).map(|time| time.to_string());
    assert_eq!(time.as_deref(), Some("07:05:09"));
}

#[test]
fn shortcuts_have_the_keys_of_the_computer() {
    assert_eq!(
        caps("mod+shift+z mod+y", false),
        [vec!["Ctrl", "Shift", "Z"], vec!["Ctrl", "Y"]]
    );
    assert_eq!(caps("mod+alt+up", true), [["⌘", "⌥", "↑"]]);
    assert!(caps(" ", true).is_empty());
}

#[test]
fn a_swap_is_pressed_to_change() {
    for motion in [
        SwapMotion::Fade,
        SwapMotion::Rotate,
        SwapMotion::Flip,
        SwapMotion::Scale,
    ] {
        let on = Signal::new(false);
        let picture = |glyph| move |color| icon(glyph, 20.0, color);
        let swap = Swap::new(
            "Sound",
            on.clone(),
            picture(Glyph::VolumeOff),
            picture(Glyph::Volume),
        );
        let mut harness = top(swap.motion(motion));
        harness.click(Role::Button, "Sound");
        assert!(on.get_untracked());
        harness.settle();
        harness.click(Role::Button, "Sound");
        assert!(!on.get_untracked());
    }
}

#[test]
fn a_ring_says_its_percentage_only_if_there_is_one() {
    let value = |share| {
        let harness = top(CircularProgress::new("Upload", share));
        harness.node(Role::ProgressBar, "Upload").value.clone()
    };
    assert_eq!(value(Some(0.456)).as_deref(), Some("46%"));
    assert_eq!(value(Some(7.0)).as_deref(), Some("100%"));
    assert_eq!(value(None), None);
    assert_eq!(value(Some(f32::NAN)), None);
}
