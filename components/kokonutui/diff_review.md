# Diff review

What an assistant changed, file by file, to keep or to take back.

```sh
cargo incular add kokonutui/diff_review
```

- Works with incular 0.1.6
- Also adds: button, icon, marks, motion, pressable, theme, toolui/code_diff

## Usage

```rust
use crate::ui::kokonutui::diff_review::{Decisions, DiffReview, FileEdit};
use incular::prelude::*;

fn files() -> [FileEdit; 3] {
    [
        FileEdit::created(
            "src/postcode.rs",
            "/// Whether `text` looks like one.\npub fn is_postcode(text: &str) -> bool {\n    (5..=8).contains(&text.trim().len())\n}",
        ),
        FileEdit::new(
            "src/checkout/form.rs",
            18,
            "fn check(form: &Form) -> Result {\n    if form.postcode.is_empty() {\n        return Err(\"Required\");\n    }\n    Ok(())",
            "fn check(form: &Form) -> Result {\n    if !is_postcode(&form.postcode) {\n        return Err(\"Not a postcode\");\n    }\n    Ok(())",
        ),
        FileEdit::new(
            "src/checkout/tests.rs",
            31,
            "    assert_eq!(error(\"\"), \"Required\");",
            "    assert_eq!(error(\"\"), \"Not a postcode\");\n    assert!(accepts(\"SW1A 1AA\"));",
        ),
    ]
}

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(Decisions::new()),
        |decisions, _| {
            let review = DiffReview::new(files(), decisions.clone());
            SizedBox::new().width(480.0).child(review).into()
        },
    )
}
```

## Examples

### While it is written

```rust
use crate::ui::kokonutui::diff_review::{Decisions, DiffReview, FileEdit};
use incular::prelude::*;

fn files() -> [FileEdit; 3] {
    [
        FileEdit::created(
            "src/postcode.rs",
            "/// Whether `text` looks like one.\npub fn is_postcode(text: &str) -> bool {\n    (5..=8).contains(&text.trim().len())\n}",
        ),
        FileEdit::new(
            "src/checkout/form.rs",
            18,
            "fn check(form: &Form) -> Result {\n    if form.postcode.is_empty() {\n        return Err(\"Required\");\n    }\n    Ok(())",
            "fn check(form: &Form) -> Result {\n    if !is_postcode(&form.postcode) {\n        return Err(\"Not a postcode\");\n    }\n    Ok(())",
        ),
        FileEdit::new(
            "src/checkout/tests.rs",
            31,
            "    assert_eq!(error(\"\"), \"Required\");",
            "    assert_eq!(error(\"\"), \"Not a postcode\");\n    assert!(accepts(\"SW1A 1AA\"));",
        ),
    ]
}

pub fn writing() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(Decisions::new()),
        |decisions, _| {
            let written = files().into_iter().take(2);
            let review = DiffReview::new(written, decisions.clone()).writing(true);
            SizedBox::new().width(480.0).child(review).into()
        },
    )
}
```

## ui/kokonutui/diff_review.rs

