# Tabs

Tabs in an outlined strip.

```sh
cargo incular add neobrutalism/tabs
```

- Works with incular 0.1.6
- Also adds: neobrutalism/brutal, pressable, roving, roving_group, theme

## Usage

```rust
use crate::ui::{neobrutalism::tabs::Tabs, theme::Theme};
use incular::prelude::*;

fn page(text: &'static str) -> Widget {
    Builder::new(move |context| {
        let color = Theme::of(context).foreground;
        Text::new(text).style(Theme::text(color)).into()
    })
    .into()
}

pub fn preview() -> Widget {
    Tabs::new("Account", Signal::new(0))
        .tab("Profile", || page("Your name and your picture."))
        .tab("Password", || page("At least twelve letters, please."))
        .tab("Bills", || page("Nothing to pay this month."))
        .into()
}
```

## ui/neobrutalism/tabs.rs

```rust
//! Tabs in an outlined strip.

use super::{
    super::{
        pressable::{Interaction, Pressable},
        roving::Direction,
        roving_group::{Choice, RovingGroup},
        theme::Theme,
    },
    brutal::Brutal,
};
use incular::prelude::*;
use std::rc::Rc;

type Panel = Rc<dyn Fn() -> Widget>;

/// `chosen` counts from 0.
#[derive(Clone)]
pub struct Tabs {
    label: String,
    chosen: Signal<usize>,
    tabs: Vec<(String, Panel)>,
}

impl Tabs {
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

    fn build(&self, theme: &Theme) -> Widget {
        let chosen = self.chosen.get();
        let choices = self.tabs.iter().enumerate().map(|(index, (name, _))| {
            let (name, choose) = (name.clone(), self.chosen.clone());
            Choice {
                enabled: true,
                control: Rc::new(move |on| {
                    let text = name.clone();
                    Pressable::new(name.clone(), move |theme, state| {
                        draw(theme, &text, on, state)
                    })
                    .semantics(move |semantics| semantics.role(SemanticRole::Tab).selected(on))
                }),
                on_select: Rc::new(move || {
                    choose.set(index);
                }),
            }
        });
        let on = Some(chosen).filter(|chosen| *chosen < self.tabs.len());
        let strip = RovingGroup::new(Direction::Horizontal, choices, on, |tabs| {
            Row::new(tabs.into_iter().map(Expanded::new))
                .spacing(4.0)
                .into()
        });
        let strip = Container::new()
            .padding(EdgeInsets::all(6.0))
            .decoration(Brutal::of(theme).decoration(theme.background, 0.0))
            .child(strip);
        let strip = Semantics::new(strip)
            .role(SemanticRole::TabList)
            .label(self.label.clone())
            .container(true)
            .explicit_child_nodes(true);
        let panel = self.tabs.get(chosen).map(|(name, panel)| {
            let panel = Semantics::new(panel())
                .role(SemanticRole::TabPanel)
                .label(name.clone())
                .container(true)
                .explicit_child_nodes(true);
            Widget::from(KeyedSubtree::new(ValueKey::new(chosen), panel))
        });
        Column::new(std::iter::once(strip.into()).chain(panel))
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(12.0)
            .into()
    }
}

fn draw(theme: &Theme, label: &str, on: bool, state: Interaction) -> Widget {
    let brutal = Brutal::of(theme);
    let (fill, text) = if on {
        (brutal.main, brutal.main_foreground)
    } else if state.hovered {
        (theme.accent, theme.foreground)
    } else {
        (Color::TRANSPARENT, theme.foreground)
    };
    let mut look = brutal.decoration(fill, 0.0);
    if !on {
        look = look.border(Border::new(2.0, Color::TRANSPARENT));
    }
    let label = Text::new(label.to_owned())
        .style(Theme::label(text))
        .max_lines(Some(1));
    Container::new()
        .height(32.0)
        .decoration(look)
        .child(Center::new(label))
        .into()
}

impl From<Tabs> for Widget {
    fn from(value: Tabs) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Neobrutalism components, <https://github.com/ekmas/neobrutalism-components>, under the MIT License:
//
// Copyright (c) 2023 Samuel Breznjak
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
