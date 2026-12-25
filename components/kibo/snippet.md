# Snippet

A command to copy, with a tab for each way to run it.

```sh
cargo incular add kibo/snippet
```

- Works with incular 0.1.6
- Also adds: pressable, tabs, theme

## Usage

```rust
use crate::ui::{clipboard::Clipboard, kibo::snippet::Snippet};
use incular::prelude::*;

pub fn preview() -> Widget {
    let selected = Signal::new(0);
    Builder::new(move |context| {
        let clipboard = Clipboard::of(context);
        let commands = [
            ("Cargo", "cargo install incular-cli"),
            ("Binary", "cargo binstall incular-cli"),
        ];
        Snippet::new(selected.clone(), commands, move |text| {
            clipboard.write(text)
        })
        .into()
    })
    .into()
}
```

## ui/kibo/snippet.rs

```rust
//! A command to copy, with a tab for each way to run it.

use super::super::{
    pressable::Pressable,
    tabs::{Tab, Tabs},
    theme::Theme,
};
use incular::prelude::*;
use std::rc::Rc;

/// Writes the text it is given to the clipboard, and says whether it could.
type Copy = Rc<dyn Fn(&str) -> bool>;

#[derive(Clone)]
pub struct Snippet {
    selected: Signal<usize>,
    commands: Rc<[(String, String)]>,
    copy: Copy,
}

impl Snippet {
    /// `commands` are the names of the tabs and their text. `copy` puts the
    /// text on the clipboard and returns whether that worked.
    #[must_use]
    pub fn new(
        selected: Signal<usize>,
        commands: impl IntoIterator<Item = (impl Into<String>, impl Into<String>)>,
        copy: impl Fn(&str) -> bool + 'static,
    ) -> Self {
        Self {
            selected,
            commands: commands
                .into_iter()
                .map(|(name, text)| (name.into(), text.into()))
                .collect(),
            copy: Rc::new(copy),
        }
    }
}

fn panel(text: &Rc<str>, copy: &Copy) -> Widget {
    let (text, copy) = (text.clone(), copy.clone());
    Widget::with_mounted_value(
        || Signal::new(false),
        move |copied, context| {
            let theme = Theme::of(context);
            let done = copied.get();
            let label = if done { "Copied" } else { "Copy" };
            let button = {
                let (text, copy, copied) = (text.clone(), copy.clone(), copied.clone());
                Pressable::new(label, move |theme, state| {
                    let fill = if state.hovered {
                        theme.accent
                    } else {
                        theme.background
                    };
                    Container::new()
                        .height(28.0)
                        .padding(EdgeInsets::symmetric(10.0, 0.0))
                        .decoration(
                            BoxDecoration::new()
                                .color(fill)
                                .border(Border::new(1.0, theme.input))
                                .border_radius(BorderRadius::circular(theme.radius - 2.0)),
                        )
                        .child(
                            Row::new([Text::new(label).style(Theme::small(theme.foreground))])
                                .main_axis_size(MainAxisSize::Min),
                        )
                        .into()
                })
                .on_press(move || {
                    copied.set(copy(&text));
                })
            };
            let command = Text::new(text.to_string())
                .style(Theme::mono(Theme::text(theme.foreground).font_size(13.0)));
            let line = Container::new()
                .padding(EdgeInsets::all(12.0))
                .decoration(
                    BoxDecoration::new()
                        .color(theme.card)
                        .border(Border::new(1.0, theme.border))
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(
                    Row::new([Widget::from(Expanded::new(command)), button.into()]).spacing(12.0),
                );
            // The next visit starts afresh.
            let copied = copied.clone();
            MouseRegion::new(line)
                .on_exit(move |_| {
                    copied.set(false);
                })
                .into()
        },
    )
}

impl From<Snippet> for Widget {
    fn from(value: Snippet) -> Self {
        let tabs = value
            .commands
            .iter()
            .enumerate()
            .map(|(index, (name, text))| {
                let text: Rc<str> = text.as_str().into();
                let copy = value.copy.clone();
                Tab::new(index, name.clone(), move || panel(&text, &copy))
            });
        Tabs::new("Ways to run it", value.selected.clone(), tabs).into()
    }
}

// Adapted from Kibo UI, <https://github.com/shadcnblocks/kibo>, under the MIT License:
//
// Copyright (c) 2023 — Present shadcnblocks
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
