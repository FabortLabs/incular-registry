//! The behaviour of the Astryx and ReUI components.

use crate::support::Harness;
use incular::{prelude::*, semantics::Role};
use incular_registry_components::ui::{
    astryx::{
        log_stream::{LogEntry, LogLevel, LogStream},
        metadata_list::MetadataList,
        time_input::{TimeInput, parse_time},
        transfer_list::TransferList,
    },
    date::Date,
    reui::{
        cascader::{Cascader, Node},
        event_calendar::{Event, EventCalendar},
        filters::{Comparison, Filter, FilterField, Filters},
    },
    theme::Theme,
    wigggle::time::Time,
};
use std::{cell::RefCell, rc::Rc};

fn show(width: f32, content: impl Into<Widget>) -> Harness {
    let content = SizedBox::new().width(width).child(content);
    Harness::sized(Theme::light(), [900, 800], Center::new(content))
}

fn time(hour: u8, minute: u8) -> Option<Time> {
    Time::new(hour, minute, 0)
}

fn day(day: u8) -> Date {
    Date::new(2026, 6, day).expect("a day in June")
}

#[test]
fn a_time_is_read_the_ways_people_write_it() {
    for (text, expected) in [
        ("9", time(9, 0)),
        ("930", time(9, 30)),
        ("0930", time(9, 30)),
        (" 9:30 PM ", time(21, 30)),
        ("9:30 p.m.", time(21, 30)),
        ("12am", time(0, 0)),
        ("12pm", time(12, 0)),
        ("23:59", time(23, 59)),
        ("", None),
        ("24:00", None),
        ("9:60", None),
        ("13pm", None),
        ("0am", None),
        ("+9:30", None),
        ("9:30:00", None),
        ("noon", None),
        ("é30", None),
    ] {
        assert_eq!(parse_time(text), expected, "{text:?}");
    }
}

#[test]
fn a_time_field_writes_the_time_when_it_is_left() {
    let value = Signal::new(None);
    let field = TimeInput::new("Start", value.clone()).twelve_hours();
    let end = TimeInput::new("End", Signal::new(None));
    let fields = Column::new([field, end]).main_axis_size(MainAxisSize::Min);
    let mut app = show(200.0, fields);
    app.key(Code::Tab);
    app.text("1430");
    assert_eq!(value.get_untracked(), time(14, 30));
    app.key(Code::Tab);
    let text = |app: &Harness| app.node(Role::TextField, "Start").value.clone();
    assert_eq!(text(&app).as_deref(), Some("2:30 PM"));
    value.set(time(8, 5));
    app.settle();
    assert_eq!(text(&app).as_deref(), Some("8:05 AM"));
}

#[test]
fn a_time_field_steps_and_keeps_to_its_limits() {
    let value = Signal::new(time(9, 20));
    let (Some(first), Some(last)) = (time(9, 0), time(10, 0)) else {
        panic!("these are times");
    };
    let field = TimeInput::new("Start", value.clone()).between(first, last);
    let mut app = show(200.0, field);
    app.key(Code::Tab);
    app.key(Code::ArrowUp);
    assert_eq!(value.get_untracked(), time(9, 30));
    app.hold(Code::ArrowUp, 5);
    assert_eq!(value.get_untracked(), time(10, 0));
    app.hold(Code::ArrowDown, 9);
    assert_eq!(value.get_untracked(), time(9, 0));
    app.select_all();
    app.text("11:00");
    assert_eq!(value.get_untracked(), time(9, 0), "this is too late");
    assert!(app.node(Role::TextField, "Start").state.invalid);
}

#[test]
fn a_long_list_of_facts_folds() {
    let facts = MetadataList::new("Order")
        .text("Status", "Shipped")
        .text("Weight", "1 kg")
        .limit(1);
    let mut app = show(300.0, facts);
    assert!(app.dump().contains("Shipped"));
    assert!(!app.dump().contains("1 kg"));
    app.click(Role::Button, "Show more");
    assert!(app.dump().contains("1 kg"));
    app.click(Role::Button, "Show less");
    assert!(!app.dump().contains("1 kg"));
}

