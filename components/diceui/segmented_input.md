# Segmented input

Fields joined to one, such as the parts of a colour or an address.

```sh
cargo incular add diceui/segmented_input
```

- Works with incular 0.1.6
- Also adds: input, theme

## Usage

```rust
use crate::ui::diceui::segmented_input::{Segment, SegmentedInput};
use incular::prelude::*;

pub fn preview() -> Widget {
    let parts = [("Red", "59"), ("Green", "130"), ("Blue", "246")];
    let parts = parts.map(|(name, value)| {
        Segment::new(name, TextEditingController::with_text(value)).placeholder("0")
    });
    let input = SegmentedInput::new("Colour", parts);
    SizedBox::new().width(260.0).child(input).into()
}
```

## Examples

### Different widths

```rust
use crate::ui::diceui::segmented_input::{Segment, SegmentedInput};
use incular::prelude::*;

pub fn widths() -> Widget {
    let empty = TextEditingController::new;
    let input = SegmentedInput::new(
        "Address",
        [
            Segment::new("Street", empty())
                .placeholder("Street")
                .flex(4),
            Segment::new("Number", empty()).placeholder("No.").flex(2),
        ],
    );
    SizedBox::new().width(300.0).child(input).into()
}
```

### Disabled

```rust
use crate::ui::diceui::segmented_input::{Segment, SegmentedInput};
use incular::prelude::*;

pub fn disabled() -> Widget {
    let parts = ["192", "168", "0", "1"];
    let parts = (1..).zip(parts).map(|(number, value)| {
        Segment::new(
            format!("Part {number}"),
            TextEditingController::with_text(value),
        )
    });
    let input = SegmentedInput::new("Server", parts).enabled(false);
    SizedBox::new().width(300.0).child(input).into()
}
```

## ui/diceui/segmented_input.rs

```rust
//! Fields joined to one, such as the parts of a colour or an address.

use super::super::{input::Input, theme::Theme};
use incular::{prelude::*, widgets::ExcludeSemantics};

/// One field of a [`SegmentedInput`].
#[derive(Clone)]
pub struct Segment {
    label: String,
    text: TextEditingController,
    placeholder: String,
    flex: u16,
}

impl Segment {
    #[must_use]
    pub fn new(label: impl Into<String>, text: TextEditingController) -> Self {
        Self {
            label: label.into(),
            text,
            placeholder: String::new(),
            flex: 1,
        }
    }

    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// How much of the width it gets, compared with the others.
    #[must_use]
    pub const fn flex(mut self, flex: u16) -> Self {
        self.flex = flex;
        self
    }
}

/// Left and Right go to the next field at the end of one.
#[derive(Clone)]
pub struct SegmentedInput {
    label: String,
    segments: Vec<Segment>,
    enabled: bool,
}

impl SegmentedInput {
    #[must_use]
    pub fn new(label: impl Into<String>, segments: impl IntoIterator<Item = Segment>) -> Self {
        Self {
            label: label.into(),
            segments: segments.into_iter().collect(),
            enabled: true,
        }
    }

    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    fn field(&self, nodes: &[FocusNode], at: usize) -> Option<Widget> {
        let segment = self.segments.get(at)?;
        let text = segment.text.clone();
        let next = nodes.get(at + 1).cloned();
        let back = at.checked_sub(1).and_then(|back| nodes.get(back)).cloned();
        let input = Input::new(
            format!("{}: {}", self.label, segment.label),
            segment.text.clone(),
        )
        .placeholder(segment.placeholder.clone())
        .enabled(self.enabled)
        .focus_node(nodes.get(at)?.clone())
        .on_key(move |event| {
            let selection = text.selection();
            let caret = selection.base == selection.extent;
            let to = match event.code {
                Code::ArrowRight if selection.extent == text.text().len() => &next,
                Code::ArrowLeft if selection.extent == 0 => &back,
                _ => return false,
            };
            let Some(to) = to.as_ref().filter(|_| caret) else {
                return false;
            };
            to.request_focus();
            true
        });
        Some(Expanded::new(input).flex(segment.flex.into()).into())
    }
}

impl From<SegmentedInput> for Widget {
    fn from(value: SegmentedInput) -> Self {
        let count = value.segments.len();
        Self::with_mounted_value(
            move || (0..count).map(|_| FocusNode::new()).collect::<Vec<_>>(),
            move |nodes, context| {
                let theme = Theme::of(context);
                let label = Text::new(value.label.clone()).style(Theme::label(theme.foreground));
                let fields = (0..value.segments.len()).filter_map(|at| value.field(nodes, at));
                let fields = Row::new(fields.collect::<Vec<Self>>()).spacing(4.0);
                Column::new([Self::from(ExcludeSemantics::new(label)), fields.into()])
                    .main_axis_size(MainAxisSize::Min)
                    .cross_axis_alignment(CrossAxisAlignment::Stretch)
                    .spacing(6.0)
                    .into()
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
