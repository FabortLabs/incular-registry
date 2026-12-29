# Direction tabs

Tabs whose panel comes in from the side of the tab that was chosen.

```sh
cargo incular add cult/direction_tabs
```

- Works with incular 0.1.6
- Also adds: motionprimitives/animated_background, motionprimitives/transition_panel

## Usage

```rust
use crate::ui::{cult::direction_tabs::DirectionTabs, theme::Theme};
use incular::prelude::*;

fn text(text: &'static str) -> Widget {
    let text = Builder::new(move |context| {
        let style = Theme::text(Theme::of(context).muted_foreground);
        Text::new(text).style(style).align(TextAlign::Center).into()
    });
    SizedBox::new().width(300.0).child(text).into()
}

pub fn preview() -> Widget {
    DirectionTabs::new("Plans", Signal::new(1))
        .tab("Free", || text("Three projects, for you alone."))
        .tab("Team", || {
            text("As many projects as you like, for up to ten people who work on them together.")
        })
        .tab("Company", || {
            text("Everything, for everyone, with someone to call.")
        })
        .into()
}
```

## ui/cult/direction_tabs.rs

```rust
//! Tabs whose panel comes in from the side of the tab that was chosen.

use super::super::motionprimitives::{
    animated_background::AnimatedBackground, transition_panel::TransitionPanel,
};
use incular::prelude::*;
use std::rc::Rc;

type Panel = Rc<dyn Fn() -> Widget>;

/// `chosen` counts from 0.
#[derive(Clone)]
pub struct DirectionTabs {
    label: String,
    chosen: Signal<usize>,
    tabs: Vec<(String, Panel)>,
}

impl DirectionTabs {
    /// `label` says what the tabs are about, for assistive technology.
    #[must_use]
    pub fn new(label: impl Into<String>, chosen: Signal<usize>) -> Self {
        Self {
            label: label.into(),
            chosen,
            tabs: Vec::new(),
        }
    }

    #[must_use]
    pub fn tab(mut self, name: impl Into<String>, panel: impl Fn() -> Widget + 'static) -> Self {
        self.tabs.push((name.into(), Rc::new(panel)));
        self
    }
}

impl From<DirectionTabs> for Widget {
    fn from(value: DirectionTabs) -> Self {
        let names = value.tabs.iter().map(|(name, _)| name.clone());
        let bar = AnimatedBackground::new(value.label, value.chosen.clone(), names);
        let panels: Rc<[Panel]> = value.tabs.iter().map(|(_, panel)| panel.clone()).collect();
        let panel = TransitionPanel::new(value.chosen, move |index| {
            let panel = panels.get(index);
            panel.map_or_else(|| SizedBox::shrink().into(), |panel| panel())
        });
        Column::new([Self::from(bar), panel.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(16.0)
            .into()
    }
}

// Adapted from Cult UI, <https://github.com/nolly-studio/cult-ui>, under the MIT License:
//
// Copyright (c) 2023 Jordan-Gilliam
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
