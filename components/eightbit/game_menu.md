# Game menu

The menu of a game: a title and lines to choose from.

```sh
cargo incular add eightbit/game_menu
```

- Works with incular 0.1.6
- Also adds: eightbit/pixel, pressable, theme

## Usage

```rust
use crate::ui::eightbit::game_menu::GameMenu;
use incular::prelude::*;

pub fn preview() -> Widget {
    GameMenu::new("Barrel Quest")
        .note("Version 1.4")
        .line("New game", || {})
        .line("Continue", || {})
        .line("Options", || {})
        .line("Quit", || {})
        .into()
}
```

## Examples

### While the game waits

A line can be locked.

```rust
use crate::ui::eightbit::game_menu::GameMenu;
use incular::prelude::*;

pub fn paused() -> Widget {
    GameMenu::new("Paused")
        .line("Resume", || {})
        .locked("Save, not in a fight")
        .line("Leave", || {})
        .into()
}
```

## ui/eightbit/game_menu.rs

```rust
//! The menu of a game: a title and lines to choose from.

use super::{
    super::{pressable::Pressable, theme::Theme},
    pixel::{frame, words},
};
use incular::prelude::*;
use std::rc::Rc;

type OnPress = Rc<dyn Fn()>;

/// Tab and the arrow keys go through the lines, and Enter takes one.
#[derive(Clone)]
pub struct GameMenu {
    title: String,
    note: String,
    lines: Vec<(String, Option<OnPress>)>,
}

impl GameMenu {
    #[must_use]
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            note: String::new(),
            lines: Vec::new(),
        }
    }

    /// What is written below the title.
    #[must_use]
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = note.into();
        self
    }

    #[must_use]
    pub fn line(mut self, label: impl Into<String>, on_press: impl Fn() + 'static) -> Self {
        self.lines.push((label.into(), Some(Rc::new(on_press))));
        self
    }

    /// A line that cannot be taken yet.
    #[must_use]
    pub fn locked(mut self, label: impl Into<String>) -> Self {
        self.lines.push((label.into(), None));
        self
    }

    fn control(&self, index: usize, nodes: &Rc<[FocusNode]>) -> Widget {
        let (label, on_press) = self.lines[index].clone();
        let text = label.clone();
        let open: Vec<usize> = (0..self.lines.len())
            .filter(|index| self.lines[*index].1.is_some())
            .collect();
        let all = nodes.clone();
        let mut line = Pressable::new(label, move |theme, state| {
            let active = state.hovered || state.focus_visible;
            let color = if !state.enabled {
                theme.muted_foreground
            } else if active {
                theme.primary_foreground
            } else {
                theme.card_foreground
            };
            let fill = if active && state.enabled {
                theme.primary
            } else {
                Color::TRANSPARENT
            };
            let mark = words(if active { ">" } else { "" }, color, 14.0);
            let row = Row::new([
                Widget::from(SizedBox::new().width(22.0).child(mark)),
                Expanded::new(words(text.clone(), color, 14.0)).into(),
            ]);
            Container::new()
                .padding(EdgeInsets::symmetric(10.0, 6.0))
                .color(fill)
                .child(row)
                .into()
        })
        .radius(0.0)
        .enabled(on_press.is_some())
        .focus_node(nodes[index].clone())
        .on_key(move |event| {
            let Some(at) = open.iter().position(|line| *line == index) else {
                return false;
            };
            let to = match event.code {
                Code::ArrowDown => at + 1,
                Code::ArrowUp => at + open.len() - 1,
                _ => return false,
            };
            all[open[to % open.len()]].request_focus();
            true
        });
        if let Some(on_press) = on_press {
            line = line.on_press(move || on_press());
        }
        line.into()
    }

    fn build(&self, nodes: &Rc<[FocusNode]>, theme: &Theme) -> Widget {
        let title = words(self.title.clone(), theme.card_foreground, 22.0);
        let title = Semantics::new(title.align(TextAlign::Center)).header(true);
        let mut parts = vec![Widget::from(title)];
        if !self.note.is_empty() {
            let note = words(self.note.clone(), theme.muted_foreground, 12.0);
            parts.push(note.align(TextAlign::Center).into());
        }
        parts.push(SizedBox::new().height(12.0).into());
        parts.extend((0..self.lines.len()).map(|index| self.control(index, nodes)));
        let menu = Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(4.0);
        let menu = Semantics::new(Padding::new(EdgeInsets::all(16.0), menu))
            .role(SemanticRole::Group)
            .label(self.title.clone())
            .explicit_child_nodes(true);
        frame(menu, theme.card, theme.foreground)
    }
}

impl From<GameMenu> for Widget {
    fn from(value: GameMenu) -> Self {
        let count = value.lines.len();
        Self::with_mounted_value(
            move || (0..count).map(|_| FocusNode::new()).collect::<Rc<[_]>>(),
            move |nodes, context| value.build(nodes, &Theme::of(context)),
        )
    }
}

// Adapted from 8bitcn, <https://github.com/TheOrcDev/8bitcn-ui>, under the MIT License:
//
// Copyright (c) 2025 8bitcn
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
