//! The behaviour of the Kibo UI components.

use crate::support::{Harness, center};
use incular::{prelude::*, semantics::Role};
use incular_registry_components::ui::{
    button::Button,
    date::Date,
    kibo::{
        deck::{Deck, Throw},
        dialog_stack::{DialogStack, StackedDialog},
        gantt::{Gantt, GanttItem},
        grouped_list::{GroupedItem, GroupedList, ListGroup},
        mini_calendar::MiniCalendar,
        qr_code::{Correction, QrCode},
        qr_matrix::QrMatrix,
        reel::Reel,
        relative_time::{RelativeTime, Zone},
    },
    theme::Theme,
};
use std::{cell::RefCell, rc::Rc, time::Duration};

fn show(content: impl Into<Widget>) -> Harness {
    Harness::new(Theme::light(), content)
}

fn says(app: &Harness, text: &str) -> bool {
    app.nodes().any(|node| {
        node.label
            .as_deref()
            .is_some_and(|label| label.contains(text))
    })
}

/// Read with a decoder that knows nothing of this one.
#[test]
fn a_code_has_the_squares_of_the_standard() {
    let code = QrMatrix::new("HI", Correction::Low).expect("a short text");
    let rows: Vec<String> = (0..code.size())
        .map(|row| {
            (0..code.size())
                .map(|column| if code.is_dark(column, row) { '#' } else { '.' })
                .collect()
        })
        .collect();
    assert_eq!(rows.join("\n"), include_str!("qr_hi.txt").trim_end());
}

#[test]
fn a_code_grows_with_its_text_up_to_a_limit() {
    let size = |length: usize| {
        QrMatrix::new(&"a".repeat(length), Correction::Medium).map(|code| code.size())
    };
    assert_eq!(size(14), Ok(21));
    assert_eq!(size(15), Ok(25));
    assert_eq!(size(2331), Ok(177));
    assert!(size(2332).is_err());
    assert!(QrCode::new(&"a".repeat(3000)).is_err());
}

#[test]
fn cards_are_thrown_by_hand_and_by_key() {
    let (top, thrown) = (Signal::new(0), Rc::new(RefCell::new(Vec::new())));
    let heard = thrown.clone();
    let cards = ["One", "Two", "Three"].map(Text::new);
    let deck = Deck::new("Cards", Size::new(200.0, 200.0), cards, top.clone())
        .empty(Text::new("No more"))
        .on_throw(move |card, throw| heard.borrow_mut().push((card, throw)));
    let mut app = show(deck);
    assert!(says(&app, "One") && !says(&app, "Two"));
    let middle = center(app.node(Role::Group, "Cards").bounds);
    let away = |x: f32| Offset::new(middle.x + x, middle.y);
    // Not far enough.
    app.drag(middle, away(20.0));
    assert_eq!(top.get_untracked(), 0);
    app.drag(middle, away(120.0));
    app.drag(middle, away(-120.0));
    assert!(says(&app, "Three"));
    app.key(Code::Tab);
    app.key(Code::ArrowRight);
    app.settle();
    assert!(says(&app, "No more"));
    let all = [(0, Throw::Right), (1, Throw::Left), (2, Throw::Right)];
    assert_eq!(*thrown.borrow(), all);
}

#[test]
fn dialogs_open_over_each_other() {
    let (open, at) = (Signal::new(true), Signal::new(0));
    let dialog = |title: &str, text: &'static str| {
        StackedDialog::new(
            title,
            move |_| Text::new(text).into(),
            |handle| {
                let handle = handle.clone();
                vec![Button::new("Next").on_press(move || handle.next()).into()]
            },
        )
    };
    let dialogs = [
        dialog("First", "The lower one"),
        dialog("Second", "The upper one"),
    ];
    let mut app = show(DialogStack::new(dialogs, open.clone(), at.clone()));
    assert_eq!(app.focused(), Some("Next"));
    app.click(Role::Button, "Next");
    assert!(says(&app, "The upper one") && !says(&app, "The lower one"));
    app.key(Code::Escape);
    app.settle();
    assert_eq!(at.get_untracked(), 0);
    assert!(says(&app, "The lower one"));
    app.click(Role::Button, "Next");
    app.click(Role::Button, "Next");
    assert!(!open.get_untracked());
}

