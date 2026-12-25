# Typography

Headings, paragraphs, quotes and inline code in matching styles.

```sh
cargo incular add typography
```

- Works with incular 0.1.6
- Also adds: theme

## Usage

```rust
use crate::ui::typography::Typography;
use incular::prelude::*;

pub fn preview() -> Widget {
    Column::new([
        Typography::heading(1, "Getting started"),
        Typography::lead("Everything you need for your first window."),
        Typography::heading(3, "Run the app"),
        Typography::paragraph("Type `cargo run` in the project's folder."),
        Typography::quote("Make it work, make it right, make it fast."),
        Typography::muted("Last updated in May."),
    ])
    .main_axis_size(MainAxisSize::Min)
    .cross_axis_alignment(CrossAxisAlignment::Start)
    .spacing(12.0)
    .into()
}

/// Lead
pub fn lead() -> Widget {
    Typography::lead("What the page is about, a little larger.").into()
}

/// Paragraph
///
/// Backticks mark code.
pub fn paragraph() -> Widget {
    Typography::paragraph("Run `cargo test` before you push. It takes a minute.").into()
}

/// Quote
pub fn quote() -> Widget {
    Typography::quote("Make it work, make it right, make it fast.").into()
}

/// Muted
pub fn muted() -> Widget {
    Typography::muted("Last updated in May.").into()
}
```

## Examples

### Headings

```rust
use crate::ui::typography::Typography;
use incular::prelude::*;

pub fn headings() -> Widget {
    Column::new([
        Typography::heading(1, "Heading 1"),
        Typography::heading(2, "Heading 2"),
        Typography::heading(3, "Heading 3"),
        Typography::heading(4, "Heading 4"),
    ])
    .main_axis_size(MainAxisSize::Min)
    .cross_axis_alignment(CrossAxisAlignment::Start)
    .spacing(12.0)
    .into()
}
```

### Lead

```rust
use crate::ui::typography::Typography;
use incular::prelude::*;

pub fn lead() -> Widget {
    Typography::lead("What the page is about, a little larger.").into()
}
```

### Paragraph

Backticks mark code.

```rust
use crate::ui::typography::Typography;
use incular::prelude::*;

pub fn paragraph() -> Widget {
    Typography::paragraph("Run `cargo test` before you push. It takes a minute.").into()
}
```

### Quote

```rust
use crate::ui::typography::Typography;
use incular::prelude::*;

pub fn quote() -> Widget {
    Typography::quote("Make it work, make it right, make it fast.").into()
}
```

### Muted

```rust
use crate::ui::typography::Typography;
use incular::prelude::*;

pub fn muted() -> Widget {
    Typography::muted("Last updated in May.").into()
}
```

## ui/typography.rs

```rust
//! Headings, paragraphs, quotes and inline code in matching styles.

use super::theme::Theme;
use incular::prelude::*;

/// How a piece of [`Typography`] looks.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Kind {
    Heading(u8),
    Lead,
    Paragraph,
    Muted,
    Quote,
}

/// A block of text.
#[derive(Clone, Debug)]
pub struct Typography {
    kind: Kind,
    text: String,
}

impl Typography {
    fn new(kind: Kind, text: impl Into<String>) -> Self {
        Self {
            kind,
            text: text.into(),
        }
    }

    /// `level` is 1 for the page's title to 4 for the smallest heading;
    /// others are clamped.
    #[must_use]
    pub fn heading(level: u8, text: impl Into<String>) -> Self {
        Self::new(Kind::Heading(level.clamp(1, 4)), text)
    }

    /// A larger, quieter paragraph under a title.
    #[must_use]
    pub fn lead(text: impl Into<String>) -> Self {
        Self::new(Kind::Lead, text)
    }

    /// Body text. Words between backticks, such as `` `cargo run` ``, show
    /// as code.
    #[must_use]
    pub fn paragraph(text: impl Into<String>) -> Self {
        Self::new(Kind::Paragraph, text)
    }

    #[must_use]
    pub fn muted(text: impl Into<String>) -> Self {
        Self::new(Kind::Muted, text)
    }

    #[must_use]
    pub fn quote(text: impl Into<String>) -> Self {
        Self::new(Kind::Quote, text)
    }

    fn build(&self, theme: &Theme) -> Widget {
        let text = |style: TextStyle| Text::new(self.text.clone()).style(style);
        let body = Theme::text(theme.foreground);
        match self.kind {
            Kind::Heading(level) => {
                let (size, height) = match level {
                    1 => (32.0, 40.0),
                    2 => (24.0, 32.0),
                    3 => (20.0, 28.0),
                    _ => (16.0, 24.0),
                };
                let style = Theme::title(theme.foreground)
                    .font_size(size)
                    .line_height_absolute(height);
                Semantics::new(text(style))
                    .header(true)
                    .heading_level(level)
                    .into()
            }
            Kind::Lead => text(
                Theme::text(theme.muted_foreground)
                    .font_size(18.0)
                    .line_height_absolute(26.0),
            )
            .into(),
            Kind::Paragraph => paragraph(theme, &self.text, body),
            Kind::Muted => text(Theme::text(theme.muted_foreground)).into(),
            Kind::Quote => Container::new()
                .padding(EdgeInsetsDirectional::only(16.0, 2.0, 0.0, 2.0))
                .decoration(
                    BoxDecoration::new().directional_border(BorderDirectional::only(
                        BorderSide::NONE,
                        BorderSide::new(theme.input, 2.0, BorderStyle::Solid),
                        BorderSide::NONE,
                        BorderSide::NONE,
                    )),
                )
                .child(text(body.font_style(FontStyle::Italic)))
                .into(),
        }
    }
}

fn paragraph(theme: &Theme, text: &str, style: TextStyle) -> Widget {
    let code = Theme::mono(style.clone())
        .font_size(13.0)
        .background_color(theme.muted);
    let pieces = pieces(text).into_iter().map(|(piece, is_code)| {
        let span = TextSpan::new(piece);
        if is_code {
            span.style(code.clone())
        } else {
            span
        }
    });
    Text::rich(TextSpan::empty().children(pieces))
        .style(style)
        .into()
}

/// Splits `text` at pairs of backticks: each piece, and whether it is code.
/// A backtick without a partner stays in the text.
#[must_use]
pub fn pieces(text: &str) -> Vec<(&str, bool)> {
    let mut pieces = Vec::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('`') {
        let Some((code, after)) = after.split_once('`') else {
            break;
        };
        pieces.extend([(before, false), (code, true)]);
        rest = after;
    }
    pieces.push((rest, false));
    pieces.retain(|(piece, _)| !piece.is_empty());
    pieces
}

impl From<Typography> for Widget {
    fn from(value: Typography) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}
```
