# Scroll spy

A page in sections beside links that follow it.

```sh
cargo incular add diceui/scroll_spy
```

- Works with incular 0.1.6
- Also adds: letters, motion, pressable, scroll_area, theme

## Usage

```rust
use crate::ui::{
    diceui::scroll_spy::{ScrollSpy, SpySection},
    theme::Theme,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let section = |title: &'static str, height: f32| {
        let content = Builder::new(move |context| {
            let theme = Theme::of(context);
            let text = "What this part of the page says stands here. Scroll on and the link \
                        beside it changes.";
            let parts = [
                Text::new(title).style(Theme::title(theme.foreground)),
                Text::new(text).style(Theme::text(theme.muted_foreground)),
            ];
            Column::new(parts)
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .spacing(8.0)
                .into()
        });
        SpySection::new(title, height, content)
    };
    let sections = [
        section("Introduction", 180.0),
        section("Set up", 220.0),
        section("First steps", 260.0),
        section("Questions", 160.0),
    ];
    SizedBox::new()
        .width(440.0)
        .height(260.0)
        .child(ScrollSpy::new(sections))
        .into()
}
```

## ui/diceui/scroll_spy.rs

```rust
//! A page in sections beside links that follow it.

use super::super::{
    letters::position, motion::glide, pressable::Pressable, scroll_area::ScrollArea, theme::Theme,
};
use incular::prelude::*;
use std::{rc::Rc, time::Duration};

/// One part of the page.
#[derive(Clone)]
pub struct SpySection {
    title: String,
    height: f32,
    content: Widget,
}

impl SpySection {
    /// `height` is that of the section in the page.
    #[must_use]
    pub fn new(title: impl Into<String>, height: f32, content: impl Into<Widget>) -> Self {
        Self {
            title: title.into(),
            height,
            content: content.into(),
        }
    }
}

/// Pressing a link scrolls to its section. Its parent must bound its height.
#[derive(Clone)]
pub struct ScrollSpy {
    sections: Rc<[SpySection]>,
    links: f32,
}

/// The height of a link.
const LINK: f32 = 32.0;

impl ScrollSpy {
    #[must_use]
    pub fn new(sections: impl IntoIterator<Item = SpySection>) -> Self {
        Self {
            sections: sections.into_iter().collect(),
            links: 140.0,
        }
    }

    /// The width of the links.
    #[must_use]
    pub fn links(mut self, width: f32) -> Self {
        self.links = width;
        self
    }

    /// Where each section starts.
    fn starts(&self) -> Vec<f32> {
        let sections = self.sections.iter();
        let starts = sections.scan(0.0, |end, section| {
            let start = *end;
            *end += section.height;
            Some(start)
        });
        starts.collect()
    }

    /// The section being read.
    fn read(&self, scroll: &ScrollController) -> usize {
        // At the end it is the last, however short it is.
        if scroll.max_offset() > 0.0 && scroll.offset() >= scroll.max_offset() - 1.0 {
            return self.sections.len().saturating_sub(1);
        }
        // A little of the section above can still be there.
        let line = scroll.viewport_extent().mul_add(0.2, scroll.offset());
        let starts = self.starts();
        starts.iter().rposition(|start| *start <= line).unwrap_or(0)
    }

    fn column(&self, scroll: &ScrollController, theme: &Theme) -> Widget {
        let read = self.read(scroll);
        let links = self.sections.iter().zip(self.starts()).enumerate();
        let links = links.map(|(index, (section, start))| {
            let (scroll, title) = (scroll.clone(), section.title.clone());
            let active = index == read;
            let link = Pressable::new(section.title.clone(), move |theme, state| {
                let color = if active || state.hovered {
                    theme.foreground
                } else {
                    theme.muted_foreground
                };
                Container::new()
                    .height(LINK)
                    .padding(EdgeInsets::symmetric(14.0, 0.0))
                    .alignment(Alignment::CENTER_LEFT)
                    .child(
                        Text::new(title.clone())
                            .style(Theme::label(color))
                            .max_lines(Some(1))
                            .overflow(TextOverflow::Ellipsis),
                    )
                    .into()
            });
            link.semantics(move |semantics| semantics.role(SemanticRole::Link).selected(active))
                .on_press(move || {
                    let to = start.min(scroll.max_offset());
                    scroll.animate_to(to, Duration::from_millis(300), Curve::EaseInOut);
                })
        });
        let links = Column::new(links.collect::<Vec<Pressable>>())
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        let (top, theme) = (position(read) * LINK, *theme);
        let line = glide(top, top, Duration::from_millis(200), move |top| {
            let bar = |color: Color| Container::new().width(2.0).color(color);
            Stack::new([
                Positioned::new(bar(theme.border))
                    .left(0.0)
                    .top(0.0)
                    .bottom(0.0),
                Positioned::new(bar(theme.primary))
                    .left(0.0)
                    .top(top)
                    .height(LINK),
            ])
            .into()
        });
        let links = Stack::new([
            links.into(),
            Widget::from(Positioned::fill(IgnorePointer::new(line))),
        ]);
        Semantics::new(SizedBox::new().width(self.links).child(links))
            .role(SemanticRole::Navigation)
            .label("Sections")
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }
}

impl From<ScrollSpy> for Widget {
    fn from(value: ScrollSpy) -> Self {
        Self::with_mounted_value(ScrollController::new, move |scroll, context| {
            let theme = Theme::of(context);
            let sections = value.sections.iter().map(|section| {
                SizedBox::new()
                    .height(section.height)
                    .child(section.content.clone())
            });
            let page = Column::new(sections.collect::<Vec<SizedBox>>())
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch);
            let page = ScrollArea::new(page).controller(scroll.clone());
            Row::new([value.column(scroll, &theme), Expanded::new(page).into()])
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .spacing(16.0)
                .into()
        })
    }
}

// Adapted from Dice UI, <https://github.com/sadmann7/diceui>, under the MIT License:
//
// Copyright (c) 2024 Sadman Sakib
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
