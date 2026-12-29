# Markdown

Text written in Markdown, such as the answer of a model.

```sh
cargo incular add promptkit/markdown
```

- Works with incular 0.1.6
- Also adds: clipboard, code_block, icon, pressable, promptkit/markdown_blocks, separator, table, theme

## Usage

```rust
use crate::ui::{promptkit::markdown::Markdown, theme::Theme};
use incular::{prelude::*, widgets::BuildContext};

pub fn preview() -> Widget {
    show(
        "\
## Sourdough for beginners

You need **three things**: flour, water and *time*. Keep it all in a \
`glass jar` and read [the long guide](https://example.com/guide) first.

1. Mix 500 g of flour with 350 g of water.
2. Wait for ~~an hour~~ two hours.
3. Add the starter:
   - 100 g on warm days
   - 150 g on cold ones

> Bread is patient. So should you be.",
    )
}

fn show(text: &str) -> Widget {
    let text = Markdown::new(text).on_link(|_| {});
    let text = SizedBox::new().width(420.0).child(text);
    Builder::new(move |context: &BuildContext<'_>| {
        Container::new()
            .padding(EdgeInsets::all(20.0))
            .color(Theme::of(context).background)
            .child(text.clone())
            .into()
    })
    .into()
}
```

## Examples

### Code

```rust
use crate::ui::{promptkit::markdown::Markdown, theme::Theme};
use incular::{prelude::*, widgets::BuildContext};

pub fn code() -> Widget {
    show(
        "\
Call `area` with both sides:

```rust
fn area(width: f32, height: f32) -> f32 {
    width * height
}
```

It returns the size in **square meters**.",
    )
}

fn show(text: &str) -> Widget {
    let text = Markdown::new(text).on_link(|_| {});
    let text = SizedBox::new().width(420.0).child(text);
    Builder::new(move |context: &BuildContext<'_>| {
        Container::new()
            .padding(EdgeInsets::all(20.0))
            .color(Theme::of(context).background)
            .child(text.clone())
            .into()
    })
    .into()
}
```

### Table and tasks

```rust
use crate::ui::{promptkit::markdown::Markdown, theme::Theme};
use incular::{prelude::*, widgets::BuildContext};

pub fn table() -> Widget {
    show(
        "\
### What is left

| Room | Color | Hours |
|:-----|:------|------:|
| Kitchen | *Sage* | 6 |
| Hall | **White** | 3 |

- [x] Buy brushes
- [ ] Cover the floor

---

Ask again [tomorrow](https://example.com/plan).",
    )
}

fn show(text: &str) -> Widget {
    let text = Markdown::new(text).on_link(|_| {});
    let text = SizedBox::new().width(420.0).child(text);
    Builder::new(move |context: &BuildContext<'_>| {
        Container::new()
            .padding(EdgeInsets::all(20.0))
            .color(Theme::of(context).background)
            .child(text.clone())
            .into()
    })
    .into()
}
```

## ui/promptkit/markdown.rs

