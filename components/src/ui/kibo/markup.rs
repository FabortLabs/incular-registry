//! Changes to text that is written in Markdown: what the buttons of the
//! editor do. Offsets are bytes, as in the text field.

use std::ops::Range;

/// How some words look.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Style {
    Bold,
    Italic,
    Strike,
    Code,
    Link,
}

impl Style {
    /// What stands before and after the words.
    const fn signs(self) -> [&'static str; 2] {
        match self {
            Self::Bold => ["**", "**"],
            Self::Italic => ["_", "_"],
            Self::Strike => ["~~", "~~"],
            Self::Code => ["`", "`"],
            Self::Link => ["[", "](https://)"],
        }
    }
}

/// What a line is.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Block {
    Text,
    /// From 1, the largest, to 3.
    Heading(u8),
    Bullets,
    Numbers,
    Tasks,
    Quote,
    Code,
    Table,
}

impl Block {
    /// What each of its lines begins with. `row` counts from 0.
    fn sign(self, row: usize) -> String {
        match self {
            Self::Heading(level) => format!("{} ", "#".repeat(level.clamp(1, 3).into())),
            Self::Bullets => "- ".to_owned(),
            Self::Numbers => format!("{}. ", row + 1),
            Self::Tasks => "- [ ] ".to_owned(),
            Self::Quote => "> ".to_owned(),
            Self::Text | Self::Code | Self::Table => String::new(),
        }
    }
}

/// A text, and what is selected in it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Edit {
    pub text: String,
    pub selected: Range<usize>,
}

/// Gives the selected words a `style`, or takes it away if they have it.
#[must_use]
pub fn style(text: &str, selected: Range<usize>, style: Style) -> Edit {
    let [open, close] = style.signs();
    let Range { start, end } = selected;
    let (Some(before), Some(words), Some(after)) =
        (text.get(..start), text.get(start..end), text.get(end..))
    else {
        let selected = start..end;
        return Edit {
            text: text.to_owned(),
            selected,
        };
    };
    if let (Some(before), Some(after)) = (before.strip_suffix(open), after.strip_prefix(close)) {
        let start = before.len();
        return Edit {
            text: format!("{before}{words}{after}"),
            selected: start..start + words.len(),
        };
    }
    let start = start + open.len();
    Edit {
        text: format!("{before}{open}{words}{close}{after}"),
        selected: start..start + words.len(),
    }
}

/// Splits what a line begins with from the rest of it.
fn split(line: &str) -> (&str, &str) {
    let digits = line.bytes().take_while(u8::is_ascii_digit).count();
    let hashes = line.bytes().take_while(|byte| *byte == b'#').count();
    let sign = if line.starts_with("- [ ] ") || line.starts_with("- [x] ") {
        6
    } else if line.starts_with("- ") || line.starts_with("> ") {
        2
    } else if digits > 0 && line[digits..].starts_with(". ") {
        digits + 2
    } else if (1..=6).contains(&hashes) && line[hashes..].starts_with(' ') {
        hashes + 1
    } else {
        0
    };
    line.split_at(sign)
}

/// What a line is now.
#[must_use]
pub fn block_of(line: &str) -> Block {
    let (sign, _) = split(line);
    match sign.bytes().next() {
        Some(b'#') => Block::Heading(match sign.len() {
            2 => 1,
            3 => 2,
            _ => 3,
        }),
        Some(b'>') => Block::Quote,
        Some(b'-') if sign.len() == 2 => Block::Bullets,
        Some(b'-') => Block::Tasks,
        Some(_) => Block::Numbers,
        None => Block::Text,
    }
}

/// The whole lines that a selection touches.
fn lines(text: &str, selected: &Range<usize>) -> Range<usize> {
    let start = text.get(..selected.start).and_then(|text| text.rfind('\n'));
    let end = text.get(selected.end..).and_then(|text| text.find('\n'));
    start.map_or(0, |start| start + 1)..end.map_or(text.len(), |end| selected.end + end)
}

/// Makes a `block` of the selected lines, or plain text if they are one
/// already.
#[must_use]
pub fn block(text: &str, selected: &Range<usize>, block: Block) -> Edit {
    let place = lines(text, selected);
    let old = text.get(place.clone()).unwrap_or_default();
    let new = match block {
        Block::Code => format!("```\n{old}\n```"),
        Block::Table => {
            let gap = if old.is_empty() { "" } else { "\n\n" };
            format!("{old}{gap}| Name | Value |\n| --- | --- |\n| One | 1 |")
        }
        block => {
            let there = old.split('\n').all(|line| block_of(line) == block);
            let block = if there { Block::Text } else { block };
            let lines = old.split('\n').enumerate();
            let lines = lines.map(|(row, line)| format!("{}{}", block.sign(row), split(line).1));
            lines.collect::<Vec<_>>().join("\n")
        }
    };
    let caret = match block {
        // In the code, before the last line.
        Block::Code => place.start + new.len() - 4,
        _ => place.start + new.len(),
    };
    let mut text = text.to_owned();
    text.replace_range(place, &new);
    Edit {
        text,
        selected: caret..caret,
    }
}

/// What Enter does at `caret` in a list or a quote: it goes on with it, or
/// ends it when the line is empty. Elsewhere, it does nothing special.
#[must_use]
pub fn enter(text: &str, caret: usize) -> Option<Edit> {
    let place = lines(text, &(caret..caret));
    let line = text.get(place.clone())?;
    let (sign, rest) = split(line);
    if sign.is_empty() || sign.starts_with('#') || caret < place.start + sign.len() {
        return None;
    }
    let mut new = text.to_owned();
    if rest.trim().is_empty() {
        new.replace_range(place.clone(), "");
        return Some(Edit {
            text: new,
            selected: place.start..place.start,
        });
    }
    let sign = match block_of(line) {
        Block::Numbers => {
            let number = sign.trim_end_matches(". ").parse::<usize>().ok()?;
            Block::Numbers.sign(number)
        }
        block => block.sign(0),
    };
    let insert = format!("\n{sign}");
    new.insert_str(caret, &insert);
    let caret = caret + insert.len();
    Some(Edit {
        text: new,
        selected: caret..caret,
    })
}

/// The command that is typed at `caret`, from its slash on. It has to begin
/// the line.
#[must_use]
pub fn command(text: &str, caret: usize) -> Option<Range<usize>> {
    let start = lines(text, &(caret..caret)).start;
    let typed = text.get(start..caret)?.strip_prefix('/')?;
    let letters = |letter: char| letter.is_alphanumeric() || letter == ' ';
    typed.chars().all(letters).then_some(start..caret)
}

/// How many words there are, without the signs around them.
#[must_use]
pub fn words(text: &str) -> usize {
    let word = |word: &&str| word.contains(char::is_alphanumeric);
    text.split_whitespace().filter(word).count()
}

// Adapted from Kibo UI, <https://github.com/shadcnblocks/kibo>, under the MIT License:
//
// Copyright (c) 2023 — Present shadcnblocks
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
