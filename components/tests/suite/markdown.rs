//! What Markdown is read as, and how its links are followed.

use crate::support::Harness;
use incular::{prelude::*, semantics::Role};
use incular_registry_components::ui::{
    promptkit::{
        markdown::Markdown,
        markdown_blocks::{Block, Pieces, blocks},
    },
    theme::Theme,
};
use std::sync::{Arc, Mutex};

fn words(pieces: &Pieces) -> String {
    pieces.iter().map(|piece| piece.text.as_str()).collect()
}

#[test]
fn text_is_taken_apart_into_blocks() {
    let read = blocks("# Title\n\nOne **two** *three*\nfour `five` ~~six~~\n\n---\n\n> Said");
    let [
        Block::Heading(1, title),
        Block::Paragraph(text),
        Block::Rule,
        Block::Quote(said),
    ] = read.as_slice()
    else {
        panic!("{read:?}");
    };
    assert_eq!(words(title), "Title");
    assert_eq!(words(text), "One two three\nfour five six");
    let look = |word: &str| text.iter().find(|piece| piece.text == word).cloned();
    assert!(look("two").is_some_and(|piece| piece.strong));
    assert!(look("three").is_some_and(|piece| piece.emphasis));
    assert!(look("five").is_some_and(|piece| piece.code));
    assert!(look("six").is_some_and(|piece| piece.struck));
    assert!(matches!(said.as_slice(), [Block::Paragraph(_)]));
}

#[test]
fn lists_hold_lists_and_tasks() {
    let read = blocks("3. One\n   - Inner\n4. Two\n\nText\n\n- [x] Done\n\n- [ ] Not **yet**");
    let [
        Block::List {
            start: Some(3),
            entries,
        },
        _,
        Block::List {
            start: None,
            entries: tasks,
        },
    ] = read.as_slice()
    else {
        panic!("{read:?}");
    };
    assert_eq!(entries.len(), 2);
    assert!(matches!(
        entries[0].blocks.as_slice(),
        [Block::Paragraph(_), Block::List { start: None, .. }]
    ));
    let done: Vec<_> = tasks.iter().map(|task| task.done).collect();
    assert_eq!(done, [Some(true), Some(false)]);
    let [Block::Paragraph(text)] = tasks[1].blocks.as_slice() else {
        panic!("{tasks:?}");
    };
    assert_eq!(words(text), "Not yet");
}

#[test]
fn tables_and_code_are_read() {
    let read =
        blocks("| A | B |\n|:--|--:|\n| 1 | *2* |\n\n```rust\nlet a = 1;\n\n```\n\n<b>raw</b>");
    let [
        Block::Table { head, at_end, rows },
        Block::Code { language, text },
        Block::Paragraph(raw),
    ] = read.as_slice()
    else {
        panic!("{read:?}");
    };
    assert_eq!(head.iter().map(words).collect::<Vec<_>>(), ["A", "B"]);
    assert_eq!(at_end, &[false, true]);
    assert_eq!(rows.len(), 1);
    assert!(rows[0][1][0].emphasis);
    assert_eq!((language.as_str(), text.as_str()), ("rust", "let a = 1;"));
    assert_eq!(words(raw), "<b>raw</b>");
}

#[test]
fn every_beginning_of_a_text_can_be_shown() {
    let whole = "# A\n- [x] b\n  1. **c**\n\n| d | e |\n|--|--|\n| f | [g](h) |\n\n```x\ni\n```";
    for (end, _) in whole.char_indices() {
        let read = blocks(&whole[..end]);
        assert!(end == 0 || !read.is_empty(), "{end}");
    }
}

#[test]
fn links_are_followed_with_the_keyboard() {
    let followed = Arc::new(Mutex::new(Vec::new()));
    let write = followed.clone();
    let text = Markdown::new("See [one](a) and [two **bold**](b).").on_link(move |link| {
        if let Ok(mut followed) = write.lock() {
            followed.push(link.to_owned());
        }
    });
    let mut app = Harness::new(Theme::light(), text);
    app.key(Code::Tab);
    app.key(Code::Enter);
    app.key(Code::ArrowRight);
    app.key(Code::Enter);
    // There is no third.
    app.key(Code::ArrowRight);
    app.key(Code::Enter);
    let followed = followed.lock().expect("no test panicked").clone();
    assert_eq!(followed, ["a", "b", "b"]);
}

#[test]
fn the_parts_have_their_roles() {
    let app = Harness::new(
        Theme::light(),
        Markdown::new("## Plan\n\n- [x] Buy brushes\n- [ ] Paint\n\n```rust\nfn a() {}\n```"),
    );
    assert!(
        app.nodes()
            .any(|node| node.label.as_deref() == Some("Plan"))
    );
    let items = app.nodes().filter(|node| node.role == Role::ListItem);
    assert_eq!(items.count(), 2);
    assert!(app.find(Role::Button, "Copy").is_some());
}
