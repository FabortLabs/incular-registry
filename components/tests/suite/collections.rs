//! Lists, boards and tables that the user rearranges, and the video player.

use crate::support::{Harness, center};
use incular::{prelude::*, semantics::Role};
use incular_registry_components::ui::{
    data_table::{DataColumn, DataTable, Sort},
    date::Date,
    kanban::{Kanban, relocate},
    kibo::contribution_graph::{ContributionGraph, level},
    sortable::Sortable,
    theme::Theme,
    video_player::{Playback, VideoPlayer, clock},
};
use std::{cell::RefCell, collections::BTreeSet, rc::Rc};

fn show(content: impl Into<Widget>) -> Harness {
    Harness::new(Theme::light(), Container::new().width(480.0).child(content))
}

fn line(text: &str) -> Widget {
    Text::new(text).into()
}

fn letters() -> (Signal<Vec<&'static str>>, Harness, Rc<RefCell<u32>>) {
    let items = Signal::new(vec!["A", "B", "C"]);
    let changes = Rc::new(RefCell::new(0));
    let count = changes.clone();
    let list = Sortable::new("Letters", items.clone(), ToString::to_string, |item| {
        line(item)
    })
    .on_change(move |_| *count.borrow_mut() += 1);
    (items, show(list), changes)
}

#[test]
fn a_sortable_moves_with_the_arrow_keys() {
    let (items, mut app, changes) = letters();
    app.key(Code::Tab);
    assert_eq!(app.focused(), Some("Move A"));
    app.key(Code::ArrowUp);
    assert_eq!(*changes.borrow(), 0, "it is first already");
    app.key(Code::ArrowDown);
    assert_eq!(items.get_untracked(), ["B", "A", "C"]);
    assert_eq!(app.focused(), Some("Move A"), "focus goes along");
    app.key(Code::End);
    assert_eq!(items.get_untracked(), ["B", "C", "A"]);
    assert_eq!(app.focused(), Some("Move A"));
    let place = app.node(Role::Button, "Move A").value.clone();
    assert_eq!(place.as_deref(), Some("3 of 3"));
    assert_eq!(*changes.borrow(), 2);
}

#[test]
fn a_sortable_moves_by_dragging() {
    let (items, mut app, changes) = letters();
    let grip = |app: &Harness, name: &str| center(app.node(Role::Button, name).bounds);
    let (first, last) = (grip(&app, "Move A"), grip(&app, "Move C"));
    app.drag(first, last);
    assert_eq!(items.get_untracked(), ["B", "C", "A"]);
    app.drag(last, first);
    assert_eq!(items.get_untracked(), ["A", "B", "C"]);
    app.drag(first, Offset::new(first.x, 470.0));
    assert_eq!(items.get_untracked(), ["A", "B", "C"], "nothing is there");
    assert_eq!(*changes.borrow(), 2);
}

