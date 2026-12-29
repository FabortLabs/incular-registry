//! Writing with Markdown, and changing slides.

use crate::support::{Harness, center};
use incular::prelude::*;
use incular_registry_components::ui::{
    diceui::{
        presentation::Presentation,
        slides::{Item, Look, Slide, snap},
    },
    kibo::{
        editor::Editor,
        markup::{self, Block, Style},
    },
    theme::Theme,
};

const CONTROL: Modifiers = Modifiers::CONTROL;

fn shortcut(app: &mut Harness, code: Code, letter: &str) {
    app.key_as(code, &KeyboardKey::Character(letter.into()), CONTROL);
}

#[test]
fn a_style_is_given_and_taken_away() {
    let bold = markup::style("a tide", 2..6, Style::Bold);
    assert_eq!(bold.text, "a **tide**");
    assert_eq!(bold.selected, 4..8);
    let plain = markup::style(&bold.text, bold.selected, Style::Bold);
    assert_eq!((plain.text.as_str(), plain.selected), ("a tide", 2..6));
    let link = markup::style("tide", 0..4, Style::Link);
    assert_eq!(link.text, "[tide](https://)");
}

#[test]
fn lines_turn_into_blocks() {
    let turn = |text: &str, block| markup::block(text, &(0..text.len()), block).text;
    assert_eq!(turn("one\ntwo", Block::Numbers), "1. one\n2. two");
    assert_eq!(turn("1. one\n2. two", Block::Tasks), "- [ ] one\n- [ ] two");
    assert_eq!(turn("- [x] one", Block::Tasks), "one");
    assert_eq!(turn("# one", Block::Heading(3)), "### one");
    assert_eq!(turn("one", Block::Code), "```\none\n```");
    let middle = markup::block("a\nb\nc", &(2..2), Block::Quote);
    assert_eq!((middle.text.as_str(), middle.selected), ("a\n> b\nc", 5..5));
    for level in 1..=3 {
        let line = turn("x", Block::Heading(level));
        assert_eq!(markup::block_of(&line), Block::Heading(level));
    }
}

#[test]
fn enter_goes_on_with_a_list_and_ends_it() {
    let enter = |text: &str| markup::enter(text, text.len()).map(|edit| edit.text);
    assert_eq!(enter("- one").as_deref(), Some("- one\n- "));
    assert_eq!(enter("9. nine").as_deref(), Some("9. nine\n10. "));
    assert_eq!(enter("- [x] done").as_deref(), Some("- [x] done\n- [ ] "));
    assert_eq!(enter("- one\n- ").as_deref(), Some("- one\n"));
    assert_eq!(enter("words"), None);
    assert_eq!(enter("# title"), None);
}

#[test]
fn a_command_begins_a_line() {
    assert_eq!(markup::command("a\n/quo", 6), Some(2..6));
    assert_eq!(markup::command("a /quo", 6), None);
    assert_eq!(markup::command("/a/b", 4), None);
    assert_eq!(markup::words("- **one** two\n> three"), 3);
}

#[test]
fn the_editor_takes_commands_and_shortcuts() {
    let text = TextEditingController::new();
    let mut app = Harness::new(Theme::light(), Editor::new("Notes", text.clone()));
    app.click(SemanticRole::TextArea, "Notes");
    app.text("/bull");
    app.key(Code::Enter);
    assert_eq!(text.text(), "- ");
    app.text("tide");
    app.key(Code::Enter);
    assert_eq!(text.text(), "- tide\n- ");
    app.text("moon");
    app.select_all();
    shortcut(&mut app, Code::KeyB, "b");
    assert_eq!(text.text(), "**- tide\n- moon**");
    app.click(SemanticRole::Button, "Bold");
    assert_eq!(text.text(), "- tide\n- moon");
    assert!(app.dump().contains("2 words, 13 characters"));
}

#[test]
fn the_editor_shows_how_it_reads() {
    let text = TextEditingController::with_text("# Tides");
    let mut app = Harness::new(Theme::light(), Editor::new("Notes", text));
    app.click(SemanticRole::Button, "Read");
    app.settle();
    assert!(app.find(SemanticRole::TextArea, "Notes").is_none());
    assert!(!app.dump().contains("# Tides"));
    app.click(SemanticRole::Button, "Write");
    app.settle();
    assert!(app.find(SemanticRole::TextArea, "Notes").is_some());
}

fn oval(place: [f32; 4]) -> Item {
    Item::new(
        Look::Oval {
            color: Color::BLACK,
        },
        place,
    )
}

#[test]
fn things_are_drawn_to_lines_nearby() {
    let other = oval([300.0, 100.0, 100.0, 50.0]);
    let size = Size::new(80.0, 40.0);
    let (at, lines) = snap(Offset::new(305.0, 400.0), size, [&other]);
    assert_eq!((at.x, at.y), (300.0, 400.0));
    assert_eq!(lines, [(true, 300.0)]);
    let (at, lines) = snap(Offset::new(443.0, 253.0), size, []);
    assert_eq!((at.x, at.y), (440.0, 250.0));
    assert_eq!(lines.len(), 2);
}

fn deck() -> (Signal<Vec<Slide>>, Harness) {
    let title = Item::text("Tides", 60.0, Color::BLACK, [200.0, 100.0, 300.0, 80.0]);
    let slides = Signal::new(vec![
        Slide::new(Color::WHITE, [title, oval([600.0, 300.0, 100.0, 100.0])]),
        Slide::new(Color::WHITE, []),
    ]);
    let deck = Presentation::new(slides.clone());
    let deck = SizedBox::new().height(420.0).child(deck);
    (slides, Harness::new(Theme::light(), deck))
}

#[test]
fn a_thing_on_a_slide_is_moved_and_changed() {
    let (slides, mut app) = deck();
    let place = || {
        slides
            .get()
            .first()
            .and_then(|slide| Some(slide.items.first()?.at))
    };
    app.click(SemanticRole::Button, "Tides");
    app.key(Code::ArrowRight);
    app.key(Code::ArrowDown);
    assert_eq!(place(), Some(Offset::new(201.0, 101.0)));
    app.click(SemanticRole::Button, "Undo");
    app.click(SemanticRole::Button, "Undo");
    assert_eq!(place(), Some(Offset::new(200.0, 100.0)));
    app.click(SemanticRole::Button, "Redo");
    assert_eq!(place(), Some(Offset::new(201.0, 100.0)));
    app.click(SemanticRole::Button, "Tides");
    app.click(SemanticRole::TextField, "Text");
    app.select_all();
    app.text("Moon");
    assert!(app.find(SemanticRole::Button, "Moon").is_some());
    app.click(SemanticRole::Button, "Oval");
    app.key(Code::Delete);
    assert!(app.find(SemanticRole::Button, "Oval").is_none());
}

#[test]
fn a_thing_on_a_slide_is_dragged() {
    let (slides, mut app) = deck();
    let from = center(app.node(SemanticRole::Button, "Oval").bounds);
    app.drag(from, Offset::new(from.x - 60.0, from.y));
    let at = slides.get()[0].items[1].at;
    assert!(at.x < 560.0 && (at.y - 300.0).abs() < 9.0, "{at:?}");
}

#[test]
fn slides_are_gone_through() {
    let (_, mut app) = deck();
    app.click(SemanticRole::Button, "Next slide");
    assert!(app.dump().contains("2 of 2"));
    assert!(app.find(SemanticRole::Button, "Tides").is_none());
    app.click(SemanticRole::Radio, "Slide 1");
    assert!(app.find(SemanticRole::Button, "Tides").is_some());
}
