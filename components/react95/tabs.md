# Tabs

Tabs like those of card files, in front of their panel.

```sh
cargo incular add react95/tabs
```

- Works with incular 0.1.6
- Also adds: pressable, react95/classic, roving, roving_group, theme

## Usage

```rust
use crate::ui::react95::{
    checkbox::Checkbox, tabs::{Tab, Tabs},
    window::Window,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let clock = Signal::new(true);
    let tabs = [
        Tab::new("general", "General", move || {
            Checkbox::new("Show the clock", clock.clone()).into()
        }),
        Tab::new("programs", "Programs", || Text::new("3 programs").into()),
        Tab::new("about", "About", || Text::new("Version 4").into()),
    ];
    Window::new(
        "Taskbar",
        Tabs::new("Taskbar settings", Signal::new("general"), tabs),
    )
    .into()
}
```

## ui/react95/tabs.rs

```rust
//! Tabs like those of card files, in front of their panel.

use super::{
    super::{
        pressable::Pressable,
        roving::Direction,
        roving_group::{Choice, RovingGroup},
        theme::Theme,
    },
    classic::{BEVEL, Classic, Edge, bevel, flap},
};
use incular::{config::StackFit, prelude::*};
use std::rc::Rc;

/// How tall the tabs are, before the selected one rises.
const HEIGHT: f32 = 32.0;
const RISE: f32 = 4.0;

#[derive(Clone)]
pub struct Tab<T> {
    value: T,
    label: String,
    panel: Rc<dyn Fn() -> Widget>,
}

impl<T> Tab<T> {
    #[must_use]
    pub fn new(value: T, label: impl Into<String>, panel: impl Fn() -> Widget + 'static) -> Self {
        Self {
            value,
            label: label.into(),
            panel: Rc::new(panel),
        }
    }
}

/// Arrow keys move between tabs. The selection is a signal you own.
#[derive(Clone)]
pub struct Tabs<T> {
    label: String,
    selected: Signal<T>,
    tabs: Rc<[Tab<T>]>,
}

impl<T: Clone + PartialEq + 'static> Tabs<T> {
    /// `label` names the tabs for assistive technology.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        selected: Signal<T>,
        tabs: impl IntoIterator<Item = Tab<T>>,
    ) -> Self {
        Self {
            label: label.into(),
            selected,
            tabs: tabs.into_iter().collect(),
        }
    }

    fn strip(&self, selected: Option<usize>) -> Widget {
        let choices = self.tabs.iter().map(|tab| {
            let label = tab.label.clone();
            let (signal, value) = (self.selected.clone(), tab.value.clone());
            Choice {
                enabled: true,
                control: Rc::new(move |selected| control(&label, selected)),
                on_select: Rc::new(move || {
                    signal.set(value.clone());
                }),
            }
        });
        let row = RovingGroup::new(Direction::Horizontal, choices, selected, |controls| {
            Row::new(controls)
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .into()
        });
        Semantics::new(row)
            .role(SemanticRole::TabList)
            .label(self.label.clone())
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let classic = Classic::of(theme);
        let value = self.selected.get();
        let selected = self.tabs.iter().position(|tab| tab.value == value);
        let content: Widget = selected.map_or_else(
            || SizedBox::shrink().into(),
            |index| {
                let tab = &self.tabs[index];
                // A key per tab: one panel's state must not leak into the next.
                KeyedSubtree::new(
                    ValueKey::new(index),
                    Semantics::new((tab.panel)())
                        .role(SemanticRole::TabPanel)
                        .label(tab.label.clone())
                        .container(true)
                        .explicit_child_nodes(true),
                )
                .into()
            },
        );
        let panel = bevel(
            &classic,
            Edge::Button,
            classic.face,
            Padding::new(EdgeInsets::all(12.0), content),
        );
        // The selected tab covers the edge of the panel under it.
        let layers: [Widget; 2] = [
            Padding::new(EdgeInsets::only(0.0, HEIGHT + RISE, 0.0, 0.0), panel).into(),
            Positioned::new(self.strip(selected))
                .left(0.0)
                .top(0.0)
                .into(),
        ];
        Stack::new(layers).fit(StackFit::Passthrough).into()
    }
}

fn control(label: &str, selected: bool) -> Pressable {
    let text = label.to_owned();
    Pressable::new(label, move |theme, _| draw(theme, &text, selected))
        .radius(0.0)
        .semantics(move |semantics| semantics.role(SemanticRole::Tab).selected(selected))
}

fn draw(theme: &Theme, label: &str, selected: bool) -> Widget {
    let classic = Classic::of(theme);
    let (height, above, side) = if selected {
        (RISE + HEIGHT + BEVEL, 0.0, 14.0)
    } else {
        (HEIGHT, RISE, 10.0)
    };
    let style = Theme::text(classic.text);
    let text = Container::new()
        .height(height - BEVEL)
        .padding(EdgeInsets::only(
            side,
            0.0,
            side,
            if selected { BEVEL } else { 0.0 },
        ))
        .child(
            Row::new([Text::new(label).style(style).max_lines(Some(1))])
                .main_axis_size(MainAxisSize::Min),
        );
    Padding::new(EdgeInsets::only(0.0, above, 0.0, 0.0), flap(&classic, text)).into()
}

impl<T: Clone + PartialEq + 'static> From<Tabs<T>> for Widget {
    fn from(value: Tabs<T>) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from React95, <https://github.com/arturbien/React95>, under the MIT License:
//
// Copyright (c) 2019 Artur Bień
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
