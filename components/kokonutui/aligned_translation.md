# Aligned translation

A sentence and its translation, with the parts that mean the same.

```sh
cargo incular add kokonutui/aligned_translation
```

- Works with incular 0.1.6
- Also adds: pointer, pressable, theme, toggle_group

## Usage

```rust
use crate::ui::kokonutui::aligned_translation::{AlignedTranslation, Translation};
use incular::prelude::*;

pub fn preview() -> Widget {
    let source = ["Could we", "move", "dinner", "to eight", "tomorrow?"];
    let translations = [
        Translation::new(
            "German",
            [
                ("Könnten wir", 0),
                ("das Abendessen", 2),
                ("morgen", 4),
                ("auf acht", 3),
                ("verschieben?", 1),
            ],
        ),
        Translation::new(
            "French",
            [
                ("Pourrait-on", 0),
                ("décaler", 1),
                ("le dîner", 2),
                ("de demain", 4),
                ("à vingt heures ?", 3),
            ],
        ),
    ];
    SizedBox::new()
        .width(380.0)
        .child(AlignedTranslation::new(source, translations))
        .into()
}
```

## ui/kokonutui/aligned_translation.rs

```rust
//! A sentence and its translation, with the parts that mean the same.

use super::super::{
    pointer::Shown,
    pressable::Pressable,
    theme::{Theme, hex, mix},
    toggle_group::{ToggleGroup, ToggleItem},
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::rc::Rc;

/// The sentence in another language.
#[derive(Clone, Debug)]
pub struct Translation {
    language: String,
    /// Each with the number of the part of the source that it stands for.
    parts: Vec<(String, usize)>,
}

impl Translation {
    /// Each of the `parts`, in their order in this language, has the number of
    /// the part of the source that it stands for.
    #[must_use]
    pub fn new(
        language: impl Into<String>,
        parts: impl IntoIterator<Item = (impl Into<String>, usize)>,
    ) -> Self {
        let parts = parts.into_iter();
        Self {
            language: language.into(),
            parts: parts.map(|(part, source)| (part.into(), source)).collect(),
        }
    }
}

/// Point at a part, or press it, to see its other half.
#[derive(Clone)]
pub struct AlignedTranslation {
    source: Rc<[String]>,
    translations: Rc<[Translation]>,
}

struct Local {
    language: Signal<Option<usize>>,
    at: Shown,
}

const COLORS: [Color; 5] = [
    hex(0x00f5_9e0b),
    hex(0x0010_b981),
    hex(0x003b_82f6),
    hex(0x00ec_4899),
    hex(0x008b_5cf6),
];

impl AlignedTranslation {
    #[must_use]
    pub fn new(
        source: impl IntoIterator<Item = impl Into<String>>,
        translations: impl IntoIterator<Item = Translation>,
    ) -> Self {
        Self {
            source: source.into_iter().map(Into::into).collect(),
            translations: translations.into_iter().collect(),
        }
    }

    /// The parts of a sentence, each with its text and number, and those that
    /// they stand for.
    fn sentence(
        at: &Shown,
        parts: impl Iterator<Item = (String, usize, String)>,
        large: bool,
    ) -> Widget {
        let here = at.get();
        let parts = parts.map(|(part, number, other)| {
            let on = here == Some(number);
            let color = COLORS[number % COLORS.len()];
            let word = part.clone();
            let part = Pressable::new(part, move |theme, _| {
                let ink = match here {
                    Some(_) if !on => theme.muted_foreground,
                    _ => theme.foreground,
                };
                let style = Theme::text(ink).font_size(if large { 20.0 } else { 15.0 });
                let fill = mix(theme.background, color, if on { 28 } else { 0 });
                let word = Container::new()
                    .padding(EdgeInsets::symmetric(5.0, 3.0))
                    .decoration(
                        BoxDecoration::new()
                            .color(fill)
                            .border_radius(BorderRadius::circular(5.0)),
                    )
                    .child(Text::new(word.clone()).style(style));
                ExcludeSemantics::new(word).into()
            })
            .radius(5.0)
            .semantics(move |semantics| semantics.toggled(on).description(other.clone()));
            let press = at.clone();
            let part = part.on_press(move || {
                press.press(number);
            });
            at.watch(number, part)
        });
        Wrap::new(parts).run_spacing(2.0).into()
    }

    fn build(&self, local: &Local, theme: &Theme) -> Widget {
        let language = local.language.get().unwrap_or(0);
        let Some(translation) = self.translations.get(language) else {
            return SizedBox::shrink().into();
        };
        let source = self.source.iter().enumerate().map(|(index, part)| {
            let others = translation.parts.iter().filter(|(_, own)| *own == index);
            let others: Vec<&str> = others.map(|(part, _)| part.as_str()).collect();
            (part.clone(), index, others.join(" "))
        });
        let translated = translation.parts.iter().map(|(part, own)| {
            let source = self.source.get(*own).cloned().unwrap_or_default();
            (part.clone(), *own, source)
        });
        let languages = self.translations.iter().enumerate();
        let languages =
            languages.map(|(index, language)| ToggleItem::new(index, language.language.clone()));
        let languages = ToggleGroup::single("Language", local.language.clone(), languages);
        let line = Container::new().height(1.0).color(theme.border);
        Column::new([
            Align::new(Alignment::CENTER_LEFT, languages)
                .height_factor(1.0)
                .into(),
            Self::sentence(&local.at, source, false),
            line.into(),
            Self::sentence(&local.at, translated, true),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(12.0)
        .into()
    }
}

impl From<AlignedTranslation> for Widget {
    fn from(value: AlignedTranslation) -> Self {
        let local = || Local {
            language: Signal::new(Some(0)),
            at: Shown::default(),
        };
        Self::with_mounted_value(local, move |local, context| {
            value.build(local, &Theme::of(context))
        })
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
