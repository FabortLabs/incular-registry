# Quest log

A list of quests and how far each one is.

```sh
cargo incular add eightbit/quest_log
```

- Works with incular 0.1.6
- Also adds: eightbit/badge, eightbit/pixel, theme

## Usage

```rust
use crate::ui::eightbit::quest_log::{Quest, QuestLog, QuestStatus};
use incular::prelude::*;

pub fn preview() -> Widget {
    QuestLog::new(
        "QUESTS",
        [
            Quest::new("Slay the dragon", "It sleeps at noon.", QuestStatus::Active),
            Quest::new("Find the key", "Under the mill.", QuestStatus::Completed),
            Quest::new("Meet the king", "Needs level 10.", QuestStatus::Pending),
        ],
    )
    .into()
}
```

## ui/eightbit/quest_log.rs

```rust
//! A list of quests and how far each one is.

use super::{
    super::theme::{Theme, hex},
    badge::Badge,
    pixel::{frame, lettering},
};
use incular::prelude::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum QuestStatus {
    Active,
    Completed,
    Pending,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Quest {
    title: String,
    description: String,
    status: QuestStatus,
}

impl Quest {
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        description: impl Into<String>,
        status: QuestStatus,
    ) -> Self {
        Self {
            title: title.into(),
            description: description.into(),
            status,
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        let (name, fill, text) = match self.status {
            QuestStatus::Active => ("Active", hex(0xfa_cc_15), Color::BLACK),
            QuestStatus::Completed => ("Done", hex(0x15_80_3d), Color::WHITE),
            QuestStatus::Pending => ("Pending", theme.secondary, theme.secondary_foreground),
        };
        let mut title = lettering(theme.card_foreground, 13.0);
        if self.status == QuestStatus::Completed {
            title = title.decoration(TextDecoration::LINE_THROUGH);
        }
        let texts = Column::new([
            Text::new(self.title.clone()).style(title),
            Text::new(self.description.clone()).style(
                lettering(theme.muted_foreground, 12.0)
                    .font_weight(FontWeight::NORMAL)
                    .line_height_absolute(18.0),
            ),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(4.0);
        Row::new([
            Widget::from(Expanded::new(texts)),
            Badge::new(name).colors(fill, text).into(),
        ])
        .spacing(12.0)
        .into()
    }
}

#[derive(Clone, Debug)]
pub struct QuestLog {
    title: String,
    quests: Vec<Quest>,
}

impl QuestLog {
    #[must_use]
    pub fn new(title: impl Into<String>, quests: impl IntoIterator<Item = Quest>) -> Self {
        Self {
            title: title.into(),
            quests: quests.into_iter().collect(),
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        let mut lines: Vec<Widget> = vec![
            Text::new(self.title.clone())
                .style(lettering(theme.card_foreground, 16.0))
                .into(),
        ];
        lines.extend(self.quests.iter().map(|quest| quest.build(theme)));
        let content = Column::new(lines)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(16.0);
        frame(
            Padding::new(EdgeInsets::all(16.0), content),
            theme.card,
            theme.foreground,
        )
    }
}

impl From<QuestLog> for Widget {
    fn from(value: QuestLog) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
