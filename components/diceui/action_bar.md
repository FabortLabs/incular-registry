# Action bar

Actions for what is selected, on a bar that floats over the page.

```sh
cargo incular add diceui/action_bar
```

- Works with incular 0.1.6
- Also adds: button, icon, motion, theme

## Usage

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    checkbox::Checkbox, diceui::action_bar::ActionBar,
};
use incular::prelude::*;
use std::collections::BTreeSet;

pub fn preview() -> Widget {
    let files = Signal::new(vec!["Budget", "Holiday plans", "Letter to Ada", "Recipes"]);
    let checked = Signal::new(BTreeSet::from([1, 2]));
    let count = Signal::new(2);
    let (list, chosen, number) = (files.clone(), checked.clone(), count.clone());
    let rows = Builder::new(move |_| {
        let now = chosen.get();
        let rows = list.get().into_iter().enumerate().map(|(index, name)| {
            let (chosen, number) = (chosen.clone(), number.clone());
            Checkbox::new(name, Signal::new(now.contains(&index))).on_change(move |on| {
                chosen.update(|chosen| {
                    if on {
                        chosen.insert(index);
                    } else {
                        chosen.remove(&index);
                    }
                });
                number.set(chosen.get_untracked().len());
            })
        });
        Column::new(rows)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(12.0)
            .into()
    });
    let clear = {
        let (checked, count) = (checked.clone(), count.clone());
        move || {
            checked.set(BTreeSet::new());
            count.set(0);
        }
    };
    let (remove, done) = (checked, clear.clone());
    let actions = [
        Button::new("Share").variant(ButtonVariant::Outline),
        Button::new("Delete")
            .variant(ButtonVariant::Destructive)
            .on_press(move || {
                let gone = remove.get_untracked();
                files.update(|files| {
                    let mut index = 0;
                    files.retain(|_| {
                        index += 1;
                        !gone.contains(&(index - 1))
                    });
                });
                done();
            }),
    ];
    SizedBox::new()
        .width(340.0)
        .height(230.0)
        .child(ActionBar::new(rows, count, actions).on_clear(clear))
        .into()
}
```

## ui/diceui/action_bar.rs

```rust
//! Actions for what is selected, on a bar that floats over the page.

use super::super::{
    button::{Button, ButtonSize, ButtonVariant},
    icon::{Glyph, icon},
    motion::glide,
    theme::Theme,
};
use incular::{
    prelude::*,
    widgets::{ExcludeFocus, ExcludeSemantics},
};
use std::{rc::Rc, time::Duration};

type OnClear = Rc<dyn Fn()>;

/// Shown at the bottom of its child while something is selected.
#[derive(Clone)]
pub struct ActionBar {
    child: Widget,
    selected: Signal<usize>,
    actions: Rc<[Button]>,
    on_clear: Option<OnClear>,
}

impl ActionBar {
    /// `selected` says how many things are.
    #[must_use]
    pub fn new(
        child: impl Into<Widget>,
        selected: Signal<usize>,
        actions: impl IntoIterator<Item = Button>,
    ) -> Self {
        Self {
            child: child.into(),
            selected,
            actions: actions.into_iter().collect(),
            on_clear: None,
        }
    }

    /// Adds a cross that takes back the selection. Escape does it too.
    #[must_use]
    pub fn on_clear(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_clear = Some(Rc::new(callback));
        self
    }

    fn bar(&self, theme: &Theme, count: usize) -> Widget {
        let said = Text::new(format!("{count} selected"))
            .style(Theme::label(theme.popover_foreground))
            .max_lines(Some(1));
        let said = Semantics::new(said).live_region(true);
        let said = Padding::new(EdgeInsets::symmetric(8.0, 0.0), said);
        let actions = self
            .actions
            .iter()
            .map(|action| action.clone().size(ButtonSize::Small).into());
        let clear = self.on_clear.clone().map(|on_clear| {
            Button::icon("Clear selection", |color| icon(Glyph::Close, 14.0, color))
                .variant(ButtonVariant::Ghost)
                .on_press(move || on_clear())
                .into()
        });
        let parts = std::iter::once(said.into()).chain(actions).chain(clear);
        let row = Row::new(parts.collect::<Vec<Widget>>())
            .main_axis_size(MainAxisSize::Min)
            .spacing(6.0);
        Container::new()
            .padding(EdgeInsets::all(6.0))
            .decoration(theme.popover_decoration())
            .child(row)
            .into()
    }

    fn keys(&self, child: Widget) -> Widget {
        let (selected, on_clear) = (self.selected.clone(), self.on_clear.clone());
        Focus::new(child)
            .can_request_focus(false)
            .include_semantics(false)
            .on_key_event(move |_, event| {
                let clears = event.state.is_down()
                    && event.code == Code::Escape
                    && selected.get_untracked() > 0;
                match &on_clear {
                    Some(on_clear) if clears => {
                        on_clear();
                        KeyEventResult::Handled
                    }
                    _ => KeyEventResult::Ignored,
                }
            })
            .into()
    }
}

impl From<ActionBar> for Widget {
    fn from(value: ActionBar) -> Self {
        Self::with_mounted_value(
            // How many there were last, which is shown while the bar goes.
            || std::cell::Cell::new(1),
            move |last, context| {
                let theme = Theme::of(context);
                let count = value.selected.get();
                if count > 0 {
                    last.set(count);
                }
                let bar = value.bar(&theme, last.get());
                let target = if count > 0 { 1.0 } else { 0.0 };
                let bar = glide(target, target, Duration::from_millis(180), move |shown| {
                    let below = Offset::new(0.0, (1.0 - shown) * 16.0);
                    Opacity::new(shown, Transform::translation(below, bar.clone())).into()
                });
                let gone = count == 0;
                let bar = ExcludeFocus::new(ExcludeSemantics::new(bar).excluding(gone));
                let bar = IgnorePointer::new(bar.excluding(gone)).ignoring(gone);
                let bar = Positioned::new(Center::new(bar))
                    .left(0.0)
                    .right(0.0)
                    .bottom(16.0);
                value.keys(Stack::new([value.child.clone(), bar.into()]).into())
            },
        )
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
