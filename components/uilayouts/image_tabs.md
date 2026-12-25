# Image tabs

Questions with their answers and a picture for each beside them.

```sh
cargo incular add uilayouts/image_tabs
```

- Works with incular 0.1.6
- Also adds: icon, motion, pressable, separator, theme

## Usage

```rust
use crate::ui::{theme::hex, uilayouts::image_tabs::{ImageTab, ImageTabs}};
use incular::prelude::*;

pub fn preview() -> Widget {
    // Your pictures go here.
    let picture = |color| Container::new().color(color);
    ImageTabs::new(
        Signal::new(0),
        [
            ImageTab::new(
                "Where are you?",
                "At the end of the pier, in the blue house.",
                picture(hex(0x4d_7c_a8)),
            ),
            ImageTab::new(
                "Is there a garden?",
                "Behind the house, and you may pick the pears.",
                picture(hex(0x4a_7a_55)),
            ),
            ImageTab::new(
                "Can I stay late?",
                "Until the last ferry leaves, at ten.",
                picture(hex(0x5b_4b_8a)),
            ),
        ],
    )
    .into()
}
```

## ui/uilayouts/image_tabs.rs

```rust
//! Questions with their answers and a picture for each beside them.

use super::super::{
    icon::{Glyph, icon},
    motion::glide,
    pressable::Pressable,
    separator::Separator,
    theme::Theme,
};
use incular::{prelude::*, widgets::AnimatedSize};
use std::{rc::Rc, time::Duration};

#[derive(Clone)]
pub struct ImageTab {
    title: String,
    text: String,
    picture: Widget,
}

impl ImageTab {
    /// `picture` fills its place, so it should crop itself.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        text: impl Into<String>,
        picture: impl Into<Widget>,
    ) -> Self {
        Self {
            title: title.into(),
            text: text.into(),
            picture: picture.into(),
        }
    }
}

/// Which one is open is a signal you own. It is as wide as its parent.
#[derive(Clone)]
pub struct ImageTabs {
    selected: Signal<usize>,
    tabs: Rc<[ImageTab]>,
    height: f32,
}

impl ImageTabs {
    #[must_use]
    pub fn new(selected: Signal<usize>, tabs: impl IntoIterator<Item = ImageTab>) -> Self {
        Self {
            selected,
            tabs: tabs.into_iter().collect(),
            height: 260.0,
        }
    }

    /// Of the picture. Defaults to 260.
    #[must_use]
    pub const fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    fn tab(&self, index: usize, tab: &ImageTab, theme: &Theme) -> Widget {
        let open = index == self.selected.get();
        let (title, selected) = (tab.title.clone(), self.selected.clone());
        let head = Pressable::new(title.clone(), move |theme, state| {
            let color = if open || state.hovered {
                theme.foreground
            } else {
                theme.muted_foreground
            };
            let turn = if open { 0.5 } else { 0.0 };
            let arrow = glide(turn, turn, Duration::from_millis(200), move |turn| {
                let turn = turn * std::f32::consts::TAU;
                Transform::rotation(turn, icon(Glyph::ChevronDown, 14.0, color)).into()
            });
            let title = Text::new(title.clone()).style(Theme::label(color));
            let row = Row::new([Widget::from(Expanded::new(title)), arrow]).spacing(8.0);
            Padding::new(EdgeInsets::symmetric(4.0, 12.0), row).into()
        })
        .semantics(move |semantics| semantics.expanded(open))
        .on_press(move || {
            selected.set(index);
        });
        let text = if open {
            let text = Text::new(tab.text.clone()).style(Theme::text(theme.muted_foreground));
            Padding::new(EdgeInsets::only(4.0, 0.0, 4.0, 12.0), text).into()
        } else {
            Widget::from(SizedBox::new().width(f32::INFINITY))
        };
        let text =
            AnimatedSize::new(Duration::from_millis(200), text).alignment(Alignment::TOP_LEFT);
        Column::new([Widget::from(head), text.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let selected = self.selected.get();
        let mut parts: Vec<Widget> = Vec::new();
        for (index, tab) in self.tabs.iter().enumerate() {
            if index > 0 {
                parts.push(Separator::horizontal().into());
            }
            parts.push(self.tab(index, tab, theme));
        }
        let parts = Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        let pictures = self.tabs.iter().enumerate().map(|(index, tab)| {
            let light = if index == selected { 1.0 } else { 0.0 };
            let quick = Duration::from_millis(300);
            Positioned::fill(AnimatedOpacity::new(light, quick, tab.picture.clone()))
        });
        let pictures = ClipRRect::new(theme.radius, Stack::new(pictures));
        let pictures = SizedBox::new()
            .width(f32::INFINITY)
            .height(self.height)
            .child(pictures);
        Row::new([
            Widget::from(Expanded::new(parts)),
            Expanded::new(pictures).into(),
        ])
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(24.0)
        .into()
    }
}

impl From<ImageTabs> for Widget {
    fn from(value: ImageTabs) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from UI Layouts, <https://github.com/ui-layouts/uilayouts>, under the MIT License:
//
// Copyright (c) 2024 UI LAYOUT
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
