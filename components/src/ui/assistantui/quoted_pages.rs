//! A document that an answer rests on, with the places it quotes.

use super::super::{
    icon::{Glyph, icon},
    pressable::Pressable,
    theme::Theme,
    toolui::panel::{panel, stack},
};
use incular::prelude::*;
use std::rc::Rc;

#[derive(Clone)]
pub struct QuotedPages {
    title: String,
    pages: u16,
    quotes: Vec<(u16, String)>,
    chosen: Signal<Option<usize>>,
    on_go: Rc<dyn Fn(u16)>,
}

impl QuotedPages {
    /// `quotes` are pages, and what stands there. `on_go` gets a page to
    /// show.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        pages: u16,
        quotes: impl IntoIterator<Item = (u16, impl Into<String>)>,
        chosen: Signal<Option<usize>>,
        on_go: impl Fn(u16) + 'static,
    ) -> Self {
        let quotes = quotes.into_iter();
        Self {
            title: title.into(),
            pages,
            quotes: quotes.map(|(page, quote)| (page, quote.into())).collect(),
            chosen,
            on_go: Rc::new(on_go),
        }
    }

    fn row(&self, index: usize, page: u16, quote: &str) -> Widget {
        let here = self.chosen.get() == Some(index);
        let (own, chosen) = (quote.to_owned(), self.chosen.clone());
        let on_go = Rc::clone(&self.on_go);
        Pressable::new(format!("Page {page}: {quote}"), move |theme, state| {
            let fill = if here || state.hovered {
                theme.accent
            } else {
                Color::TRANSPARENT
            };
            let number =
                Text::new(format!("p. {page}")).style(Theme::small(theme.muted_foreground));
            let text = Text::new(own.clone()).style(Theme::text(theme.card_foreground));
            let line = Row::new([
                Widget::from(SizedBox::new().width(44.0).child(number)),
                Expanded::new(text).into(),
            ])
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(8.0);
            Container::new()
                .padding(EdgeInsets::symmetric(10.0, 8.0))
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(line)
                .into()
        })
        .semantics(move |semantics| semantics.selected(here))
        .on_press(move || {
            chosen.set(Some(index));
            on_go(page);
        })
        .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let title = Text::new(self.title.clone()).style(Theme::label(theme.card_foreground));
        let count = format!("{} pages, {} quoted", self.pages, self.quotes.len());
        let count = Text::new(count).style(Theme::small(theme.muted_foreground));
        let head = Row::new([
            icon(Glyph::File, 16.0, theme.muted_foreground),
            Expanded::new(title).into(),
            Widget::from(count),
        ])
        .spacing(8.0);
        let rows = self.quotes.iter().enumerate();
        let rows = rows.map(|(index, (page, quote))| self.row(index, *page, quote));
        panel(
            theme,
            &self.title,
            stack([head.into(), stack(rows, 2.0)], 12.0),
        )
    }
}

impl From<QuotedPages> for Widget {
    fn from(value: QuotedPages) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from assistant-ui, <https://github.com/assistant-ui/assistant-ui>, under the MIT License:
//
// Copyright (c) 2026 AgentbaseAI Inc.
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
