//! The behaviour of the Astryx and ReUI components.

use crate::support::{Harness, center};
use incular::{prelude::*, semantics::Role};
use incular_registry_components::ui::{
    astryx::{
        comment_pin::CommentPin,
        comments::{Comment, CommentAction, Comments, Entry},
        date_range_input::DateRangeInput,
        line_clamp::LineClamp,
        list_input::{Field, Fields, ListInput},
        ruby_text::RubyText,
    },
    calendar::DateRange,
    date::Date,
    reui::{
        date_selector::{DateRule, DateSelector, Span, Unit, When},
        file_type::{FileKind, FileType},
        frame::Frame,
    },
    theme::Theme,
};
use std::{cell::Cell, cell::RefCell, rc::Rc};

fn show(content: impl Into<Widget>) -> Harness {
    Harness::sized(
        Theme::light(),
        [640, 700],
        SizedBox::new()
            .width(440.0)
            .child(Center::new(content).height_factor(1.0)),
    )
}

fn date(year: u16, month: u8, day: u8) -> Date {
    Date::new(year, month, day).expect("a real date")
}

#[test]
fn a_pin_says_what_it_stands_for() {
    let pressed = Rc::new(Cell::new(0));
    let own = pressed.clone();
    let people = ["Ada Holt", "Tom Reed"];
    let pin = CommentPin::new("About the door", people, move || own.set(own.get() + 1));
    let mut app = show(pin.threads(2).unread(true));
    app.click(Role::Button, "About the door, 2 threads, unread");
    assert_eq!(pressed.get(), 1);
}

#[test]
fn threads_are_answered_and_settled() {
    let entries = Signal::new(vec![
        Entry::Event {
            text: "It began".into(),
            time: "Monday".into(),
        },
        Entry::Thread {
            first: Comment::new("Ada Holt", "Tuesday", "Slate?"),
            replies: Vec::new(),
            resolved: false,
        },
    ]);
    let actions = Rc::new(RefCell::new(Vec::new()));
    let (to, own) = (actions.clone(), entries.clone());
    let act = move |action| {
        if let CommentAction::Resolve { resolved: to, .. } = &action {
            own.update(|entries| {
                if let Some(Entry::Thread { resolved, .. }) = entries.get_mut(1) {
                    *resolved = *to;
                }
            });
        }
        to.borrow_mut().push(action);
    };
    let mut app = show(Comments::new(entries, act));
    app.click(Role::Button, "Comment");
    assert!(actions.borrow().is_empty(), "there is nothing to send");
    app.click(Role::TextArea, "Your comment");
    app.text("Hello");
    app.click(Role::Button, "Comment");
    app.click(Role::Button, "Reply");
    app.click(Role::TextArea, "Your reply");
    app.text("Yes");
    app.click(Role::Button, "Send");
    app.click(Role::Button, "Resolve");
    assert!(app.find(Role::Button, "Reply").is_none(), "it is settled");
    app.click(Role::Button, "Reopen");
    let settled = |resolved| CommentAction::Resolve {
        thread: 1,
        resolved,
    };
    let done = [
        CommentAction::Add("Hello".into()),
        CommentAction::Reply {
            thread: 1,
            text: "Yes".into(),
        },
        settled(true),
        settled(false),
    ];
    assert_eq!(*actions.borrow(), done);
}

#[test]
fn rows_are_added_filled_moved_and_removed() {
    let rows = Signal::new(vec![Fields::new(["Flour"]), Fields::new(["Pears"])]);
    let list = ListInput::new("Food", "food", [Field::new("Name", 1)], rows.clone()).most(3);
    let mut app = show(list);
    let texts = || {
        let rows = rows.get();
        let texts = rows.iter().map(|row| row.texts().concat());
        texts.collect::<Vec<String>>()
    };
    app.click(Role::Button, "Add food");
    assert_eq!(texts(), ["Flour", "Pears", ""]);
    app.click(Role::Button, "Add food");
    assert_eq!(texts().len(), 3, "there are no more than three");
    app.click(Role::Button, "Remove Empty food");
    let fields = app.nodes().filter(|node| node.role == Role::TextField);
    let place = fields.last().map(|field| center(field.bounds));
    app.click_at(place.expect("a field"));
    app.select_all();
    app.text("Plums");
    assert_eq!(texts(), ["Flour", "Plums"], "{}", app.dump());
    let from = center(app.node(Role::Button, "Move Flour").bounds);
    app.press_at(from);
    for step in 1..=10_u8 {
        app.move_to(from + Offset::new(0.0, f32::from(step) * 7.0));
    }
    app.release_at(from + Offset::new(0.0, 70.0));
    app.settle();
    assert_eq!(texts(), ["Plums", "Flour"], "the grip drags the row");
    app.click(Role::Button, "Remove Flour");
    assert_eq!(texts(), ["Plums"]);
}

#[test]
fn only_long_text_is_cut() {
    let app = show(LineClamp::new("Short.", 2));
    assert!(app.find(Role::Button, "Show more").is_none());
    let mut app = show(LineClamp::new("A long line of words. ".repeat(20), 2));
    let more = app.node(Role::Button, "Show more").bounds.origin.y;
    app.click(Role::Button, "Show more");
    let less = app.node(Role::Button, "Show less").bounds.origin.y;
    assert!(less > more + 10.0, "a line at least: {more} {less}");
    app.click(Role::Button, "Show less");
    assert!(app.find(Role::Button, "Show more").is_some());
}

