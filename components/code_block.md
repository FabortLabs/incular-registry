# Code block

Code in a monospace font, with an optional title and line numbers.

```sh
cargo incular add code_block
```

- Works with incular 0.1.6
- Also adds: separator, theme

## Usage

```rust
use crate::ui::code_block::CodeBlock;
use incular::prelude::*;

pub fn preview() -> Widget {
    CodeBlock::new("fn main() {\n    let name = \"world\";\n    println!(\"Hello, {name}!\");\n}")
        .title("src/main.rs")
        .line_numbers(true)
        .into()
}

/// Title
pub fn title() -> Widget {
    CodeBlock::new("[dependencies]\nincular = \"0.1.6\"")
        .title("Cargo.toml")
        .into()
}

/// Line numbers
pub fn line_numbers() -> Widget {
    CodeBlock::new("let count = Signal::new(0);\ncount.set(1);\ncount.get()")
        .line_numbers(true)
        .into()
}
```

## Examples

### Code only

```rust
use crate::ui::code_block::CodeBlock;
use incular::prelude::*;

pub fn plain() -> Widget {
    CodeBlock::new("cargo add incular").into()
}
```

### Title

```rust
use crate::ui::code_block::CodeBlock;
use incular::prelude::*;

pub fn title() -> Widget {
    CodeBlock::new("[dependencies]\nincular = \"0.1.6\"")
        .title("Cargo.toml")
        .into()
}
```

### Line numbers

```rust
use crate::ui::code_block::CodeBlock;
use incular::prelude::*;

pub fn line_numbers() -> Widget {
    CodeBlock::new("let count = Signal::new(0);\ncount.set(1);\ncount.get()")
        .line_numbers(true)
        .into()
}
```

## ui/code_block.rs

```rust
//! Code in a monospace font, with an optional title and line numbers.

use super::{separator::Separator, theme::Theme};
use incular::{prelude::*, widgets::ExcludeSemantics};

/// A box of code that fills the width it is given. Long lines wrap.
#[derive(Clone, Debug)]
pub struct CodeBlock {
    code: String,
    title: Option<String>,
    line_numbers: bool,
}

impl CodeBlock {
    #[must_use]
    pub fn new(code: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            title: None,
            line_numbers: false,
        }
    }

    /// A line above the code, usually a file name.
    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    #[must_use]
    pub fn line_numbers(mut self, show: bool) -> Self {
        self.line_numbers = show;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let title = self.title.as_ref().map(|title| {
            Text::new(title.clone())
                .style(Theme::small(theme.muted_foreground))
                .into()
        });
        let lines = self.code.lines().enumerate().map(|(index, line)| {
            let mut row: Vec<Widget> = Vec::new();
            if self.line_numbers {
                let number = Text::new((index + 1).to_string())
                    .style(code_style(theme.muted_foreground))
                    .align(TextAlign::Right);
                row.push(ExcludeSemantics::new(SizedBox::new().width(24.0).child(number)).into());
            }
            row.push(Expanded::new(Text::new(line).style(code_style(theme.foreground))).into());
            Row::new(row)
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .spacing(16.0)
        });
        // Code reads left to right in every language.
        let lines = Directionality::new(
            TextDirection::Ltr,
            Column::new(lines).main_axis_size(MainAxisSize::Min),
        );
        frame(theme, title, lines)
    }
}

/// The text style of code.
#[must_use]
pub fn code_style(color: Color) -> TextStyle {
    Theme::mono(Theme::text(color)).font_size(13.0)
}

/// The box around code, with an optional bar on top.
#[must_use]
pub fn frame(theme: &Theme, bar: Option<Widget>, body: impl Into<Widget>) -> Widget {
    let padded = |vertical: f32, child: Widget| {
        Container::new()
            .padding(EdgeInsets::symmetric(16.0, vertical))
            .child(child)
            .into()
    };
    let mut children: Vec<Widget> = Vec::new();
    if let Some(bar) = bar {
        children.push(padded(10.0, bar));
        children.push(Separator::horizontal().into());
    }
    children.push(padded(14.0, body.into()));
    Container::new()
        .decoration(
            BoxDecoration::new()
                .color(theme.card)
                .border(Border::new(1.0, theme.border))
                .border_radius(BorderRadius::circular(theme.radius)),
        )
        .child(
            Column::new(children)
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch),
        )
        .into()
}

impl From<CodeBlock> for Widget {
    fn from(value: CodeBlock) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}
```
