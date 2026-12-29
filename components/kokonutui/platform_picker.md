# Platform picker

Connects an account: pick where, see what it needs, go on.

```sh
cargo incular add kokonutui/platform_picker
```

- Works with incular 0.1.6
- Also adds: avatar, button, drawing, icon, pressable, spinner, theme

## Usage

```rust
use crate::ui::{
    kokonutui::platform_picker::{PickerStep, Platform, PlatformPicker},
    theme::hex, timer::every,
};
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || {
            (
                Signal::new(PickerStep::Picking),
                Signal::new(false),
                Signal::new([1, 0, 0, 2, 0, 0]),
            )
        },
        |(step, busy, accounts), _| {
            let [mail, calendar, notes, code, chat, files] = accounts.get();
            let platforms = [
                Platform::new("Mail", hex(0x00ef_4444)).connected(mail),
                Platform::new("Calendar", hex(0x003b_82f6))
                    .hint("Sign in with your handle and an app password.")
                    .connected(calendar),
                Platform::new("Notes", hex(0x00fa_cc15)).connected(notes),
                Platform::new("Forge", hex(0x0018_181b)).connected(code),
                Platform::new("Chat", hex(0x008b_5cf6))
                    .hint("Connect a channel with its address.")
                    .connected(chat),
                Platform::new("Files", hex(0x0010_b981)).connected(files),
            ];
            let start = busy.clone();
            let picker = PlatformPicker::new(platforms, step.clone(), move |_| {
                start.set(true);
            })
            .limit(6);
            // Stands in for the real connection.
            let (step, done, accounts) = (step.clone(), busy.clone(), accounts.clone());
            let connected = move || {
                if let PickerStep::Connecting(index) = step.get_untracked() {
                    accounts.update(|all| all[index] += 1);
                }
                done.set(false);
                step.set(PickerStep::Picking);
            };
            every(Duration::from_millis(1200), busy.clone(), connected, picker)
        },
    )
}
```

## ui/kokonutui/platform_picker.rs

