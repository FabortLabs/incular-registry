# Password strength

A field for a new password that shows what a good one needs.

```sh
cargo incular add uilayouts/password_strength
```

- Works with incular 0.1.6
- Also adds: icon, input, pressable, theme

## Usage

```rust
use crate::ui::uilayouts::password_strength::PasswordStrength;
use incular::prelude::*;

pub fn preview() -> Widget {
    let password = TextEditingController::with_text("Winter7");
    SizedBox::new()
        .width(320.0)
        .child(PasswordStrength::new("New password", password))
        .into()
}
```

## ui/uilayouts/password_strength.rs

```rust
//! A field for a new password that shows what a good one needs.

use super::super::{
    icon::{Glyph, icon},
    input::Input,
    pressable::Pressable,
    theme::{Theme, mix},
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::time::Duration;

/// Something a password must have.
type Rule = (&'static str, fn(&str) -> bool);

const RULES: [Rule; 5] = [
    ("At least 8 characters", |text| text.chars().count() >= 8),
    ("A number", |text| text.chars().any(char::is_numeric)),
    ("A lowercase letter", |text| {
        text.chars().any(char::is_lowercase)
    }),
    ("An uppercase letter", |text| {
        text.chars().any(char::is_uppercase)
    }),
    ("A symbol", |text| {
        text.chars()
            .any(|c| !c.is_alphanumeric() && !c.is_whitespace())
    }),
];

/// What each count of rules met is called.
const WORDS: [&str; 6] = ["Enter a password", "Weak", "Weak", "Fair", "Good", "Strong"];

/// How many of the five rules `password` meets.
#[must_use]
pub fn strength(password: &str) -> usize {
    RULES.iter().filter(|(_, rule)| rule(password)).count()
}

/// It is a hint, not a check: verify the password where you store it.
#[derive(Clone)]
pub struct PasswordStrength {
    label: String,
    password: TextEditingController,
}

/// The state one mounted field keeps between builds.
struct Local {
    shown: Signal<bool>,
    /// The rules met: the text itself is only in the field.
    met: Signal<[bool; 5]>,
}

impl PasswordStrength {
    /// `label` is the accessible name; it is not drawn.
    #[must_use]
    pub fn new(label: impl Into<String>, password: TextEditingController) -> Self {
        Self {
            label: label.into(),
            password,
        }
    }

    fn build(&self, local: &Local, theme: &Theme) -> Widget {
        let (shown, met) = (local.shown.get(), local.met.get());
        let (toggle, meets) = (local.shown.clone(), local.met.clone());
        let word = if shown { "Hide" } else { "Show" };
        let button = Pressable::new(format!("{word} password"), move |theme, state| {
            let color = if state.hovered {
                theme.foreground
            } else {
                theme.muted_foreground
            };
            Container::new()
                .height(28.0)
                .padding(EdgeInsets::symmetric(8.0, 0.0))
                .alignment(Alignment::CENTER)
                .child(Text::new(word).style(Theme::small(color)))
                .into()
        })
        .on_press(move || {
            toggle.set(!shown);
        });
        let field = Input::new(self.label.clone(), self.password.clone())
            .obscured(!shown)
            .trailing(SizedBox::new().width(52.0).child(button))
            .on_change(move |text| {
                meets.set(rules(&text));
            });
        let count = met.iter().filter(|met| **met).count();
        let word = Text::new(WORDS[count]).style(Theme::label(theme.foreground));
        let list = RULES
            .iter()
            .zip(met)
            .map(|((name, _), met)| requirement(theme, name, met));
        let list = Semantics::new(
            Column::new(list)
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .spacing(6.0),
        )
        .role(SemanticRole::List)
        .label("What it needs")
        .container(true)
        .explicit_child_nodes(true);
        Column::new([
            field.into(),
            bar(theme, count),
            Semantics::new(word).live_region(true).into(),
            list.into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(10.0)
        .into()
    }
}

fn rules(password: &str) -> [bool; 5] {
    RULES.map(|(_, rule)| rule(password))
}

fn requirement(theme: &Theme, name: &str, met: bool) -> Widget {
    let (glyph, color) = if met {
        (Glyph::Check, theme.foreground)
    } else {
        (Glyph::Close, theme.muted_foreground)
    };
    let line = Row::new([
        icon(glyph, 14.0, color),
        Text::new(name).style(Theme::small(color)).into(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(8.0);
    let state = if met { "met" } else { "not met" };
    Semantics::new(ExcludeSemantics::new(line))
        .role(SemanticRole::ListItem)
        .label(format!("{name}, {state}"))
        .into()
}

/// One part for each rule. The words below say the same.
fn bar(theme: &Theme, count: usize) -> Widget {
    let color = match count {
        0..=2 => theme.destructive,
        3 | 4 => mix(theme.destructive, theme.primary, 50),
        _ => theme.primary,
    };
    let parts = (0..RULES.len()).map(|part| {
        let fill = if part < count { color } else { theme.muted };
        Expanded::new(
            AnimatedContainer::new(Duration::from_millis(200))
                .height(5.0)
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border_radius(BorderRadius::circular(2.5)),
                ),
        )
    });
    Row::new(parts).spacing(4.0).into()
}

impl From<PasswordStrength> for Widget {
    fn from(value: PasswordStrength) -> Self {
        let password = value.password.clone();
        Self::with_mounted_value(
            move || Local {
                shown: Signal::new(false),
                met: Signal::new(rules(&password.text())),
            },
            move |local, context| value.build(local, &Theme::of(context)),
        )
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
