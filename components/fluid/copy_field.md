# Copy field

A value, such as a link, that is copied with one press.

```sh
cargo incular add fluid/copy_field
```

- Works with incular 0.1.6
- Also adds: icon, pressable, theme

## Usage

```rust
use crate::ui::{clipboard::Clipboard, fluid::copy_field::CopyField};
use incular::prelude::*;

pub fn preview() -> Widget {
    Builder::new(|context| {
        let clipboard = Clipboard::of(context);
        let field = CopyField::new(
            "Invite link",
            "https://example.com/join/7f3k",
            move |text| clipboard.write(text),
        );
        SizedBox::new().width(320.0).child(field).into()
    })
    .into()
}
```

## ui/fluid/copy_field.rs

```rust
//! A value, such as a link, that is copied with one press.

use super::super::{
    icon::{Glyph, icon},
    pressable::{Interaction, Pressable},
    theme::Theme,
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::rc::Rc;

/// The whole field is the button.
#[derive(Clone)]
pub struct CopyField {
    label: String,
    value: String,
    copy: Rc<dyn Fn(&str) -> bool>,
}

/// How the last press went.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Copied {
    Not,
    Yes,
    Failed,
}

impl CopyField {
    /// `copy` puts the text on the clipboard and returns whether that worked.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        value: impl Into<String>,
        copy: impl Fn(&str) -> bool + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            copy: Rc::new(copy),
        }
    }

    fn draw(&self, theme: &Theme, state: Interaction, copied: Copied) -> Widget {
        let (word, color) = match copied {
            Copied::Not => ("Copy", theme.foreground),
            Copied::Yes => ("Copied", theme.foreground),
            Copied::Failed => ("Failed", theme.destructive_text()),
        };
        let mut end = Vec::new();
        if copied == Copied::Yes {
            end.push(icon(Glyph::Check, 14.0, color));
        }
        end.push(Text::new(word).style(Theme::label(color)).into());
        let end = Row::new(end).main_axis_size(MainAxisSize::Min).spacing(6.0);
        let value = Text::new(self.value.clone())
            .style(Theme::text(theme.foreground))
            .max_lines(Some(1))
            .overflow(TextOverflow::Ellipsis);
        let fill = if state.hovered {
            theme.accent
        } else {
            theme.background
        };
        Container::new()
            .height(40.0)
            .padding(EdgeInsets::symmetric(12.0, 0.0))
            .decoration(
                BoxDecoration::new()
                    .color(fill)
                    .border(Border::new(1.0, theme.input))
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(Row::new([Widget::from(Expanded::new(value)), end.into()]).spacing(12.0))
            .into()
    }

    fn build(&self, copied: &Signal<Copied>, theme: &Theme) -> Widget {
        let (state, drawn, pressed, set) =
            (copied.get(), self.clone(), self.clone(), copied.clone());
        let name = match state {
            Copied::Not => format!("Copy {}", self.label),
            Copied::Yes => format!("{} copied", self.label),
            Copied::Failed => format!("{} could not be copied", self.label),
        };
        let value = self.value.clone();
        let button = Pressable::new(name, move |theme, interaction| {
            drawn.draw(theme, interaction, state)
        })
        .semantics(move |semantics| semantics.value(value.clone()).live_region(true))
        .on_press(move || {
            set.set(if (pressed.copy)(&pressed.value) {
                Copied::Yes
            } else {
                Copied::Failed
            });
        });
        // The next visit starts afresh.
        let leave = copied.clone();
        let button = MouseRegion::new(button).on_exit(move |_| {
            leave.set(Copied::Not);
        });
        let label = Text::new(self.label.clone()).style(Theme::label(theme.foreground));
        Column::new([Widget::from(ExcludeSemantics::new(label)), button.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(6.0)
            .into()
    }
}

impl From<CopyField> for Widget {
    fn from(value: CopyField) -> Self {
        Self::with_mounted_value(
            || Signal::new(Copied::Not),
            move |copied, context| value.build(copied, &Theme::of(context)),
        )
    }
}

// Adapted from Fluid Functionalism, <https://github.com/mickadesign/fluid-functionalism>, under the MIT License:
//
// Copyright (c) 2026 Micka Touillaud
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
