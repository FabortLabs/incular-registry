# Terminal

Commands and their output in a terminal window.

```sh
cargo incular add terminal
```

- Works with incular 0.1.6
- Also adds: code_block, theme

## Usage

```rust
use crate::ui::terminal::Terminal;
use incular::prelude::*;

pub fn preview() -> Widget {
    Terminal::new("hello")
        .command("cargo new hello")
        .output("Creating binary (application) `hello` package")
        .command("cargo run")
        .output("Compiling hello v0.1.0\nHello, world!")
        .into()
}
```

## ui/terminal.rs

```rust
//! Commands and their output in a terminal window.

use super::{
    code_block::{code_style, frame},
    theme::Theme,
};
use incular::{prelude::*, widgets::ExcludeSemantics};

#[derive(Clone, Debug)]
enum Line {
    Command(String),
    Output(String),
}

/// A picture of a terminal session, not one to type in. It fills the width
/// it is given.
#[derive(Clone, Debug)]
pub struct Terminal {
    title: String,
    lines: Vec<Line>,
}

impl Terminal {
    #[must_use]
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            lines: Vec::new(),
        }
    }

    /// Adds a command after a `$` prompt.
    #[must_use]
    pub fn command(mut self, command: impl Into<String>) -> Self {
        self.lines.push(Line::Command(command.into()));
        self
    }

    /// Adds what a command printed; it may have several lines.
    #[must_use]
    pub fn output(mut self, output: impl Into<String>) -> Self {
        self.lines.push(Line::Output(output.into()));
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let dot = || {
            Container::new().width(10.0).height(10.0).decoration(
                BoxDecoration::new()
                    .color(theme.border)
                    .border_radius(BorderRadius::circular(5.0)),
            )
        };
        let title = Text::new(self.title.clone())
            .style(Theme::small(theme.muted_foreground))
            .max_lines(Some(1));
        let bar = Row::new([
            Widget::from(
                Row::new([dot(), dot(), dot()])
                    .spacing(6.0)
                    .main_axis_size(MainAxisSize::Min),
            ),
            Expanded::new(title).into(),
        ])
        .spacing(12.0);
        let lines = self.lines.iter().map(|line| match line {
            Line::Command(command) => {
                let prompt = Text::new("$").style(code_style(theme.muted_foreground));
                let command = Text::new(command.clone())
                    .style(code_style(theme.card_foreground).font_weight(FontWeight::MEDIUM));
                Row::new([
                    Widget::from(ExcludeSemantics::new(prompt)),
                    Expanded::new(command).into(),
                ])
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .spacing(8.0)
                .into()
            }
            Line::Output(output) => Text::new(output.clone())
                .style(code_style(theme.muted_foreground))
                .into(),
        });
        let lines: Vec<Widget> = lines.collect();
        let body = Column::new(lines)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(2.0);
        // Commands read left to right in every language.
        frame(
            theme,
            Some(bar.into()),
            Directionality::new(TextDirection::Ltr, body),
        )
    }
}

impl From<Terminal> for Widget {
    fn from(value: Terminal) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}
```