```rust
//! What an assistant changed, file by file, to keep or to take back.

use super::super::{
    button::{Button, ButtonSize, ButtonVariant},
    icon::{Glyph, icon},
    marks::{Mark, mark},
    motion::glide,
    pressable::Pressable,
    theme::{Theme, mix},
    toolui::code_diff::{Change, compare, ink, row},
};
use incular::{
    prelude::*,
    widgets::{AnimatedSize, ExcludeSemantics, KeyedSubtree, ValueKey},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    f32::consts::PI,
    rc::Rc,
    time::Duration,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Decision {
    Kept,
    TakenBack,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FileEdit {
    path: String,
    start: usize,
    lines: Vec<(Change, String)>,
    created: bool,
}

impl FileEdit {
    /// `old` and `new` are the part of the file that changed, which starts at
    /// the line `start`.
    #[must_use]
    pub fn new(path: impl Into<String>, start: usize, old: &str, new: &str) -> Self {
        let lines = compare(old, new).into_iter();
        Self {
            path: path.into(),
            start,
            lines: lines.map(|(change, line)| (change, line.into())).collect(),
            created: false,
        }
    }

    /// A file that was not there before.
    #[must_use]
    pub fn created(path: impl Into<String>, text: &str) -> Self {
        Self {
            created: true,
            ..Self::new(path, 1, "", text)
        }
    }

    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }

    /// How many lines came and went.
    #[must_use]
    pub fn counts(&self) -> (usize, usize) {
        let count = |change| self.lines.iter().filter(|line| line.0 == change).count();
        (count(Change::Added), count(Change::Removed))
    }
}

/// What was decided, by the path of the file. The others are still open.
pub type Decisions = BTreeMap<String, Decision>;

/// The decisions are a signal you own.
#[derive(Clone)]
pub struct DiffReview {
    files: Rc<[FileEdit]>,
    decisions: Signal<Decisions>,
    writing: bool,
}

type Opened = Signal<BTreeSet<String>>;

impl DiffReview {
    #[must_use]
    pub fn new(files: impl IntoIterator<Item = FileEdit>, decisions: Signal<Decisions>) -> Self {
        Self {
            files: files.into_iter().collect(),
            decisions,
            writing: false,
        }
    }

    /// While the last file is still being written, it is open and nothing can
    /// be decided about it.
    #[must_use]
    pub const fn writing(mut self, writing: bool) -> Self {
        self.writing = writing;
        self
    }

    fn all(&self, decision: Decision) -> impl Fn() + 'static {
        let (files, decisions) = (self.files.clone(), self.decisions.clone());
        move || {
            decisions.update(|decisions| {
                for file in files.iter() {
                    decisions.entry(file.path.clone()).or_insert(decision);
                }
            });
        }
    }

    fn top(&self, theme: &Theme) -> Widget {
        let decisions = self.decisions.get();
        let count = self.files.len();
        let decided = |file: &&FileEdit| decisions.contains_key(&file.path);
        let done = count > 0 && self.files.iter().filter(decided).count() == count;
        let title = if self.writing {
            "Editing files".to_owned()
        } else if done {
            let kept = |file: &&FileEdit| decisions.get(&file.path) == Some(&Decision::Kept);
            format!("{} of {count} kept", self.files.iter().filter(kept).count())
        } else if count == 1 {
            "1 file changed".to_owned()
        } else {
            format!("{count} files changed")
        };
        let title = Text::new(title).style(Theme::label(theme.foreground));
        let title = Semantics::new(title)
            .role(SemanticRole::Status)
            .live_region(true);
        let sums = self.files.iter().map(FileEdit::counts);
        let sums = sums.fold((0, 0), |all, one| (all.0 + one.0, all.1 + one.1));
        let left = Wrap::new([title.into(), counts(sums, theme)])
            .spacing(8.0)
            .cross_axis_alignment(WrapCrossAlignment::Center);
        let mut parts = vec![Widget::from(Expanded::new(left))];
        if !self.writing && !done {
            let button = |label: &str, variant, decision| {
                Button::new(label)
                    .size(ButtonSize::Small)
                    .variant(variant)
                    .on_press(self.all(decision))
                    .into()
            };
            parts.push(button(
                "Reject all",
                ButtonVariant::Ghost,
                Decision::TakenBack,
            ));
            parts.push(button("Accept all", ButtonVariant::Primary, Decision::Kept));
        }
        Container::new()
            .height(44.0)
            .padding(EdgeInsets::only(10.0, 0.0, 4.0, 4.0))
            .child(Row::new(parts).spacing(4.0))
            .into()
    }

    fn file(&self, index: usize, file: &FileEdit, opened: &Opened, theme: &Theme) -> Widget {
        let decision = self.decisions.get().get(&file.path).copied();
        let writing = self.writing && index + 1 == self.files.len();
        let open = decision.is_none() && (writing || opened.get().contains(&file.path));
        let mut line = vec![Expanded::new(name(file, decision, writing, open, opened)).into()];
        if let Some(decision) = decision {
            line.extend(self.decided(file, decision, theme));
        } else {
            line.push(ExcludeSemantics::new(counts(file.counts(), theme)).into());
            if !writing {
                line.extend(self.choices(file));
            }
        }
        let line = Container::new()
            .height(40.0)
            .padding(EdgeInsets::only(4.0, 0.0, 6.0, 0.0))
            .child(Row::new(line).spacing(4.0));
        let mut parts = Vec::new();
        if index > 0 {
            parts.push(Container::new().height(1.0).color(theme.border).into());
        }
        parts.push(Widget::from(line));
        if open {
            parts.push(change(file, theme));
        }
        let parts = Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        let parts =
            AnimatedSize::new(Duration::from_millis(250), parts).alignment(Alignment::TOP_CENTER);
        KeyedSubtree::new(ValueKey::new(file.path.clone()), parts).into()
    }

    fn choices(&self, file: &FileEdit) -> [Widget; 2] {
        let button = |verb: &str, glyph, decision| {
            let (path, decisions) = (file.path.clone(), self.decisions.clone());
            Button::icon(format!("{verb} {path}"), move |color| {
                icon(glyph, 14.0, color)
            })
            .variant(ButtonVariant::Ghost)
            .on_press(move || {
                decisions.update(|decisions| {
                    decisions.insert(path.clone(), decision);
                });
            })
            .into()
        };
        [
            button("Reject", Glyph::Close, Decision::TakenBack),
            button("Accept", Glyph::Check, Decision::Kept),
        ]
    }

    fn decided(&self, file: &FileEdit, decision: Decision, theme: &Theme) -> [Widget; 2] {
        let (word, color) = match decision {
            Decision::Kept => ("Accepted", ink(theme, Change::Added)),
            Decision::TakenBack => ("Reverted", theme.muted_foreground),
        };
        let word = Text::new(word).style(Theme::small(color));
        let (path, decisions) = (file.path.clone(), self.decisions.clone());
        let undo = Button::icon(format!("Undo for {path}"), |color| {
            mark(Mark::Retry, 14.0, color)
        })
        .variant(ButtonVariant::Ghost)
        .on_press(move || {
            decisions.update(|decisions| {
                decisions.remove(&path);
            });
        });
        [word.into(), undo.into()]
    }

    fn build(&self, opened: &Opened, theme: &Theme) -> Widget {
        let mut rows: Vec<Widget> = Vec::new();
        if self.files.is_empty() {
            let text = Text::new("Waiting for edits…").style(Theme::text(theme.muted_foreground));
            rows.push(Padding::new(EdgeInsets::all(12.0), text).into());
        }
        let files = self.files.iter().enumerate();
        rows.extend(files.map(|(index, file)| self.file(index, file, opened, theme)));
        let rows = Column::new(rows)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        let rows = Container::new()
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(12.0)),
            )
            .child(rows);
        let all = Column::new([self.top(theme), rows.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        let all = Container::new()
            .padding(EdgeInsets::all(6.0))
            .decoration(
                BoxDecoration::new()
                    .color(mix(theme.background, theme.foreground, 5))
                    .border_radius(BorderRadius::circular(16.0)),
            )
            .child(all);
        Semantics::new(all)
            .role(SemanticRole::Group)
            .label("Changes to review")
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }
}

/// The name of the file, which opens and closes its lines.
fn name(
    file: &FileEdit,
    decision: Option<Decision>,
    writing: bool,
    open: bool,
    opened: &Opened,
) -> Pressable {
    let (own, opened) = (file.clone(), opened.clone());
    let (added, removed) = file.counts();
    let label = format!("{}, lines added: {added}, removed: {removed}", file.path);
    let path = file.path.clone();
    Pressable::new(label, move |theme, state| {
        let quiet = theme.muted_foreground;
        let (folder, name) = own
            .path
            .rfind('/')
            .map_or(("", own.path.as_str()), |at| own.path.split_at(at + 1));
        let back = decision == Some(Decision::TakenBack);
        let style = |color| {
            let style = Theme::mono(Theme::text(color)).font_size(13.0);
            if back {
                style.decoration(TextDecoration::LINE_THROUGH)
            } else {
                style
            }
        };
        let name = Text::new(name)
            .style(style(if back { quiet } else { theme.foreground }))
            .max_lines(Some(1))
            .overflow(TextOverflow::Ellipsis);
        let folder = Text::new(folder)
            .style(style(quiet))
            .max_lines(Some(1))
            .overflow(TextOverflow::Ellipsis);
        let turn = if open { PI / 2.0 } else { 0.0 };
        let color = if decision.is_some() {
            Color::TRANSPARENT
        } else {
            quiet
        };
        let arrow = glide(turn, turn, Duration::from_millis(200), move |turn: f32| {
            Transform::rotation(turn, icon(Glyph::ChevronRight, 14.0, color)).into()
        });
        let names = Row::new([Flexible::new(folder).into(), Widget::from(name)])
            .main_axis_size(MainAxisSize::Min);
        let mut parts = vec![arrow, Flexible::new(names).into()];
        if own.created && !back {
            let color = ink(theme, Change::Added);
            let new = Text::new("new").style(Theme::small(color).font_size(10.0));
            let new = Container::new()
                .padding(EdgeInsets::symmetric(6.0, 1.0))
                .decoration(
                    BoxDecoration::new()
                        .color(mix(theme.card, color, 12))
                        .border_radius(BorderRadius::circular(8.0)),
                )
                .child(new);
            parts.push(new.into());
        }
        let fill = if state.hovered && decision.is_none() {
            theme.accent
        } else {
            Color::TRANSPARENT
        };
        Container::new()
            .height(30.0)
            .padding(EdgeInsets::symmetric(6.0, 0.0))
            .decoration(
                BoxDecoration::new()
                    .color(fill)
                    .border_radius(BorderRadius::circular(6.0)),
            )
            .child(Row::new(parts).spacing(8.0))
            .into()
    })
    .radius(6.0)
    .enabled(decision.is_none() && !writing)
    .semantics(move |own| own.expanded(open))
    .on_press(move || {
        opened.update(|opened| {
            if !opened.remove(&path) {
                opened.insert(path.clone());
            }
        });
    })
}

fn counts((added, removed): (usize, usize), theme: &Theme) -> Widget {
    let part = |text: String, change| {
        let style = Theme::mono(Theme::small(ink(theme, change))).font_size(11.0);
        Text::new(text).style(style)
    };
    let parts = [
        part(format!("+{added}"), Change::Added),
        part(format!("−{removed}"), Change::Removed),
    ];
    Row::new(parts)
        .main_axis_size(MainAxisSize::Min)
        .spacing(6.0)
        .into()
}

/// The lines of `file`.
fn change(file: &FileEdit, theme: &Theme) -> Widget {
    let (mut before, mut after) = (file.start, file.start);
    let rows = file.lines.iter().map(|(change, line)| {
        let number = if *change == Change::Removed {
            before
        } else {
            after
        };
        before += usize::from(*change != Change::Added);
        after += usize::from(*change != Change::Removed);
        row(theme, *change, number, line)
    });
    let lines = Column::new(rows)
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch);
    let spoken = file.lines.iter().map(|(change, line)| match change {
        Change::Kept => line.clone(),
        Change::Added => format!("added: {line}"),
        Change::Removed => format!("removed: {line}"),
    });
    let spoken: Vec<String> = spoken.collect();
    let lines = Container::new()
        .padding(EdgeInsets::symmetric(0.0, 4.0))
        .decoration(
            BoxDecoration::new()
                .color(mix(theme.card, theme.foreground, 3))
                .border(Border::new(1.0, theme.border))
                .border_radius(BorderRadius::circular(8.0)),
        )
        .child(ExcludeSemantics::new(lines));
    let lines = Semantics::new(lines)
        .role(SemanticRole::Group)
        .label(format!("Changes in {}", file.path))
        .value(spoken.join("\n"));
    Padding::new(EdgeInsets::only(8.0, 0.0, 8.0, 8.0), lines).into()
}

impl From<DiffReview> for Widget {
    fn from(value: DiffReview) -> Self {
        Self::with_mounted_value(
            || Signal::new(BTreeSet::new()),
            move |opened, context| value.build(opened, &Theme::of(context)),
        )
    }
}

// Adapted from Kokonut UI, <https://github.com/kokonut-labs/kokonutui>, under the MIT License:
//
// Copyright (c) 2025 kokonutUI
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
