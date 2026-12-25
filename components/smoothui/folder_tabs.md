# Folder tabs

Tabs of a card index: the chosen one is of one piece with its page.

```sh
cargo incular add smoothui/folder_tabs
```

- Works with incular 0.1.6
- Also adds: drawing, letters, motion, pressable, roving, roving_group, theme

## Usage

```rust
use crate::ui::{smoothui::folder_tabs::FolderTabs, theme::Theme};
use incular::prelude::*;

fn page(title: &'static str, words: &'static str) -> Widget {
    Builder::new(move |context| {
        let theme = Theme::of(context);
        Column::new([
            Text::new(title).style(Theme::title(theme.foreground)),
            Text::new(words).style(Theme::text(theme.muted_foreground)),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(6.0)
        .into()
    })
    .into()
}

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(1),
        |chosen, _| {
            FolderTabs::new("Trip", chosen.clone())
                .page("Flights", || {
                    page("Oslo to Porto", "TP 751, on 4 June at 07:35.")
                })
                .page("Hotel", || {
                    page("Casa do Rio", "Three nights, with breakfast.")
                })
                .page("Notes", || {
                    page("Do not forget", "The charger and the red scarf.")
                })
                .into()
        },
    )
}
```

## ui/smoothui/folder_tabs.rs

```rust
//! Tabs of a card index: the chosen one is of one piece with its page.

use super::super::{
    drawing::{behind, stroke},
    letters::position,
    motion::glide,
    pressable::Pressable,
    roving::Direction,
    roving_group::{Choice, RovingGroup},
    theme::Theme,
};
use incular::{prelude::*, rendering::FillRule};
use std::{rc::Rc, sync::Arc, time::Duration};

type Page = Rc<dyn Fn() -> Widget>;

/// `chosen` counts from 0.
#[derive(Clone)]
pub struct FolderTabs {
    label: String,
    chosen: Signal<usize>,
    pages: Vec<(String, Page)>,
}

const TAB: f32 = 38.0;
/// The bend beside the foot of a tab.
const BEND: f32 = 10.0;

impl FolderTabs {
    /// `label` says what the tabs are about, for assistive technology.
    #[must_use]
    pub fn new(label: impl Into<String>, chosen: Signal<usize>) -> Self {
        Self {
            label: label.into(),
            chosen,
            pages: Vec::new(),
        }
    }

    #[must_use]
    pub fn page(mut self, name: impl Into<String>, page: impl Fn() -> Widget + 'static) -> Self {
        self.pages.push((name.into(), Rc::new(page)));
        self
    }

    fn bar(&self, chosen: usize) -> Widget {
        let choices = self.pages.iter().enumerate().map(|(index, (name, _))| {
            let (name, choose) = (name.clone(), self.chosen.clone());
            let control = move |on: bool| {
                let shown = name.clone();
                Pressable::new(name.clone(), move |theme, state| {
                    let color = if on || state.hovered {
                        theme.foreground
                    } else {
                        theme.muted_foreground
                    };
                    let name = Text::new(shown.clone())
                        .style(Theme::label(color))
                        .max_lines(Some(1));
                    SizedBox::new().height(TAB).child(Center::new(name)).into()
                })
                .radius(10.0)
                .semantics(move |semantics| semantics.role(SemanticRole::Tab).selected(on))
            };
            Choice {
                enabled: true,
                control: Rc::new(control),
                on_select: Rc::new(move || {
                    choose.set(index);
                }),
            }
        });
        let bar = RovingGroup::new(Direction::Horizontal, choices, Some(chosen), |tabs| {
            Row::new(tabs.into_iter().map(Expanded::new)).into()
        });
        Semantics::new(Widget::from(bar))
            .role(SemanticRole::TabList)
            .label(self.label.clone())
            .explicit_child_nodes(true)
            .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let count = self.pages.len();
        let chosen = self.chosen.get().min(count.saturating_sub(1));
        let page = self.pages.get(chosen).map(|(_, page)| page());
        let page = page.unwrap_or_else(|| SizedBox::shrink().into());
        let page = Padding::new(EdgeInsets::all(20.0), page);
        let all = Column::new([self.bar(chosen), page.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        let all = Widget::from(all);
        let (fill, line) = (theme.card, theme.input);
        let place = position(chosen);
        glide(place, place, Duration::from_millis(280), move |place| {
            let folder = Folder {
                place,
                count: position(count).max(1.0),
                fill,
                line,
            };
            behind(all.clone(), folder, draw)
        })
    }
}

#[derive(PartialEq)]
struct Folder {
    place: f32,
    count: f32,
    fill: Color,
    line: Color,
}

fn draw(folder: &Folder, canvas: &mut Canvas, size: Size) {
    const ROUND: f32 = 10.0;
    let wide = size.width / folder.count;
    let (left, right) = (folder.place * wide, (folder.place + 1.0) * wide);
    let (end, low) = (size.width - 0.5, size.height - 0.5);
    let at = Offset::new;
    let mut path = Path::builder();
    path.move_to(at(left + ROUND, 0.5));
    path.line_to(at(right - ROUND, 0.5));
    path.quadratic_to(at(right - 0.5, 0.5), at(right - 0.5, ROUND));
    // Beside the last tab the page has no corner of its own.
    let bend = BEND.min(((end - right) / 2.0).max(0.0));
    path.line_to(at(right - 0.5, TAB - bend));
    path.quadratic_to(at(right - 0.5, TAB), at(right + bend, TAB));
    path.line_to(at((end - bend).max(right), TAB));
    path.quadratic_to(at(end, TAB), at(end, TAB + bend));
    path.line_to(at(end, low - ROUND));
    path.quadratic_to(at(end, low), at(end - ROUND, low));
    path.line_to(at(ROUND, low));
    path.quadratic_to(at(0.5, low), at(0.5, low - ROUND));
    let bend = BEND.min((left / 2.0).max(0.0));
    path.line_to(at(0.5, TAB + bend));
    path.quadratic_to(at(0.5, TAB), at(bend.min(left), TAB));
    path.line_to(at((left - bend).max(0.5), TAB));
    path.quadratic_to(at(left + 0.5, TAB), at(left + 0.5, TAB - bend));
    path.line_to(at(left + 0.5, ROUND));
    path.quadratic_to(at(left + 0.5, 0.5), at(left + ROUND, 0.5));
    path.close();
    let path = Arc::new(path.build());
    let fill = Paint::new().color(folder.fill);
    canvas.draw_path(path.clone(), &fill, FillRule::NonZero);
    canvas.draw_path(path, &stroke(folder.line, 1.0), FillRule::NonZero);
}

impl From<FolderTabs> for Widget {
    fn from(value: FolderTabs) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