#[test]
fn a_day_is_picked_from_a_row() {
    let start = Date::new(2026, 6, 28).expect("a date");
    let selected = Signal::new(None);
    let mut app = show(MiniCalendar::new(selected.clone(), start).days(3));
    app.click(Role::Button, &start.add_days(1).long());
    assert_eq!(selected.get_untracked(), Some(start.add_days(1)));
    app.click(Role::Button, "Later days");
    app.click(Role::Button, &start.add_days(5).long());
    assert_eq!(selected.get_untracked(), Date::new(2026, 7, 3));
}

#[test]
fn pictures_go_on_by_themselves_and_by_hand() {
    let (at, ended) = (Signal::new(0), Signal::new(false));
    let end = ended.clone();
    let pages = ["One", "Two", "Three"].map(|name| (name.to_owned(), SizedBox::expand().into()));
    let reel = Reel::new("Reel", pages, at.clone())
        .each(Duration::from_secs(1))
        .on_end(move || {
            end.set(true);
        });
    let mut app = show(reel);
    let wait = |app: &mut Harness, frames: u16| {
        for _ in 0..frames {
            app.advance(Duration::from_millis(16));
        }
    };
    wait(&mut app, 150);
    assert!(at.get_untracked() > 0);
    app.click(Role::Button, "Pause");
    let paused = at.get_untracked();
    wait(&mut app, 300);
    assert_eq!(at.get_untracked(), paused);
    at.set(0);
    app.settle();
    app.click(Role::Button, "Next");
    assert_eq!(at.get_untracked(), 1);
    app.click(Role::Button, "Back");
    assert_eq!(at.get_untracked(), 0);
    for _ in 0..3 {
        app.key(Code::ArrowRight);
    }
    assert!(ended.get_untracked());
}

#[test]
fn an_item_is_moved_to_another_group() {
    let items = Signal::new(vec![
        GroupedItem::new("Sweep", 0),
        GroupedItem::new("Cook", 0),
    ]);
    let groups = ["To do", "Done"].map(|name| ListGroup::new(name, Color::BLACK));
    let list = SizedBox::new()
        .width(300.0)
        .child(GroupedList::new(groups, items.clone()));
    let mut app = show(list);
    app.click(Role::Button, "Move Sweep");
    app.key(Code::ArrowDown);
    app.key(Code::Enter);
    app.settle();
    let groups = |items: &Signal<Vec<GroupedItem>>| -> Vec<(String, usize)> {
        let items = items.get_untracked();
        let items = items.iter();
        items
            .map(|item| (item.title().to_owned(), item.group()))
            .collect()
    };
    let now = [("Cook".to_owned(), 0), ("Sweep".to_owned(), 1)];
    assert_eq!(groups(&items), now);
}

#[test]
fn one_moment_is_told_for_every_place() {
    let zones = [Zone::new("Here", 0), Zone::new("There", 9 * 3600)];
    // The last minute of 1999 in UTC.
    let app = show(RelativeTime::new(zones).at(946_684_740));
    assert!(says(&app, "Here, 31 December, 23:59:00"));
    assert!(says(&app, "There, 1 January, 08:59:00"));
}

#[test]
fn a_plan_is_moved_by_dragging_and_with_keys() {
    let day = |day| Date::new(2026, 3, day).expect("a day");
    let items = vec![GanttItem::new("App", "Maps", day(9), day(20), Color::BLACK)];
    let items = Signal::new(items);
    let content = SizedBox::new()
        .width(700.0)
        .child(Gantt::new("Plan", items.clone()));
    let mut app = show(content);
    let times = |items: &Signal<Vec<GanttItem>>| {
        let items = items.get();
        (items[0].first.day(), items[0].last.day())
    };
    // A day is 8 wide.
    let bar = app.node(Role::Slider, "Maps").bounds;
    let middle = center(bar);
    app.drag(middle, Offset::new(middle.x + 40.0, middle.y));
    app.settle();
    let (first, last) = times(&items);
    assert!((13..=14).contains(&first), "{first}");
    assert_eq!(last - first, 11);
    app.key(Code::ArrowLeft);
    assert_eq!(times(&items), (first - 1, last - 1));
    let bar = app.node(Role::Slider, "Maps").bounds;
    let end = Offset::new(bar.origin.x + bar.size.width - 3.0, middle.y);
    app.drag(end, Offset::new(end.x - 400.0, end.y));
    // An end stops at the other.
    assert_eq!(times(&items), (first - 1, first - 1));
}
