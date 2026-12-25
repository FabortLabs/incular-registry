# Inline edit

Changes to a text, each to be kept or taken back where it stands.

```sh
cargo incular add kokonutui/inline_edit
```

- Works with incular 0.1.6
- Also adds: button, icon, pressable, theme

## Usage

```rust
use crate::ui::kokonutui::inline_edit::{EditPart, InlineEdit};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || {
            Signal::new(vec![
                EditPart::same("We"),
                EditPart::change("are of the opinion", "think"),
                EditPart::same("that the ferry should run"),
                EditPart::change("", "twice"),
                EditPart::same("on Sundays"),
                EditPart::change("as well, too", "as well"),
                EditPart::same(", at least in summer."),
            ])
        },
        |parts, _| {
            SizedBox::new()
                .width(400.0)
                .child(InlineEdit::new(parts.clone()))
                .into()
        },
    )
}
```

## ui/kokonutui/inline_edit.rs

```rust
//! Changes to a text, each to be kept or taken back where it stands.

use super::super::{
    button::{Button, ButtonSize, ButtonVariant},
    icon::{Glyph, icon},
    pressable::Pressable,
    theme::{Theme, hex, mix},
};
use incular::{prelude::*, text::TextDecoration, widgets::ExcludeSemantics};

/// A part of the text.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EditPart {
    Same(String),
    /// Words before and after. Either can be empty.
    Change {
        before: String,
        after: String,
    },
}

impl EditPart {
    #[must_use]
    pub fn same(text: impl Into<String>) -> Self {
        Self::Same(text.into())
    }

    #[must_use]
    pub fn change(before: impl Into<String>, after: impl Into<String>) -> Self {
        Self::Change {
            before: before.into(),
            after: after.into(),
        }
    }
}

/// `changes` as one text, with each change kept or not.
#[must_use]
pub fn settled(parts: &[EditPart], keep: bool) -> String {
    let words = parts.iter().map(|part| match part {
        EditPart::Same(text) => text,
        EditPart::Change { before, after } => {
            if keep {
                after
            } else {
                before
            }
        }
    });
    let words: Vec<&str> = words
        .map(|part| part.trim())
        .filter(|part| !part.is_empty())
        .collect();
    words.join(" ")
}

/// Press a change to choose for it alone, or choose for all at once.
#[derive(Clone)]
pub struct InlineEdit {
    parts: Signal<Vec<EditPart>>,
}

impl InlineEdit {
    #[must_use]
    pub const fn new(parts: Signal<Vec<EditPart>>) -> Self {
        Self { parts }
    }

    fn settle(&self, index: usize, keep: bool) {
        self.parts.update(|parts| {
            if let Some(part) = parts.get_mut(index) {
                *part = EditPart::Same(settled(std::slice::from_ref(part), keep));
            }
        });
    }

    fn words(text: &str, style: &TextStyle) -> Vec<Widget> {
        let words = text.split_whitespace();
        words
            .map(|word| Text::new(word).style(style.clone()).into())
            .collect()
    }

    fn change(
        &self,
        index: usize,
        before: &str,
        after: &str,
        open: &Signal<Option<usize>>,
    ) -> Vec<Widget> {
        let here = open.get() == Some(index);
        let toggle = open.clone();
        let label = match (before, after) {
            ("", after) => format!("Added {after}"),
            (before, "") => format!("Removed {before}"),
            (before, after) => format!("{before} became {after}"),
        };
        let (before, after) = (before.to_owned(), after.to_owned());
        let words = Pressable::new(label.clone(), move |theme, state| {
            let part = |text: &str, tint: Color, gone: bool| {
                let strong = if here || state.hovered { 32 } else { 16 };
                let ink = if gone {
                    theme.muted_foreground
                } else {
                    theme.foreground
                };
                let style = Theme::text(ink);
                let style = if gone {
                    style.decoration(TextDecoration::LINE_THROUGH)
                } else {
                    style
                };
                Container::new()
                    .padding(EdgeInsets::symmetric(4.0, 2.0))
                    .decoration(
                        BoxDecoration::new()
                            .color(mix(theme.background, tint, strong))
                            .border_radius(BorderRadius::circular(4.0)),
                    )
                    .child(Text::new(text).style(style))
            };
            let parts = [
                (!before.is_empty()).then(|| part(&before, hex(0x00ef_4444), true)),
                (!after.is_empty()).then(|| part(&after, hex(0x0022_c55e), false)),
            ];
            let parts = Wrap::new(parts.into_iter().flatten())
                .spacing(2.0)
                .run_spacing(2.0);
            ExcludeSemantics::new(parts).into()
        })
        .radius(4.0)
        .semantics(move |semantics| semantics.expanded(here))
        .on_press(move || {
            toggle.set((!here).then_some(index));
        });
        let mut all = vec![words.into()];
        if here {
            for (verb, glyph, keep) in [
                ("Keep", Glyph::Check, true),
                ("Take back", Glyph::Close, false),
            ] {
                let (value, close) = (self.clone(), open.clone());
                let button = Button::icon(format!("{verb}: {label}"), move |color| {
                    icon(glyph, 14.0, color)
                });
                let button = button.variant(ButtonVariant::Outline).on_press(move || {
                    close.set(None);
                    value.settle(index, keep);
                });
                all.push(button.into());
            }
        }
        all
    }

    fn build(&self, open: &Signal<Option<usize>>, theme: &Theme) -> Widget {
        let parts = self.parts.get();
        let style = Theme::text(theme.foreground);
        let words = parts
            .iter()
            .enumerate()
            .flat_map(|(index, part)| match part {
                EditPart::Same(text) => Self::words(text, &style),
                EditPart::Change { before, after } => self.change(index, before, after, open),
            });
        let text = Wrap::new(words)
            .spacing(4.0)
            .run_spacing(4.0)
            .cross_axis_alignment(WrapCrossAlignment::Center);
        let changes = parts.iter();
        let changes = changes.filter(|part| matches!(part, EditPart::Change { .. }));
        let count = changes.count();
        let said = match count {
            0 => "No changes left".to_owned(),
            1 => "1 change".to_owned(),
            count => format!("{count} changes"),
        };
        let said = Text::new(said).style(Theme::small(theme.muted_foreground));
        let said = Semantics::new(said).live_region(true);
        let all = |label: &str, keep: bool| {
            let (parts, close) = (self.parts.clone(), open.clone());
            let variant = if keep {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Outline
            };
            Button::new(label)
                .variant(variant)
                .size(ButtonSize::Small)
                .enabled(count > 0)
                .on_press(move || {
                    close.set(None);
                    parts.update(|parts| *parts = vec![EditPart::Same(settled(parts, keep))]);
                })
        };
        let foot = Row::new([
            Widget::from(Expanded::new(said)),
            all("Take all back", false).into(),
            all("Keep all", true).into(),
        ])
        .spacing(8.0);
        Column::new([Widget::from(text), foot.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(14.0)
            .into()
    }
}

impl From<InlineEdit> for Widget {
    fn from(value: InlineEdit) -> Self {
        Self::with_mounted_value(
            || Signal::new(None),
            move |open, context| value.build(open, &Theme::of(context)),
        )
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