fn entry(number: usize) -> LogEntry {
    LogEntry::new("12:00", LogLevel::Info, format!("Line {number}."))
}

#[test]
fn a_log_stays_at_its_end_until_the_reader_leaves_it() {
    let entries = Signal::new((0..40).map(entry).collect::<Vec<_>>());
    let mut app = show(400.0, LogStream::new("Log", entries.clone()));
    let shows = |app: &Harness, line: &str| app.find(Role::Text, line).is_some();
    assert!(shows(&app, "Line 39."), "it starts at the end");
    entries.update(|entries| entries.extend((40..60).map(entry)));
    app.settle();
    assert!(shows(&app, "Line 59."), "new lines scroll in");
    assert!(app.find(Role::Button, "Jump to latest").is_none());

    app.wheel(Offset::new(450.0, 400.0), -300.0);
    assert!(!shows(&app, "Line 59."));
    let line = |app: &Harness| app.node(Role::Text, "Line 40.").bounds;
    let place = line(&app);
    entries.update(|entries| entries.push(entry(60)));
    app.settle();
    assert_eq!(line(&app), place, "what the reader looks at stays");
    app.click(Role::Button, "Jump to latest");
    assert!(shows(&app, "Line 60."));
    assert!(app.find(Role::Button, "Jump to latest").is_none());
}

#[test]
fn options_move_between_the_lists_and_the_keyboard_follows() {
    let chosen = Signal::new(vec![2]);
    let list = TransferList::new("Columns", ["Name", "Owner", "Status"], chosen.clone());
    let mut app = show(500.0, list);
    app.click(Role::Button, "Add Owner");
    assert_eq!(chosen.get_untracked(), [2, 1]);
    assert_eq!(app.focused(), Some("Add Name"));
    app.click(Role::Button, "Remove Status");
    assert_eq!(chosen.get_untracked(), [1]);
    assert_eq!(app.focused(), Some("Remove Owner"));
    app.click(Role::TextField, "Search the options");
    app.text("STAT");
    assert!(app.find(Role::Button, "Add Name").is_none());
    app.click(Role::Button, "Add all");
    assert_eq!(chosen.get_untracked(), [1, 2], "only those that match");
    assert!(app.dump().contains("No results"));
    app.click(Role::Button, "Clear");
    assert!(chosen.get_untracked().is_empty());
}

fn clothes() -> [Node; 3] {
    let shirts = Node::new("Shirts").children([Node::new("Linen"), Node::new("Flannel")]);
    [
        Node::new("Sale").enabled(false),
        Node::new("Clothing").children([Node::new("Hats"), shirts]),
        Node::new("Garden").children([Node::new("Pots")]),
    ]
}

#[test]
fn a_nested_choice_is_reached_by_keyboard() {
    let chosen = Signal::new(None);
    let mut app = show(500.0, Cascader::new("Category", clothes(), chosen.clone()));
    app.key(Code::Tab);
    app.key(Code::Enter);
    assert_eq!(app.focused(), Some("Clothing"));
    for (code, row) in [
        (Code::ArrowUp, "Garden"),
        (Code::ArrowRight, "Pots"),
        (Code::ArrowLeft, "Garden"),
        (Code::ArrowDown, "Clothing"),
        (Code::ArrowRight, "Hats"),
        (Code::ArrowDown, "Shirts"),
        (Code::ArrowRight, "Linen"),
        (Code::End, "Flannel"),
    ] {
        app.key(code);
        assert_eq!(app.focused(), Some(row), "after {code:?}");
    }
    app.key(Code::Enter);
    let labels = ["Clothing", "Shirts", "Flannel"].map(str::to_owned);
    assert_eq!(chosen.get_untracked(), Some(labels.to_vec()));
    let trigger = "Category: Clothing / Shirts / Flannel";
    assert_eq!(app.focused(), Some(trigger));
    app.key(Code::Enter);
    assert_eq!(app.focused(), Some("Flannel"), "it opens at the choice");
    app.key(Code::Escape);
    assert!(app.find(Role::Button, "Flannel").is_none());
}

