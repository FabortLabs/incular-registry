# Code diff

What changed between two versions of a text, line by line.

```sh
cargo incular add toolui/code_diff
```

- Works with incular 0.1.6
- Also adds: code_block, theme

## Usage

```rust
use crate::ui::toolui::code_diff::CodeDiff;
use incular::prelude::*;

pub fn preview() -> Widget {
    let old = "fn greet() {\n    println!(\"Hello\");\n}";
    let new = "fn greet(name: &str) {\n    println!(\"Hello, {name}\");\n}";
    CodeDiff::new("src/main.rs", old, new).into()
}
```

## ui/toolui/code_diff.rs

```rust
//! What changed between two versions of a text, line by line.

use super::super::{
    code_block::{code_style, frame},
    theme::{Theme, hex, mix},
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Change {
    Kept,
    Added,
    Removed,
}

/// The lines of both texts in order, with as few changes as possible.
#[must_use]
pub fn compare<'a>(old: &'a str, new: &'a str) -> Vec<(Change, &'a str)> {
    let (old, new): (Vec<&str>, Vec<&str>) = (old.lines().collect(), new.lines().collect());
    // How many lines the rest of both texts have in common, from each pair
    // of lines on.
    let mut common = vec![vec![0_usize; new.len() + 1]; old.len() + 1];
    for before in (0..old.len()).rev() {
        for after in (0..new.len()).rev() {
            common[before][after] = if old[before] == new[after] {
                common[before + 1][after + 1] + 1
            } else {
                common[before + 1][after].max(common[before][after + 1])
            };
        }
    }
    let (mut before, mut after) = (0, 0);
    let mut lines = Vec::new();
    while before < old.len() || after < new.len() {
        if before < old.len() && after < new.len() && old[before] == new[after] {
            lines.push((Change::Kept, old[before]));
            before += 1;
            after += 1;
        } else if after == new.len()
            || (before < old.len() && common[before + 1][after] >= common[before][after + 1])
        {
            lines.push((Change::Removed, old[before]));
            before += 1;
        } else {
            lines.push((Change::Added, new[after]));
            after += 1;
        }
    }
    lines
}

/// For files of up to a few thousand lines.
#[derive(Clone, Debug)]
pub struct CodeDiff {
    name: String,
    lines: Rc<[(Change, String)]>,
}

impl CodeDiff {
    /// `name` is the name of the file.
    #[must_use]
    pub fn new(name: impl Into<String>, old: &str, new: &str) -> Self {
        let lines = compare(old, new).into_iter();
        Self {
            name: name.into(),
            lines: lines.map(|(change, line)| (change, line.into())).collect(),
        }
    }

    fn count(&self, change: Change) -> usize {
        self.lines.iter().filter(|line| line.0 == change).count()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let (added, removed) = (self.count(Change::Added), self.count(Change::Removed));
        let note = |text: String, color: Color| Text::new(text).style(code_style(color)).into();
        let bar = Row::new([
            Widget::from(Expanded::new(
                Text::new(self.name.clone())
                    .style(Theme::label(theme.card_foreground))
                    .max_lines(Some(1))
                    .overflow(TextOverflow::Ellipsis),
            )),
            note(format!("+{added}"), ink(theme, Change::Added)),
            note(format!("−{removed}"), ink(theme, Change::Removed)),
        ])
        .spacing(8.0);
        let (mut before, mut after) = (0, 0);
        let rows = self.lines.iter().map(|(change, line)| {
            if *change != Change::Added {
                before += 1;
            }
            if *change != Change::Removed {
                after += 1;
            }
            let number = if *change == Change::Removed {
                before
            } else {
                after
            };
            row(theme, *change, number, line)
        });
        let lines = Column::new(rows)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        let spoken = self.lines.iter().map(|(change, line)| match change {
            Change::Kept => line.clone(),
            Change::Added => format!("added: {line}"),
            Change::Removed => format!("removed: {line}"),
        });
        let diff = frame(theme, Some(bar.into()), lines);
        Semantics::new(ExcludeSemantics::new(diff))
            .role(SemanticRole::Group)
            .label(format!(
                "Changes in {}, lines added: {added}, removed: {removed}",
                self.name
            ))
            .value(spoken.collect::<Vec<_>>().join("\n"))
            .into()
    }
}

/// One line, with its number and what happened to it.
#[must_use]
pub fn row(theme: &Theme, change: Change, number: usize, line: &str) -> Widget {
    let sign = match change {
        Change::Kept => " ",
        Change::Added => "+",
        Change::Removed => "−",
    };
    let color = ink(theme, change);
    let fill = if change == Change::Kept {
        Color::TRANSPARENT
    } else {
        mix(theme.card, color, 12)
    };
    let cell = |text: String, width: f32, color: Color| -> Widget {
        SizedBox::new()
            .width(width)
            .child(
                Text::new(text)
                    .style(code_style(color))
                    .align(TextAlign::Right)
                    .max_lines(Some(1)),
            )
            .into()
    };
    Container::new()
        .color(fill)
        .child(
            Row::new([
                cell(number.to_string(), 32.0, theme.muted_foreground),
                cell(sign.into(), 10.0, color),
                Expanded::new(Text::new(line).style(code_style(theme.card_foreground))).into(),
            ])
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(8.0),
        )
        .into()
}

/// Green for what is new, red for what is gone.
#[must_use]
pub fn ink(theme: &Theme, change: Change) -> Color {
    let dark = theme.foreground.red > theme.background.red;
    match (change, dark) {
        (Change::Kept, _) => theme.muted_foreground,
        (Change::Added, false) => hex(0x15_80_3d),
        (Change::Added, true) => hex(0x4a_de_80),
        (Change::Removed, false) => hex(0xb9_1c_1c),
        (Change::Removed, true) => hex(0xf8_71_71),
    }
}

impl From<CodeDiff> for Widget {
    fn from(value: CodeDiff) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Tool UI, <https://github.com/assistant-ui/tool-ui>, under the MIT License:
//
// Copyright (c) 2025 AgentbaseAI Inc.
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
