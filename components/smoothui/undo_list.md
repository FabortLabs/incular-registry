# Undo list

A list whose rows can be deleted, and brought back for a few seconds.

```sh
cargo incular add smoothui/undo_list
```

- Works with incular 0.1.6
- Also adds: countdown, marks, motion, pressable, theme

## Usage

```rust
use crate::ui::smoothui::undo_list::{Entry, UndoList};
use incular::prelude::*;

pub fn preview() -> Widget {
    let entries = Signal::new(vec![
        Entry::new(1, "Harbour plan.pdf", "2.4 MB, today"),
        Entry::new(2, "Tide table.csv", "18 kB, yesterday"),
        Entry::new(3, "Crew photo.jpg", "5.1 MB, last week"),
    ]);
    let list = UndoList::new("Recent files", entries, |_| {});
    SizedBox::new().width(360.0).child(list).into()
}
```

## ui/smoothui/undo_list.rs

```rust
//! A list whose rows can be deleted, and brought back for a few seconds.

use super::super::{
    countdown::pause,
    marks::{Mark, mark},
    motion::glide,
    pressable::Pressable,
    theme::Theme,
};
use incular::{
    prelude::*,
    widgets::{ClipRect, ExcludeSemantics, KeyedSubtree, ValueKey},
};
use std::{rc::Rc, time::Duration};

const HEIGHT: f32 = 52.0;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Entry {
    /// Differs from that of all others.
    pub id: u64,
    pub name: String,
    pub about: String,
}

impl Entry {
    #[must_use]
    pub fn new(id: u64, name: impl Into<String>, about: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
            about: about.into(),
        }
    }
}

/// The entries are a signal you own. One leaves it when it can no longer be
/// brought back. The list is as wide as its parent.
#[derive(Clone)]
pub struct UndoList {
    title: String,
    entries: Signal<Vec<Entry>>,
    wait: Duration,
    on_delete: Rc<dyn Fn(Entry)>,
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Stage {
    /// It can still come back.
    Waiting,
    /// The gap closes.
    Leaving,
}

type Stages = Signal<Vec<(u64, Stage)>>;

impl UndoList {
    /// `on_delete` is told of each entry that is gone for good.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        entries: Signal<Vec<Entry>>,
        on_delete: impl Fn(Entry) + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            entries,
            wait: Duration::from_millis(3_800),
            on_delete: Rc::new(on_delete),
        }
    }

    /// How long there is to bring an entry back. Defaults to 3.8 seconds.
    #[must_use]
    pub const fn wait(mut self, wait: Duration) -> Self {
        self.wait = wait;
        self
    }

    fn row(&self, stages: &Stages, entry: &Entry, theme: &Theme) -> Widget {
        let id = entry.id;
        let stage = stages.get();
        let stage = stage.iter().find(|one| one.0 == id).map(|one| one.1);
        let plain = plain(stages, entry, stage.is_none(), theme);
        let row: Widget = match stage {
            None => plain,
            Some(stage) => {
                let over = over(stages, entry, theme);
                let row = Stack::new([plain, Positioned::fill(over).into()]);
                self.staying(stages, entry.clone(), stage, row.into())
            }
        };
        let share = if stage == Some(Stage::Leaving) {
            0.0
        } else {
            1.0
        };
        let row = glide(
            share,
            share,
            Duration::from_millis(200),
            move |share: f32| {
                let row = SizedBox::new().height(HEIGHT).child(row.clone());
                let row = Align::new(Alignment::TOP_CENTER, row).height_factor(share);
                Opacity::new(share, ClipRect::new(row)).into()
            },
        );
        KeyedSubtree::new(ValueKey::new(id), row).into()
    }

    /// Goes on to the next stage in time.
    fn staying(&self, stages: &Stages, entry: Entry, stage: Stage, row: Widget) -> Widget {
        let (stages, entries, gone) =
            (stages.clone(), self.entries.clone(), self.on_delete.clone());
        let (time, key) = match stage {
            Stage::Waiting => (self.wait, 0),
            Stage::Leaving => (Duration::from_millis(220), 1),
        };
        let row = pause(time, row, move || {
            let id = entry.id;
            if stage == Stage::Waiting {
                stages.update(|stages| {
                    for one in stages.iter_mut().filter(|one| one.0 == id) {
                        one.1 = Stage::Leaving;
                    }
                });
            } else {
                stages.update(|stages| stages.retain(|one| one.0 != id));
                entries.update(|entries| entries.retain(|one| one.id != id));
                gone(entry.clone());
            }
        });
        KeyedSubtree::new(ValueKey::new(key), row).into()
    }

    fn build(&self, stages: &Stages, theme: &Theme) -> Widget {
        let entries = self.entries.get();
        let count = Text::new(entries.len().to_string()).style(Theme::text(theme.muted_foreground));
        let title = Text::new(self.title.clone())
            .style(Theme::label(theme.card_foreground).font_weight(FontWeight::W600));
        let head = Row::new([title, count]).spacing(8.0);
        let head = Padding::new(EdgeInsets::only(8.0, 4.0, 8.0, 8.0), head);
        let rows = entries.iter().map(|entry| self.row(stages, entry, theme));
        let mut parts = vec![Widget::from(head)];
        parts.extend(rows);
        let list = Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        let list = Container::new()
            .padding(EdgeInsets::all(12.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius * 1.5)),
            )
            .child(list);
        Semantics::new(list)
            .role(SemanticRole::Group)
            .label(self.title.clone())
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }
}

fn plain(stages: &Stages, entry: &Entry, there: bool, theme: &Theme) -> Widget {
    let line = |text: &str, style| {
        Text::new(text)
            .style(style)
            .max_lines(Some(1))
            .overflow(TextOverflow::Ellipsis)
    };
    let first: String = entry.name.chars().take(1).collect();
    let tile = Container::new()
        .width(32.0)
        .height(32.0)
        .alignment(Alignment::CENTER)
        .decoration(
            BoxDecoration::new()
                .color(theme.muted)
                .border_radius(BorderRadius::circular(8.0)),
        )
        .child(Text::new(first).style(Theme::label(theme.muted_foreground)));
    let texts = Column::new([
        line(&entry.name, Theme::label(theme.card_foreground)),
        line(&entry.about, Theme::small(theme.muted_foreground)),
    ])
    .main_axis_size(MainAxisSize::Min)
    .cross_axis_alignment(CrossAxisAlignment::Start);
    let (id, stages) = (entry.id, stages.clone());
    let delete = Pressable::new(format!("Delete {}", entry.name), |theme, state| {
        let color = if state.hovered {
            theme.destructive
        } else {
            theme.muted_foreground
        };
        Container::new()
            .width(36.0)
            .height(36.0)
            .alignment(Alignment::CENTER)
            .child(mark(Mark::Trash, 16.0, color))
            .into()
    })
    .radius(8.0)
    .enabled(there)
    .on_press(move || stages.update(|stages| stages.push((id, Stage::Waiting))));
    let row = Row::new([
        Widget::from(tile),
        Expanded::new(texts).into(),
        delete.into(),
    ])
    .spacing(10.0);
    let row = Padding::new(EdgeInsets::symmetric(8.0, 4.0), row);
    if there {
        row.into()
    } else {
        Opacity::new(0.1, ExcludeSemantics::new(row)).into()
    }
}

/// What lies over a row that was just deleted, growing out of its button.
fn over(stages: &Stages, entry: &Entry, theme: &Theme) -> Widget {
    let (id, stages) = (entry.id, stages.clone());
    let say = Text::new(format!("{} deleted", entry.name))
        .style(Theme::small(theme.popover_foreground))
        .max_lines(Some(1))
        .overflow(TextOverflow::Ellipsis);
    let say = Semantics::new(say).live_region(true);
    let undo = Pressable::new(format!("Bring back {}", entry.name), |theme, state| {
        let back = if state.hovered {
            theme.accent
        } else {
            theme.secondary
        };
        Container::new()
            .height(32.0)
            .padding(EdgeInsets::symmetric(12.0, 0.0))
            .decoration(
                BoxDecoration::new()
                    .color(back)
                    .border_radius(BorderRadius::circular(8.0)),
            )
            .child(
                Center::new(Text::new("Undo").style(Theme::label(theme.secondary_foreground)))
                    .width_factor(1.0),
            )
            .into()
    })
    .radius(8.0)
    .on_press(move || stages.update(|stages| stages.retain(|one| one.0 != id)));
    let row = Row::new([Widget::from(Expanded::new(say)), undo.into()]).spacing(8.0);
    let row = Widget::from(Padding::new(EdgeInsets::only(14.0, 0.0, 8.0, 0.0), row));
    let (color, edge) = (theme.popover, theme.border);
    glide(0.1, 1.0, Duration::from_millis(320), move |share: f32| {
        let back = Container::new().height(HEIGHT).decoration(
            BoxDecoration::new()
                .color(color)
                .border(Border::new(1.0, edge))
                .border_radius(BorderRadius::circular(12.0)),
        );
        let back = FractionallySizedBox::new(back)
            .alignment(Alignment::CENTER_RIGHT)
            .width_factor(share);
        Stack::new([
            Widget::from(Positioned::fill(back)),
            Positioned::fill(Opacity::new(share * share, row.clone())).into(),
        ])
        .into()
    })
}

impl From<UndoList> for Widget {
    fn from(value: UndoList) -> Self {
        Self::with_mounted_value(
            || Signal::new(Vec::new()),
            move |stages, context| value.build(stages, &Theme::of(context)),
        )
    }
}

// Adapted from SmoothUI, <https://github.com/educlopez/smoothui>, under the MIT License:
//
// Copyright (c) 2024 Eduardo Calvo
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