```rust
//! Text written in Markdown, such as the answer of a model.

use super::{
    super::{
        clipboard::Clipboard,
        code_block::{code_style, frame},
        icon::{Glyph, icon},
        pressable::Pressable,
        separator::Separator,
        table::{Table, TableCell, TableColumn},
        theme::Theme,
    },
    markdown_blocks::{Block, ListEntry, Pieces, blocks},
};
use incular::{
    prelude::*,
    text::{RichText, TextSpan, TextSpanGesture, TextSpanGestureKind},
    widgets::{BuildContext, ExcludeSemantics},
};
use std::{rc::Rc, sync::Arc};

type Follow = Arc<dyn Fn(&str) + Send + Sync>;

/// It knows headings, lists, tasks, quotes, tables, code and links. It fills
/// the width it is given, and can be shown again and again while its text is
/// still coming in.
///
/// To copy code, the app needs a [`Clipboard::scope`].
#[derive(Clone)]
pub struct Markdown {
    blocks: Rc<[Block]>,
    follow: Option<Follow>,
    size: f32,
}

impl Markdown {
    #[must_use]
    pub fn new(text: impl AsRef<str>) -> Self {
        Self {
            blocks: blocks(text.as_ref()).into(),
            follow: None,
            size: 14.0,
        }
    }

    /// Called with the address of a link that the user follows. Without it,
    /// links are only underlined.
    ///
    /// With the keyboard, a paragraph that has links takes the focus. The
    /// arrows go from one to the next, and Enter follows it.
    #[must_use]
    pub fn on_link(mut self, follow: impl Fn(&str) + Send + Sync + 'static) -> Self {
        self.follow = Some(Arc::new(follow));
        self
    }

    /// The font size of paragraphs. Defaults to 14.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    fn style(&self, theme: &Theme) -> TextStyle {
        Theme::text(theme.foreground)
            .font_size(self.size)
            .line_height_absolute(self.size * 1.6)
    }

    fn stack(&self, theme: &Theme, blocks: &[Block], spacing: f32) -> Widget {
        let blocks = blocks.iter().map(|block| self.block(theme, block));
        Column::new(blocks)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(spacing)
            .into()
    }

    fn block(&self, theme: &Theme, block: &Block) -> Widget {
        let body = self.style(theme);
        match block {
            Block::Heading(level, pieces) => {
                let scale = match level {
                    1 => 1.7,
                    2 => 1.4,
                    3 => 1.2,
                    _ => 1.0,
                };
                let size = self.size * scale;
                let style = Theme::title(theme.foreground)
                    .font_size(size)
                    .line_height_absolute(size * 1.35);
                let heading = Semantics::new(self.text(theme, pieces, &style))
                    .header(true)
                    .heading_level(*level);
                Padding::new(EdgeInsets::only(0.0, 6.0, 0.0, 0.0), heading).into()
            }
            Block::Paragraph(pieces) => self.text(theme, pieces, &body),
            Block::Code { language, text } => code(theme, language, text),
            Block::Quote(blocks) => {
                let line = BorderSide::solid(theme.input, 3.0);
                let none = BorderSide::NONE;
                Container::new()
                    .padding(EdgeInsetsDirectional::only(14.0, 2.0, 0.0, 2.0))
                    .decoration(
                        BoxDecoration::new()
                            .directional_border(BorderDirectional::only(none, line, none, none)),
                    )
                    .child(self.stack(theme, blocks, 8.0))
                    .into()
            }
            Block::List { start, entries } => self.list(theme, *start, entries),
            Block::Table { head, at_end, rows } => {
                let small = body.font_size(self.size - 1.0);
                let columns = head.iter().zip(at_end).map(|(name, at_end)| {
                    let name: String = name.iter().map(|piece| piece.text.as_str()).collect();
                    let column = TableColumn::new(name);
                    if *at_end { column.align_end() } else { column }
                });
                let table = Table::new("Table", columns);
                let table = rows.iter().fold(table, |table, row| {
                    let cells = row.iter();
                    table.row(cells.map(|cell| TableCell::Widget(self.text(theme, cell, &small))))
                });
                table.into()
            }
            Block::Rule => Separator::horizontal().into(),
        }
    }

    fn list(&self, theme: &Theme, start: Option<u64>, entries: &[ListEntry]) -> Widget {
        let height = self.size * 1.6;
        let rows = entries.iter().zip(start.unwrap_or(0)..);
        let rows = rows.map(|(entry, number)| {
            let (mark, told) = match (entry.done, start) {
                (Some(done), _) => {
                    let told = if done { "Done" } else { "To do" };
                    (tick(theme, done), Some(told.to_owned()))
                }
                (None, Some(_)) => {
                    let text = format!("{number}.");
                    let style = self.style(theme).color(theme.muted_foreground);
                    let mark = Text::new(text.clone()).style(style).max_lines(Some(1));
                    (mark.into(), Some(text))
                }
                (None, None) => (dot(theme), None),
            };
            let mark = Container::new()
                .constraints(Constraints::new(24.0, f32::INFINITY, height, height))
                .child(Align::new(
                    AlignmentDirectional::CENTER_START,
                    ExcludeSemantics::new(mark),
                ));
            let mark = Row::new([mark]).main_axis_size(MainAxisSize::Min);
            let mark: Widget = match told {
                Some(told) => Semantics::new(mark).label(told).into(),
                None => mark.into(),
            };
            let content = self.stack(theme, &entry.blocks, 6.0);
            let row = Row::new([mark, Expanded::new(content).into()])
                .cross_axis_alignment(CrossAxisAlignment::Start);
            Semantics::new(row).role(SemanticRole::ListItem)
        });
        let rows = Column::new(rows)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(4.0);
        Semantics::new(rows)
            .role(SemanticRole::List)
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }

    /// The pieces as one text, which takes the focus if it has links.
    fn text(&self, theme: &Theme, pieces: &Pieces, style: &TextStyle) -> Widget {
        let mut links: Vec<Rc<str>> = Vec::new();
        let mut last = None;
        for piece in pieces {
            // A link of several pieces is one stop.
            if piece.link != last {
                links.extend(piece.link.clone());
                last.clone_from(&piece.link);
            }
        }
        let Some(follow) = self.follow.clone().filter(|_| !links.is_empty()) else {
            return spans(theme, pieces, style, None, None);
        };
        let (theme, pieces, style) = (*theme, pieces.clone(), style.clone());
        let links: Rc<[Rc<str>]> = links.into();
        Widget::with_mounted_value(
            || Signal::new(None),
            move |chosen: &Signal<Option<usize>>, _| {
                let text = spans(&theme, &pieces, &style, Some(&follow), chosen.get());
                let (own, keys) = (chosen.clone(), chosen.clone());
                let (links, follow) = (links.clone(), follow.clone());
                Focus::new(text)
                    .on_focus_change(move |focused| {
                        own.set(focused.then_some(0));
                    })
                    .on_key_event(move |_, event| {
                        let Some(at) = keys.get_untracked().filter(|_| event.state.is_down())
                        else {
                            return KeyEventResult::Ignored;
                        };
                        let to = match event.code {
                            Code::ArrowLeft | Code::ArrowUp => at.checked_sub(1),
                            Code::ArrowRight | Code::ArrowDown => Some(at + 1),
                            Code::Enter | Code::NumpadEnter => {
                                if let Some(link) = links.get(at) {
                                    follow(link);
                                }
                                return KeyEventResult::Handled;
                            }
                            _ => return KeyEventResult::Ignored,
                        };
                        // Past the last, the arrows scroll again.
                        let Some(to) = to.filter(|to| *to < links.len()) else {
                            return KeyEventResult::Ignored;
                        };
                        keys.set(Some(to));
                        KeyEventResult::Handled
                    })
                    .into()
            },
        )
    }
}

/// `chosen` is the link that has the focus, counted from 0.
fn spans(
    theme: &Theme,
    pieces: &Pieces,
    style: &TextStyle,
    follow: Option<&Follow>,
    chosen: Option<usize>,
) -> Widget {
    let mut links = 0;
    let mut last = None;
    let pieces = pieces.iter().map(|piece| {
        let mut own = style.clone();
        if piece.code {
            own = Theme::mono(own).background_color(theme.muted);
        }
        if piece.strong {
            own = own.font_weight(FontWeight::SEMI_BOLD);
        }
        if piece.emphasis {
            own = own.font_style(FontStyle::Italic);
        }
        if piece.struck {
            own = own.decoration(TextDecoration::LINE_THROUGH);
        }
        let Some(link) = &piece.link else {
            last = None;
            return TextSpan::new(piece.text.clone()).style(own);
        };
        if last.as_ref() != Some(link) {
            links += 1;
            last = Some(link.clone());
        }
        own = own.decoration(TextDecoration::UNDERLINE);
        if chosen.is_some_and(|chosen| chosen + 1 == links) {
            own = own.background_color(theme.accent).color(theme.ring);
        }
        let span = TextSpan::new(piece.text.clone()).style(own);
        let Some(follow) = follow.cloned() else {
            return span;
        };
        let link: Arc<str> = link.as_ref().into();
        let tapped = TextSpanGesture::new(TextSpanGestureKind::Tap, move || follow(&link));
        span.recognizer(tapped).mouse_cursor(MouseCursor::Click)
    });
    let pieces: Vec<TextSpan> = pieces.collect();
    RichText::new(TextSpan::empty().style(style.clone()).children(pieces)).into()
}

fn dot(theme: &Theme) -> Widget {
    let dot = Container::new().width(5.0).height(5.0).decoration(
        BoxDecoration::new()
            .color(theme.muted_foreground)
            .border_radius(BorderRadius::circular(2.5)),
    );
    Padding::new(EdgeInsetsDirectional::only(4.0, 0.0, 0.0, 0.0), dot).into()
}

fn tick(theme: &Theme, done: bool) -> Widget {
    const SIZE: f32 = 15.0;
    let (fill, line) = if done {
        (theme.primary, theme.primary)
    } else {
        (theme.background, theme.input)
    };
    let mark = done.then(|| icon(Glyph::Check, 11.0, theme.primary_foreground));
    let mark = mark.unwrap_or_else(|| SizedBox::new().into());
    Container::new()
        .width(SIZE)
        .height(SIZE)
        .alignment(Alignment::CENTER)
        .decoration(
            BoxDecoration::new()
                .color(fill)
                .border(Border::new(1.0, line))
                .border_radius(BorderRadius::circular(4.0)),
        )
        .child(mark)
        .into()
}

/// Code under its language and a button that copies it.
fn code(theme: &Theme, language: &str, text: &str) -> Widget {
    let (language, text): (Rc<str>, Rc<str>) = (language.into(), text.into());
    let theme = *theme;
    Widget::with_mounted_value(
        || Signal::new(false),
        move |copied, context: &BuildContext<'_>| {
            let clipboard = Clipboard::of(context);
            let name = if copied.get() { "Copied" } else { "Copy" };
            let button = Pressable::new(name, move |theme, state| {
                let color = if state.hovered {
                    theme.foreground
                } else {
                    theme.muted_foreground
                };
                SizedBox::new()
                    .width(48.0)
                    .height(24.0)
                    .child(Align::new(
                        AlignmentDirectional::CENTER_END,
                        Text::new(name).style(Theme::small(color)),
                    ))
                    .into()
            })
            .radius(4.0)
            .on_press({
                let (copied, text) = (copied.clone(), text.clone());
                move || {
                    copied.set(clipboard.write(&text));
                }
            });
            let language = Text::new(language.to_string())
                .style(Theme::small(theme.muted_foreground))
                .max_lines(Some(1));
            let bar = Row::new([Widget::from(Expanded::new(language)), button.into()]);
            let lines = Text::new(text.to_string()).style(code_style(theme.foreground));
            let block = frame(&theme, Some(bar.into()), lines);
            // The next visit starts afresh.
            let copied = copied.clone();
            MouseRegion::new(block)
                .on_exit(move |_| {
                    copied.set(false);
                })
                .into()
        },
    )
}

impl From<Markdown> for Widget {
    fn from(value: Markdown) -> Self {
        Builder::new(move |context| value.stack(&Theme::of(context), &value.blocks, 12.0)).into()
    }
}

// Adapted from Prompt Kit, <https://github.com/ibelick/prompt-kit>, under the MIT License:
//
// Copyright (c) 2025 Julien Thibeaut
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