#[test]
fn a_nested_choice_is_reached_by_pointer() {
    let chosen = Signal::new(None);
    let mut app = show(500.0, Cascader::new("Category", clothes(), chosen.clone()));
    app.click(Role::Button, "Category: Choose");
    app.click(Role::Button, "Garden");
    assert_eq!(chosen.get_untracked(), None, "a group only opens");
    app.click(Role::Button, "Pots");
    let labels = ["Garden", "Pots"].map(str::to_owned);
    assert_eq!(chosen.get_untracked(), Some(labels.to_vec()));
}

#[test]
fn a_month_shows_its_events_and_lists_those_that_do_not_fit() {
    let opened = Rc::new(RefCell::new(Vec::new()));
    let sink = opened.clone();
    let month = Signal::new(day(17));
    let mut events = vec![Event::new("Trip", day(1), Color::BLACK).until(day(3))];
    events.extend(["A", "B", "C", "D"].map(|title| Event::new(title, day(17), Color::BLACK)));
    let calendar = EventCalendar::new(month.clone(), day(17), events, move |event| {
        sink.borrow_mut().push(event);
    });
    let mut app = show(800.0, calendar);
    let trips = app
        .nodes()
        .filter(|node| {
            node.role == Role::Button
                && node
                    .label
                    .as_deref()
                    .is_some_and(|label| label.starts_with("Trip,"))
        })
        .count();
    assert_eq!(trips, 3, "one for each day");
    let c = format!("C, {}", day(17).long());
    assert!(app.find(Role::Button, &c).is_none());
    app.click(Role::Button, "2 more events");
    app.click(Role::Button, &c);
    assert_eq!(*opened.borrow(), [3]);
    assert!(app.find(Role::Button, &c).is_none(), "the list closes");
    app.click(Role::Button, "Next month");
    assert_eq!(month.get_untracked(), day(1).add_months(1));
    app.click(Role::Button, "Today");
    assert_eq!(month.get_untracked(), day(17));
}

#[test]
fn filters_decide_what_matches() {
    let filter = |comparison, value: &str| Filter {
        field: 0,
        comparison,
        value: value.to_owned(),
    };
    for (comparison, value, expected) in [
        (Comparison::Is, "open", true),
        (Comparison::Is, "ope", false),
        (Comparison::IsNot, "open", false),
        (Comparison::Contains, "PE", true),
        (Comparison::Lacks, "pe", false),
        (Comparison::Lacks, "", true),
        (Comparison::Is, "", true),
    ] {
        let filter = filter(comparison, value);
        assert_eq!(filter.matches("Open"), expected, "{filter:?}");
    }
}

#[test]
fn filters_are_added_changed_and_removed() {
    let filters = Signal::new(Vec::new());
    let fields = [
        FilterField::choice("Status", ["Open", "Done"]),
        FilterField::text("Title"),
    ];
    let mut app = show(700.0, Filters::new(fields, filters.clone()));
    for field in ["Status", "Title"] {
        app.click(Role::Button, "Add filter");
        app.click(Role::MenuItem, field);
    }
    app.click(Role::Button, "Status comparison: is");
    app.click(Role::MenuItem, "is not");
    app.click(Role::Button, "Status value: anything");
    app.click(Role::MenuItem, "Done");
    app.click(Role::TextField, "Title value");
    app.text("bill");
    let title = Filter {
        field: 1,
        comparison: Comparison::Contains,
        value: "bill".to_owned(),
    };
    let status = Filter {
        field: 0,
        comparison: Comparison::IsNot,
        value: "Done".to_owned(),
    };
    assert_eq!(filters.get_untracked(), [status, title.clone()]);
    app.click(Role::Button, "Remove the Status filter");
    assert_eq!(filters.get_untracked(), [title]);
    let value = &app.node(Role::TextField, "Title value").value;
    assert_eq!(value.as_deref(), Some("bill"));
    app.click(Role::Button, "Clear");
    assert!(filters.get_untracked().is_empty());
}