```rust
//! Connects an account: pick where, see what it needs, go on.

use super::super::{
    avatar::initials,
    button::{Button, ButtonVariant},
    drawing::readable,
    icon::{Glyph, icon},
    pressable::Pressable,
    spinner::Spinner,
    theme::Theme,
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::rc::Rc;

/// A place where the user can have accounts.
#[derive(Clone)]
pub struct Platform {
    name: String,
    color: Color,
    hint: Option<String>,
    mark: Option<Widget>,
    connected: u32,
}

impl Platform {
    /// `color` is behind its mark.
    #[must_use]
    pub fn new(name: impl Into<String>, color: Color) -> Self {
        Self {
            name: name.into(),
            color,
            hint: None,
            mark: None,
            connected: 0,
        }
    }

    /// What connecting needs, in a sentence.
    #[must_use]
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// A picture 20 high. Defaults to the first letter of the name.
    #[must_use]
    pub fn mark(mut self, mark: impl Into<Widget>) -> Self {
        self.mark = Some(mark.into());
        self
    }

    /// How many accounts are connected.
    #[must_use]
    pub const fn connected(mut self, accounts: u32) -> Self {
        self.connected = accounts;
        self
    }

    fn tile(&self) -> Widget {
        let letter = || {
            let letter: String = initials(&self.name).chars().take(1).collect();
            Text::new(letter)
                .style(Theme::label(readable(self.color)))
                .into()
        };
        Container::new()
            .width(40.0)
            .height(40.0)
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(self.color)
                    .border_radius(BorderRadius::circular(10.0)),
            )
            .child(self.mark.clone().unwrap_or_else(letter))
            .into()
    }
}

/// How far the user is.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum PickerStep {
    #[default]
    Picking,
    /// About to connect the platform with this number.
    Asking(usize),
    Connecting(usize),
}

type Connect = Rc<dyn Fn(usize)>;

/// The step is a signal you own. When the user goes on, `on_connect` is
/// called with the number of the platform: set the step back to
/// [`PickerStep::Picking`] once it is connected.
#[derive(Clone)]
pub struct PlatformPicker {
    platforms: Rc<[Platform]>,
    step: Signal<PickerStep>,
    limit: Option<u32>,
    on_connect: Connect,
}

impl PlatformPicker {
    #[must_use]
    pub fn new(
        platforms: impl IntoIterator<Item = Platform>,
        step: Signal<PickerStep>,
        on_connect: impl Fn(usize) + 'static,
    ) -> Self {
        Self {
            platforms: platforms.into_iter().collect(),
            step,
            limit: None,
            on_connect: Rc::new(on_connect),
        }
    }

    /// How many accounts the user may have. A bar shows how many are left.
    #[must_use]
    pub const fn limit(mut self, accounts: u32) -> Self {
        self.limit = Some(accounts);
        self
    }

    fn used(&self) -> u32 {
        self.platforms.iter().map(|one| one.connected).sum()
    }

    fn picking(&self, theme: &Theme) -> Vec<Widget> {
        let full = self.limit.is_some_and(|limit| self.used() >= limit);
        let tiles = self.platforms.iter().enumerate().map(|(index, platform)| {
            let step = self.step.clone();
            let own = platform.clone();
            let count = match platform.connected {
                0 => String::new(),
                1 => "1 account".into(),
                more => format!("{more} accounts"),
            };
            let told = if count.is_empty() {
                platform.name.clone()
            } else {
                format!("{}, {count}", platform.name)
            };
            Expanded::new(
                Pressable::new(told, move |theme, state| {
                    let fill = if state.hovered && state.enabled {
                        theme.accent
                    } else {
                        theme.background
                    };
                    let line = |text: String, style: TextStyle| {
                        Text::new(text).style(style).max_lines(Some(1)).into()
                    };
                    let words = [
                        own.tile(),
                        line(own.name.clone(), Theme::label(theme.foreground)),
                        line(count.clone(), Theme::small(theme.muted_foreground)),
                    ];
                    let tile = Container::new()
                        .padding(EdgeInsets::symmetric(6.0, 12.0))
                        .decoration(
                            BoxDecoration::new()
                                .color(fill)
                                .border(Border::new(1.0, theme.border))
                                .border_radius(BorderRadius::circular(12.0)),
                        )
                        .child(
                            Column::new(words)
                                .main_axis_size(MainAxisSize::Min)
                                .spacing(4.0),
                        );
                    Opacity::new(if state.enabled { 1.0 } else { 0.5 }, tile).into()
                })
                .enabled(!full)
                .radius(12.0)
                .on_press(move || {
                    step.set(PickerStep::Asking(index));
                }),
            )
        });
        let tiles: Vec<Expanded> = tiles.collect();
        let mut rows: Vec<Widget> = Vec::new();
        for row in tiles.chunks(3) {
            let gaps = std::iter::repeat_with(|| Expanded::new(SizedBox::new()));
            let row = row.iter().cloned().chain(gaps).take(3);
            rows.push(Row::new(row).spacing(8.0).into());
        }
        let mut all = vec![
            Column::new(rows)
                .main_axis_size(MainAxisSize::Min)
                .spacing(8.0)
                .into(),
        ];
        all.extend(self.limit.map(|limit| self.meter(theme, limit)));
        all
    }

    /// How many of the accounts are in use.
    fn meter(&self, theme: &Theme, limit: u32) -> Widget {
        let used = self.used().min(limit);
        let text = if used == limit {
            format!("All {limit} accounts of your plan are in use")
        } else {
            format!("{used} of {limit} accounts in use")
        };
        let parts = (0..limit.min(24)).map(|part| {
            let color = if part < used {
                theme.primary
            } else {
                theme.muted
            };
            let part = Container::new().height(4.0).decoration(
                BoxDecoration::new()
                    .color(color)
                    .border_radius(BorderRadius::circular(2.0)),
            );
            Expanded::new(part)
        });
        Column::new([
            Widget::from(ExcludeSemantics::new(Row::new(parts).spacing(3.0))),
            Text::new(text)
                .style(Theme::small(theme.muted_foreground))
                .into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(6.0)
        .into()
    }

    /// The second step, for one platform.
    fn asking(&self, theme: &Theme, index: usize, busy: bool) -> Vec<Widget> {
        let Some(platform) = self.platforms.get(index) else {
            return self.picking(theme);
        };
        let usual = || format!("You go to {} to allow it.", platform.name);
        let hint = platform.hint.clone().unwrap_or_else(usual);
        let words = Column::new([
            Text::new(platform.name.clone()).style(Theme::label(theme.foreground)),
            Text::new(hint).style(Theme::small(theme.muted_foreground)),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(2.0);
        let about = Row::new([platform.tile(), Expanded::new(words).into()]).spacing(12.0);
        let (back, on) = (self.step.clone(), self.step.clone());
        let connect = self.on_connect.clone();
        let back = Button::new("Back")
            .variant(ButtonVariant::Outline)
            .enabled(!busy)
            .on_press(move || {
                back.set(PickerStep::Picking);
            });
        let go = if busy {
            Row::new([
                Widget::from(Spinner::new("Connecting").size(16.0)),
                Text::new("Connecting")
                    .style(Theme::text(theme.muted_foreground))
                    .into(),
            ])
            .main_axis_size(MainAxisSize::Min)
            .spacing(8.0)
            .into()
        } else {
            let go = Button::new(format!("Continue with {}", platform.name));
            let go = go.trailing(|color| icon(Glyph::ChevronRight, 16.0, color));
            go.on_press(move || {
                on.set(PickerStep::Connecting(index));
                connect(index);
            })
            .into()
        };
        let buttons =
            Row::new([Widget::from(back), go]).main_axis_alignment(MainAxisAlignment::SpaceBetween);
        vec![about.into(), buttons.into()]
    }

    fn build(&self, theme: &Theme) -> Widget {
        let (title, text, content) = match self.step.get() {
            PickerStep::Picking => (
                "Add an account",
                "You can connect several on each platform.",
                self.picking(theme),
            ),
            PickerStep::Asking(index) => (
                "Connect it",
                "You can disconnect it at any time.",
                self.asking(theme, index, false),
            ),
            PickerStep::Connecting(index) => (
                "Connect it",
                "This takes a moment.",
                self.asking(theme, index, true),
            ),
        };
        let words = Column::new([
            Text::new(title).style(Theme::title(theme.foreground).font_size(16.0)),
            Text::new(text).style(Theme::text(theme.muted_foreground)),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(2.0);
        let mut rows: Vec<Widget> = vec![words.into()];
        rows.extend(content);
        let rows = Column::new(rows)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(16.0);
        Container::new()
            .width(380.0)
            .padding(EdgeInsets::all(20.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(16.0)),
            )
            .child(rows)
            .into()
    }
}

impl From<PlatformPicker> for Widget {
    fn from(value: PlatformPicker) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
