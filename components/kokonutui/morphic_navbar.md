# Morphic navbar

Links in a bar that comes apart at the current one.

```sh
cargo incular add kokonutui/morphic_navbar
```

- Works with incular 0.1.6
- Also adds: letters, motion, pressable, theme

## Usage

```rust
use crate::ui::kokonutui::morphic_navbar::MorphicNavbar;
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(1),
        |selected, _| {
            let links = ["Home", "Work", "Notes", "About"];
            MorphicNavbar::new("Main", links, selected.clone()).into()
        },
    )
}
```

## ui/kokonutui/morphic_navbar.rs

```rust
//! Links in a bar that comes apart at the current one.

use super::super::{letters::position, motion::glide, pressable::Pressable, theme::Theme};
use incular::{core::Lerp, prelude::*};
use std::{rc::Rc, time::Duration};

/// `selected` is the number of the current link.
#[derive(Clone)]
pub struct MorphicNavbar {
    label: String,
    links: Rc<[String]>,
    selected: Signal<usize>,
}

/// The space on both sides of the current link.
const APART: f32 = 8.0;

impl MorphicNavbar {
    /// `label` is what assistive technology calls the bar.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        links: impl IntoIterator<Item = impl Into<String>>,
        selected: Signal<usize>,
    ) -> Self {
        Self {
            label: label.into(),
            links: links.into_iter().map(Into::into).collect(),
            selected,
        }
    }

    /// A link `at` this moment of the way of the gap from link to link.
    fn link(&self, index: usize, at: f32) -> Widget {
        // How near it is to the current one, and how far that is to its sides.
        let near = |other: f32| (1.0 - (other - at).abs()).clamp(0.0, 1.0);
        let own = position(index);
        let (here, before, after) = (near(own), near(own - 1.0), near(own + 1.0));
        let last = index + 1 == self.links.len();
        let round = |side: f32, end: bool| {
            let open = if end { 1.0 } else { here.max(side) };
            Radius::circular(open * 12.0)
        };
        let (left, right) = (round(before, index == 0), round(after, last));
        let corners = BorderRadius {
            top_left: left,
            bottom_left: left,
            top_right: right,
            bottom_right: right,
        };
        let (name, choose) = (self.links[index].clone(), self.selected.clone());
        let current = self.selected.get() == index;
        let link = Pressable::new(name.clone(), move |theme, state| {
            let fill = Lerp::lerp(&theme.primary, &theme.accent, here);
            let light = if state.hovered && !current { 0.85 } else { 1.0 };
            let ink = Lerp::lerp(&theme.primary_foreground, &theme.accent_foreground, here);
            let link = Container::new()
                .padding(EdgeInsets::symmetric(18.0, 10.0))
                .decoration(BoxDecoration::new().color(fill).border_radius(corners))
                .child(Text::new(name.clone()).style(Theme::label(ink)));
            Opacity::new(light, link).into()
        })
        .radius(12.0)
        .semantics(move |semantics| semantics.role(SemanticRole::Link).selected(current))
        .on_press(move || {
            choose.set(index);
        });
        let first = index == 0;
        let gap = |open: bool| if open { here * APART } else { 0.0 };
        Padding::new(EdgeInsets::only(gap(!first), 0.0, gap(!last), 0.0), link).into()
    }
}

impl From<MorphicNavbar> for Widget {
    fn from(value: MorphicNavbar) -> Self {
        Builder::new(move |_| {
            let at = position(value.selected.get());
            let bar = value.clone();
            let links = glide(at, at, Duration::from_millis(350), move |at: f32| {
                let links = (0..bar.links.len()).map(|index| bar.link(index, at));
                Row::new(links).main_axis_size(MainAxisSize::Min).into()
            });
            Semantics::new(links)
                .role(SemanticRole::Navigation)
                .label(value.label.clone())
                .container(true)
                .explicit_child_nodes(true)
                .into()
        })
        .into()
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
