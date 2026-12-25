# Token alternatives

An answer whose uncertain words show what else they could have been.

```sh
cargo incular add kokonutui/token_alternatives
```

- Works with incular 0.1.6
- Also adds: letters, list_popup, pressable, theme

## Usage

```rust
use crate::ui::kokonutui::token_alternatives::{Token, TokenAlternatives};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(Vec::new()),
        |picked, _| {
            let tokens = [
                Token::text("The lighthouse was built in"),
                Token::choice([("1867", 46), ("1876", 31), ("1857", 23)]),
                Token::text("by a"),
                Token::choice([("local", 71), ("Scottish", 22), ("naval", 7)]),
                Token::text("engineer, and its lamp can be seen for"),
                Token::choice([("twenty", 58), ("eighteen", 42)]),
                Token::text("miles."),
            ];
            let answer = TokenAlternatives::new(tokens, picked.clone(), |_, _| {});
            SizedBox::new().width(380.0).child(answer).into()
        },
    )
}
```

## ui/kokonutui/token_alternatives.rs

```rust
//! An answer whose uncertain words show what else they could have been.

use super::super::{
    letters::position,
    list_popup::{ListItem, ListPopup, ListRow},
    pressable::Pressable,
    theme::{Theme, hex, mix},
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::rc::Rc;

/// A part of the answer.
#[derive(Clone, Debug)]
pub enum Token {
    Text(String),
    /// Words with how likely each is, in percent, the likeliest first.
    Choice(Vec<(String, u8)>),
}

impl Token {
    #[must_use]
    pub fn text(text: impl Into<String>) -> Self {
        Self::Text(text.into())
    }

    #[must_use]
    pub fn choice(words: impl IntoIterator<Item = (impl Into<String>, u8)>) -> Self {
        let words = words.into_iter();
        Self::Choice(
            words
                .map(|(word, percent)| (word.into(), percent))
                .collect(),
        )
    }
}

type OnPick = Rc<dyn Fn(usize, usize)>;

/// The less certain a word is, the stronger it is marked.
#[derive(Clone)]
pub struct TokenAlternatives {
    tokens: Rc<[Token]>,
    picked: Signal<Vec<usize>>,
    on_pick: OnPick,
}

impl TokenAlternatives {
    /// `picked` has the number of the word that is shown for each token, and
    /// may be empty at first. `on_pick` is told the token and the word, for
    /// writing on from there.
    #[must_use]
    pub fn new(
        tokens: impl IntoIterator<Item = Token>,
        picked: Signal<Vec<usize>>,
        on_pick: impl Fn(usize, usize) + 'static,
    ) -> Self {
        Self {
            tokens: tokens.into_iter().collect(),
            picked,
            on_pick: Rc::new(on_pick),
        }
    }

    fn row(&self, token: usize, index: usize, word: &str, percent: u8, on: bool) -> ListRow {
        let (picked, tell) = (self.picked.clone(), self.on_pick.clone());
        let (all, text) = (self.tokens.len(), word.to_owned());
        ListRow::Item(ListItem {
            label: format!("{word}, {percent}%"),
            enabled: true,
            describe: Rc::new(move |semantics| semantics.role(SemanticRole::ListItem).selected(on)),
            draw: Rc::new(move |theme, highlighted| {
                let color = if highlighted {
                    theme.accent_foreground
                } else {
                    theme.popover_foreground
                };
                let style = if on {
                    Theme::label(color)
                } else {
                    Theme::text(color)
                };
                let bar = Container::new()
                    .width(f32::from(percent) * 0.6)
                    .height(4.0)
                    .decoration(
                        BoxDecoration::new()
                            .color(theme.primary)
                            .border_radius(BorderRadius::circular(2.0)),
                    );
                let bar = Align::new(Alignment::CENTER_LEFT, bar).height_factor(1.0);
                let share = Text::new(format!("{percent}%"))
                    .style(Theme::small(theme.muted_foreground))
                    .align(TextAlign::End);
                Row::new([
                    Widget::from(
                        SizedBox::new()
                            .width(96.0)
                            .child(Text::new(text.clone()).style(style)),
                    ),
                    SizedBox::new().width(60.0).child(bar).into(),
                    SizedBox::new().width(36.0).child(share).into(),
                ])
                .main_axis_size(MainAxisSize::Min)
                .spacing(8.0)
                .into()
            }),
            on_choose: Rc::new(move || {
                picked.update(|picked| {
                    picked.resize(all, 0);
                    picked[token] = index;
                });
                tell(token, index);
            }),
        })
    }

    fn choice(&self, token: usize, words: &[(String, u8)]) -> Widget {
        let chosen = self.picked.get().get(token).copied().unwrap_or(0);
        let rows = words.iter().enumerate();
        let rows = rows.map(|(index, (word, percent))| {
            self.row(token, index, word, *percent, index == chosen)
        });
        let (word, percent) = words.get(chosen).cloned().unwrap_or_default();
        let trigger = move |open| {
            let (word, said) = (word.clone(), format!("{percent}% certain"));
            Pressable::new(word.clone(), move |theme, state| {
                // From nothing at 90% to a strong mark at 20%.
                let doubt = 90_u8.saturating_sub(percent).min(70);
                let amber = hex(0x00f5_9e0b);
                let fill = if open || state.hovered {
                    45
                } else {
                    doubt / 2 + 8
                };
                let text = Text::new(word.clone()).style(Theme::text(theme.foreground));
                Container::new()
                    .padding(EdgeInsets::symmetric(4.0, 2.0))
                    .decoration(
                        BoxDecoration::new()
                            .color(mix(theme.background, amber, fill))
                            .border_radius(BorderRadius::circular(4.0)),
                    )
                    .child(ExcludeSemantics::new(text))
                    .into()
            })
            .radius(4.0)
            .semantics(move |semantics| semantics.description(said.clone()))
        };
        ListPopup::new(trigger, rows)
            .selected(Some(chosen))
            .role(SemanticRole::List)
            .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let style = Theme::text(theme.foreground);
        let tokens = self.tokens.iter().enumerate();
        let parts = tokens.flat_map(|(index, token)| match token {
            Token::Text(text) => {
                let words = text.split_whitespace();
                words
                    .map(|word| Text::new(word).style(style.clone()).into())
                    .collect()
            }
            Token::Choice(words) => vec![self.choice(index, words)],
        });
        let text = Wrap::new(parts)
            .spacing(4.0)
            .run_spacing(4.0)
            .cross_axis_alignment(WrapCrossAlignment::Center);
        let sure = self.tokens.iter().filter_map(|token| match token {
            Token::Text(_) => None,
            Token::Choice(words) => words.first().map(|(_, percent)| f32::from(*percent)),
        });
        let count = position(sure.clone().count()).max(1.0);
        let mean = sure.sum::<f32>() / count;
        let said = Text::new(format!("Marked words are {mean:.0}% certain on average"));
        let said = said.style(Theme::small(theme.muted_foreground));
        Column::new([Widget::from(text), said.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(10.0)
            .into()
    }
}

impl From<TokenAlternatives> for Widget {
    fn from(value: TokenAlternatives) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
