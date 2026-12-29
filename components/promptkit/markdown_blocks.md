# Markdown blocks

Markdown, taken apart into blocks and pieces of text.

```sh
cargo incular add promptkit/markdown_blocks
```

- Works with incular 0.1.6
- Needs the crate pulldown-cmark 0.13.6

## ui/promptkit/markdown_blocks.rs

```rust
//! Markdown, taken apart into blocks and pieces of text.

use pulldown_cmark::{Alignment, CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use std::{iter::Peekable, rc::Rc};

/// Text that looks the same from its start to its end.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Piece {
    pub text: String,
    pub strong: bool,
    pub emphasis: bool,
    pub struck: bool,
    pub code: bool,
    /// Where it leads.
    pub link: Option<Rc<str>>,
}

/// The pieces of a paragraph, a heading or a cell.
pub type Pieces = Vec<Piece>;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ListEntry {
    /// Whether a task is done, if this is a task.
    pub done: Option<bool>,
    pub blocks: Vec<Block>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Block {
    /// With its level, from 1 to 6.
    Heading(u8, Pieces),
    Paragraph(Pieces),
    Code {
        /// What follows the opening fence, or nothing.
        language: String,
        text: String,
    },
    Quote(Vec<Self>),
    List {
        /// The number of the first entry, if they are counted.
        start: Option<u64>,
        entries: Vec<ListEntry>,
    },
    Table {
        head: Vec<Pieces>,
        /// Whether each column is lined up at its end.
        at_end: Vec<bool>,
        rows: Vec<Vec<Pieces>>,
    },
    Rule,
}

/// Reads `text` as `CommonMark` with tables, tasks and struck text. Every text
/// is valid, so one that is still being written can be shown at any time.
#[must_use]
pub fn blocks(text: &str) -> Vec<Block> {
    let options =
        Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
    let mut events = Parser::new_ext(text, options).peekable();
    all_blocks(&mut events)
}

type Events<'a> = Peekable<Parser<'a>>;

/// The blocks up to the end of what holds them, which is passed too.
fn all_blocks(events: &mut Events<'_>) -> Vec<Block> {
    let mut blocks = Vec::new();
    while let Some(event) = events.peek() {
        if matches!(event, Event::End(_)) {
            events.next();
            break;
        }
        if !starts_block(event) {
            // An entry of a list may have text without a paragraph.
            let (pieces, _) = pieces(events);
            blocks.push(Block::Paragraph(pieces));
            continue;
        }
        let block = match events.next() {
            Some(Event::Rule) => Some(Block::Rule),
            Some(Event::Start(tag)) => block(tag, events),
            _ => None,
        };
        blocks.extend(block);
    }
    blocks
}

const fn starts_block(event: &Event<'_>) -> bool {
    match event {
        Event::Rule => true,
        Event::Start(tag) => !matches!(
            tag,
            Tag::Emphasis | Tag::Strong | Tag::Strikethrough | Tag::Link { .. } | Tag::Image { .. }
        ),
        _ => false,
    }
}

fn block(tag: Tag<'_>, events: &mut Events<'_>) -> Option<Block> {
    match tag {
        Tag::Heading { level, .. } => Some(Block::Heading(number(level), whole(events))),
        Tag::Paragraph => Some(Block::Paragraph(whole(events))),
        Tag::BlockQuote(_) => Some(Block::Quote(all_blocks(events))),
        Tag::CodeBlock(kind) => {
            let language = match kind {
                CodeBlockKind::Fenced(name) => name.into_string(),
                CodeBlockKind::Indented => String::new(),
            };
            let mut text = plain(events);
            text.truncate(text.trim_end().len());
            Some(Block::Code { language, text })
        }
        // Tags are shown, not followed.
        Tag::HtmlBlock => {
            let text = plain(events).trim_end().to_owned();
            let text = Piece {
                text,
                ..Piece::default()
            };
            Some(Block::Paragraph(vec![text]))
        }
        Tag::List(start) => {
            let mut entries = Vec::new();
            while events.next() == Some(Event::Start(Tag::Item)) {
                entries.push(entry(events));
            }
            Some(Block::List { start, entries })
        }
        Tag::Table(columns) => Some(table(&columns, events)),
        _ => {
            all_blocks(events);
            None
        }
    }
}

const fn number(level: HeadingLevel) -> u8 {
    match level {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

fn entry(events: &mut Events<'_>) -> ListEntry {
    // The mark of a task is the first thing in it, or in its first paragraph.
    let paragraph = events
        .next_if(|event| matches!(event, Event::Start(Tag::Paragraph)))
        .is_some();
    let mut done = None;
    if let Some(Event::TaskListMarker(is_done)) = events.peek() {
        done = Some(*is_done);
        events.next();
    }
    let mut blocks = Vec::new();
    if paragraph {
        blocks.push(Block::Paragraph(whole(events)));
    }
    blocks.extend(all_blocks(events));
    ListEntry { done, blocks }
}

fn table(columns: &[Alignment], events: &mut Events<'_>) -> Block {
    let mut rows = Vec::new();
    while let Some(Event::Start(_)) = events.next() {
        let mut cells = Vec::new();
        while let Some(Event::Start(_)) = events.next() {
            cells.push(whole(events));
        }
        rows.push(cells);
    }
    let head = if rows.is_empty() {
        Vec::new()
    } else {
        rows.remove(0)
    };
    let at_end = columns.iter().map(|column| *column == Alignment::Right);
    Block::Table {
        head,
        at_end: at_end.collect(),
        rows,
    }
}

/// The text up to the end of what holds it, as it is.
fn plain(events: &mut Events<'_>) -> String {
    let mut whole = String::new();
    for event in events.by_ref() {
        match event {
            Event::Text(text) | Event::Html(text) => whole.push_str(&text),
            Event::End(TagEnd::CodeBlock | TagEnd::HtmlBlock) => break,
            _ => {}
        }
    }
    whole
}

/// The pieces up to the end of what holds them, which is passed too.
fn whole(events: &mut Events<'_>) -> Pieces {
    let (pieces, ended) = pieces(events);
    if ended {
        events.next();
    }
    pieces
}

/// The pieces up to a block or an end that is not theirs, and whether it is an
/// end.
fn pieces(events: &mut Events<'_>) -> (Pieces, bool) {
    let mut pieces: Pieces = Vec::new();
    // How the text looks inside of each tag that is open.
    let mut looks = vec![Piece::default()];
    while let Some(event) = events.peek() {
        let is_end = matches!(event, Event::End(_));
        if (is_end && looks.len() == 1) || starts_block(event) {
            return (pieces, is_end);
        }
        let Some(event) = events.next() else { break };
        let mut look = looks.last().cloned().unwrap_or_default();
        match event {
            Event::End(_) => {
                looks.pop();
                continue;
            }
            Event::Start(tag) => {
                match tag {
                    Tag::Emphasis => look.emphasis = true,
                    Tag::Strong => look.strong = true,
                    Tag::Strikethrough => look.struck = true,
                    Tag::Link { dest_url, .. } => look.link = Some((*dest_url).into()),
                    _ => {}
                }
                looks.push(look);
                continue;
            }
            Event::Code(text) => {
                look.code = true;
                look.text = text.into_string();
            }
            Event::Text(text) | Event::InlineHtml(text) | Event::Html(text) => {
                look.text = text.into_string();
            }
            Event::SoftBreak | Event::HardBreak => look.text = "\n".into(),
            _ => continue,
        }
        push(&mut pieces, look);
    }
    (pieces, false)
}

/// Adds `next`, to the last piece if both look the same.
fn push(pieces: &mut Pieces, next: Piece) {
    let look = |piece: &Piece| (piece.strong, piece.emphasis, piece.struck, piece.code);
    match pieces.last_mut() {
        Some(last) if look(last) == look(&next) && last.link == next.link => {
            last.text.push_str(&next.text);
        }
        _ => pieces.push(next),
    }
}

// Adapted from Prompt Kit, <https://github.com/ibelick/prompt-kit>, under the MIT License:
//
// Copyright (c) 2025 Julien Thibeaut
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to
// deal in the Software without restriction, including without limitation the
// rights to use, copy, modify, merge, publish, distribute, sublicense, and/or
// sell copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in
// all copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
// FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS
// IN THE SOFTWARE.
```
