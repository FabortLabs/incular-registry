# Pull quote

What somebody said, between large quotation marks, with who they are.

```sh
cargo incular add ncdai/pull_quote
```

- Works with incular 0.1.6
- Also adds: avatar, theme

## Usage

```rust
use crate::ui::ncdai::pull_quote::PullQuote;
use incular::prelude::*;

pub fn preview() -> Widget {
    let quote = PullQuote::new(
        "It took an afternoon to replace what we had been patching for two years.",
        "Ines Duarte",
        "Runs a small print shop",
    );
    SizedBox::new().width(380.0).child(quote).into()
}
```

## ui/ncdai/pull_quote.rs

```rust
//! What somebody said, between large quotation marks, with who they are.

use super::super::{avatar::Avatar, theme::Theme};
use incular::{prelude::*, widgets::ExcludeSemantics};

#[derive(Clone, Debug)]
pub struct PullQuote {
    quote: String,
    name: String,
    about: String,
    marks: (String, String),
}

impl PullQuote {
    /// `about` is a line about the person, such as their work.
    #[must_use]
    pub fn new(
        quote: impl Into<String>,
        name: impl Into<String>,
        about: impl Into<String>,
    ) -> Self {
        Self {
            quote: quote.into(),
            name: name.into(),
            about: about.into(),
            marks: ("“".into(), "”".into()),
        }
    }

    /// The quotation marks of another language.
    #[must_use]
    pub fn marks(mut self, open: impl Into<String>, close: impl Into<String>) -> Self {
        self.marks = (open.into(), close.into());
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let quote = TextStyle::new()
            .font_size(20.0)
            .line_height_absolute(30.0)
            .font_weight(FontWeight::MEDIUM)
            .color(theme.foreground);
        let mark = quote.clone().color(theme.muted_foreground);
        let words = RichText::new(TextSpan::empty().style(quote.clone()).children([
            TextSpan::new(self.marks.0.clone()).style(mark.clone()),
            TextSpan::new(self.quote.clone()).style(quote),
            TextSpan::new(self.marks.1.clone()).style(mark),
        ]));
        let who = Column::new([
            Text::new(self.name.clone()).style(Theme::label(theme.foreground)),
            Text::new(self.about.clone()).style(Theme::small(theme.muted_foreground)),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(2.0);
        let face = ExcludeSemantics::new(Avatar::new(self.name.clone()).size(36.0));
        let author = Row::new([Widget::from(face), Flexible::new(who).into()]).spacing(12.0);
        Column::new([Widget::from(words), author.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(20.0)
            .into()
    }
}

impl From<PullQuote> for Widget {
    fn from(value: PullQuote) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Chanhdai, <https://github.com/ncdai/chanhdai.com>, under the MIT License:
//
// Copyright (c) 2026 Chánh Đại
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