fn board(cards: &Signal<Vec<Vec<&'static str>>>) -> Kanban<&'static str> {
    Kanban::new(
        ["To do", "Doing", "Done"],
        cards.clone(),
        ToString::to_string,
        |card| line(card),
    )
}

#[test]
fn a_board_moves_cards_with_the_arrow_keys() {
    let cards = Signal::new(vec![vec!["A", "B"], vec!["C"]]);
    let mut app = show(board(&cards));
    app.key(Code::Tab);
    app.key(Code::ArrowDown);
    assert_eq!(cards.get_untracked(), [vec!["B", "A"], vec!["C"], vec![]]);
    app.key(Code::ArrowRight);
    assert_eq!(cards.get_untracked(), [vec!["B"], vec!["C", "A"], vec![]]);
    app.key(Code::ArrowRight);
    assert_eq!(cards.get_untracked(), [vec!["B"], vec!["C"], vec!["A"]]);
    app.key(Code::ArrowRight);
    assert_eq!(app.focused(), Some("Move A"), "there is no fourth column");
    let place = app.node(Role::Button, "Move A").value.clone();
    assert_eq!(place.as_deref(), Some("Done, 1 of 1"));
}

#[test]
fn a_board_moves_cards_by_dragging() {
    let cards = Signal::new(vec![vec!["A", "B"], vec!["C"], vec![]]);
    let mut app = show(board(&cards));
    let grip = |app: &Harness, name: &str| center(app.node(Role::Button, name).bounds);
    let to = grip(&app, "Move C");
    app.drag(grip(&app, "Move B"), to);
    assert_eq!(cards.get_untracked(), [vec!["A"], vec!["B", "C"], vec![]]);
    let done = center(app.node(Role::Group, "Done").bounds);
    app.drag(grip(&app, "Move B"), done);
    assert_eq!(cards.get_untracked(), [vec!["A"], vec!["C"], vec!["B"]]);
}

#[test]
fn a_right_to_left_board_mirrors_its_keys() {
    let cards = Signal::new(vec![vec!["A"], vec![], vec![]]);
    let mut app = show(Directionality::new(TextDirection::Rtl, board(&cards)));
    app.key(Code::Tab);
    app.key(Code::ArrowLeft);
    assert_eq!(cards.get_untracked(), [vec![], vec!["A"], vec![]]);
}

#[test]
fn relocating_ignores_places_that_do_not_exist() {
    let mut cards = vec![vec![1, 2], vec![]];
    assert_eq!(relocate(&mut cards, (0, 5), (1, 0)), None);
    assert_eq!(relocate(&mut cards, (0, 0), (7, 0)), None);
    assert_eq!(cards, [vec![1, 2], vec![]]);
    assert_eq!(relocate(&mut cards, (0, 0), (0, usize::MAX)), Some((0, 1)));
    assert_eq!(cards, [vec![2, 1], vec![]]);
}

fn people() -> DataTable<(&'static str, u32)> {
    DataTable::new(
        "People",
        [
            DataColumn::new("Name", |row: &(&str, u32)| row.0.to_owned())
                .sort_by(|first, second| first.0.cmp(second.0)),
            DataColumn::new("Age", |row: &(&str, u32)| row.1.to_string())
                .sort_by(|first, second| first.1.cmp(&second.1)),
        ],
        [("Bo", 40), ("Al", 9), ("Cy", 40), ("Di", 100)],
    )
}

#[test]
fn rows_are_searched_and_sorted() {
    let table = people();
    let by = |column, descending| Some(Sort { column, descending });
    assert_eq!(table.shown("", None), [0, 1, 2, 3]);
    assert_eq!(table.shown("", by(0, false)), [1, 0, 2, 3]);
    assert_eq!(table.shown("", by(1, false)), [1, 0, 2, 3], "9 before 40");
    assert_eq!(table.shown("", by(1, true)), [3, 0, 2, 1], "ties stay");
    assert_eq!(table.shown("40 B", None), [0], "every word, any column");
    assert_eq!(table.shown("nobody", None), [0; 0]);
}

#[test]
fn a_data_table_sorts_pages_searches_and_selects() {
    let selected = Signal::new(BTreeSet::new());
    let table = people()
        .page_size(2)
        .search("Search")
        .selected(selected.clone());
    let mut app = show(table);
    let row = |app: &Harness, name: &str| {
        let label = format!("Select {name}");
        app.find(Role::Checkbox, &label).is_some()
    };
    assert!(row(&app, "Bo") && row(&app, "Al") && !row(&app, "Cy"));

    app.click(Role::Button, "Sort by Age");
    app.click(Role::Button, "Sort by Age");
    let order = app.node(Role::Button, "Sort by Age").value.clone();
    assert_eq!(order.as_deref(), Some("descending"));
    assert!(row(&app, "Di") && row(&app, "Bo"));
    app.click(Role::Checkbox, "Select Di");
    assert_eq!(selected.get_untracked(), BTreeSet::from([3]));

    app.click(Role::Button, "Next page");
    assert!(row(&app, "Cy") && row(&app, "Al"));
    app.click(Role::TextField, "Search People");
    app.text("40");
    assert!(row(&app, "Bo") && row(&app, "Cy"), "back on the first page");
    app.click(Role::Checkbox, "Select all rows");
    assert_eq!(selected.get_untracked(), BTreeSet::from([0, 2, 3]));
    app.click(Role::Checkbox, "Select all rows");
    assert_eq!(selected.get_untracked(), BTreeSet::from([3]));

    app.click(Role::TextField, "Search People");
    app.text("0000");
    assert!(app.dump().contains("No results"));
}

#[test]
fn a_video_player_plays_seeks_and_mutes() {
    let playback = Playback {
        playing: Signal::new(false),
        position: Signal::new(95.0),
        duration: 100.0,
        volume: Signal::new(0.6),
    };
    let seeks = Rc::new(RefCell::new(Vec::new()));
    let seek = seeks.clone();
    let player = VideoPlayer::new("Trailer", Container::new(), playback.clone())
        .on_seek(move |to| seek.borrow_mut().push(to));
    let mut app = show(SizedBox::new().height(300.0).child(player));
    app.click(Role::Button, "Play");
    assert!(playback.playing.get_untracked());
    assert!(app.find(Role::Button, "Pause").is_some());
    app.click_at(Offset::new(320.0, 150.0));
    assert!(!playback.playing.get_untracked(), "the picture toggles too");

    app.click(Role::Button, "Play");
    app.character(Code::KeyL, "l");
    app.character(Code::KeyJ, "j");
    assert_eq!(*seeks.borrow(), [100.0, 90.0], "it stops at the end");
    let time = app.node(Role::Slider, "Position").value.clone();
    assert_eq!(time.as_deref(), Some("1:30 of 1:40"));

    app.click(Role::Button, "Mute");
    assert!(playback.volume.get_untracked().abs() < f64::EPSILON);
    app.character(Code::KeyM, "m");
    assert!((playback.volume.get_untracked() - 0.6).abs() < f64::EPSILON);
}

#[test]
fn times_are_written_like_a_clock() {
    let cases = [
        (0.0, "0:00"),
        (65.9, "1:05"),
        (3723.0, "1:02:03"),
        (-1.0, "0:00"),
        (f64::NAN, "0:00"),
    ];
    for (seconds, expected) in cases {
        assert_eq!(clock(seconds), expected);
    }
}

#[test]
fn a_contribution_graph_is_summed_up() {
    let start = Date::new(2026, 3, 4).expect("a date");
    let app = show(ContributionGraph::new(start, [1, 0, 5]).noun("commits"));
    let label = "6 commits from 4 March 2026 to 6 March 2026";
    assert!(app.find(Role::Image, label).is_some(), "{}", app.dump());
}

#[test]
fn any_activity_has_a_shade() {
    let levels = [0, 1, 25, 26, 100].map(|count| level(count, 100));
    assert_eq!(levels, [0, 1, 1, 2, 4]);
    assert_eq!(level(0, 0), 0);
    assert_eq!(level(u32::MAX, u32::MAX), 4);
}