#[test]
fn notes_are_read_after_their_words() {
    let app = show(RubyText::new([("Llyn", "lake"), ("Fach", "")]));
    assert!(app.find(Role::Text, "Llyn (lake) Fach").is_some());
}

#[test]
fn a_range_is_picked_by_day_or_by_name() {
    let today = date(2026, 5, 20);
    let range = Signal::new(None);
    let week = DateRange {
        start: date(2026, 5, 14),
        end: Some(today),
    };
    let input = DateRangeInput::new("Stay", range.clone(), today).shortcuts([("A week", week)]);
    let mut app = show(input);
    app.click(Role::Button, "Stay");
    app.click(Role::Button, "A week");
    assert_eq!(range.get(), Some(week));
    assert!(app.find(Role::Button, "A week").is_none(), "it closes");
    app.click(Role::Button, "Stay");
    app.click(Role::Button, "4 May 2026");
    assert!(app.find(Role::Button, "A week").is_some(), "it stays open");
    app.click(Role::Button, "8 May 2026");
    let days = DateRange {
        start: date(2026, 5, 4),
        end: Some(date(2026, 5, 8)),
    };
    assert_eq!(range.get(), Some(days));
    assert!(app.find(Role::Button, "A week").is_none(), "it closes");
}

#[test]
fn spans_know_their_days_and_names() {
    let day = date(2026, 5, 20);
    let whole = |unit| {
        let span = Span::of(unit, day);
        (span.first(), span.last(), span.name())
    };
    let named = |first, last, name: &str| (first, last, name.to_string());
    assert_eq!(
        whole(Unit::Month),
        named(date(2026, 5, 1), date(2026, 5, 31), "May 2026")
    );
    assert_eq!(
        whole(Unit::Quarter),
        named(date(2026, 4, 1), date(2026, 6, 30), "Q2 2026")
    );
    assert_eq!(
        whole(Unit::HalfYear),
        named(date(2026, 1, 1), date(2026, 6, 30), "H1 2026")
    );
    assert_eq!(
        whole(Unit::Year),
        named(date(2026, 1, 1), date(2026, 12, 31), "2026")
    );
}

#[test]
fn a_rule_fits_the_right_dates() {
    let quarter = Span::of(Unit::Quarter, date(2026, 5, 20));
    let rule = |when, to| DateRule {
        when,
        unit: Unit::Quarter,
        from: Some(quarter),
        to,
    };
    let (before, inside, after) = (date(2026, 3, 31), date(2026, 4, 1), date(2026, 7, 1));
    let fits = |rule: DateRule| [before, inside, after].map(|date| rule.fits(date));
    assert_eq!(fits(DateRule::default()), [true; 3]);
    assert_eq!(fits(rule(When::In, None)), [false, true, false]);
    assert_eq!(fits(rule(When::Before, None)), [true, false, false]);
    assert_eq!(fits(rule(When::After, None)), [false, false, true]);
    let next = Span::of(Unit::Quarter, after);
    assert_eq!(fits(rule(When::Between, Some(next))), [false, true, true]);
}

#[test]
fn a_date_rule_is_built_step_by_step() {
    let rule = Signal::new(DateRule::default());
    let mut app = show(DateSelector::new(rule.clone(), date(2026, 5, 20)));
    app.click(Role::Button, "4 May 2026");
    assert_eq!(rule.get().say().as_deref(), Some("4 May 2026"));
    app.click(Role::Radio, "Quarter");
    assert_eq!(rule.get().say(), None, "a day is no quarter");
    app.click(Role::Radio, "Between");
    app.click(Role::Button, "Q1 2026");
    app.click(Role::Button, "Q3 2026");
    assert_eq!(rule.get().say().as_deref(), Some("Q1 2026 – Q3 2026"));
    app.click(Role::Button, "Q2 2026");
    assert_eq!(rule.get().say().as_deref(), Some("From Q2 2026"));
    app.click(Role::Radio, "Before");
    assert_eq!(rule.get().say().as_deref(), Some("Before Q2 2026"));
    assert!(rule.get().fits(date(2026, 3, 31)));
}

#[test]
fn files_are_told_apart_by_name() {
    let kinds = [
        ("a/b.PDF", FileKind::Document),
        ("archive.tar.gz", FileKind::Archive),
        ("plans/", FileKind::Folder),
        ("README", FileKind::Other),
        ("x.unknown", FileKind::Other),
        ("folder.d/notes", FileKind::Other),
    ];
    for (name, kind) in kinds {
        assert_eq!(FileKind::of(name), kind, "{name}");
    }
    let app = show(FileType::new("report.pdf"));
    assert!(app.find(Role::Image, "PDF file").is_some());
    let app = show(FileType::new("plans/"));
    assert!(app.find(Role::Image, "Folder").is_some());
}

#[test]
fn panels_are_under_the_title() {
    let frame = Frame::new([Text::new("One"), Text::new("Two")]).title("All");
    let app = show(frame.footer(Text::new("End")));
    let top = |text| app.node(Role::Text, text).bounds.origin.y;
    assert!(top("All") < top("One") && top("One") < top("Two") && top("Two") < top("End"));
}
