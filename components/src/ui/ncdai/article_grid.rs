//! Articles side by side, each with a picture, a title and a date.

use super::super::{letters::position, motion::glide, pressable::Pressable, theme::Theme};
use incular::prelude::*;
use std::{rc::Rc, time::Duration};

#[derive(Clone)]
pub struct Article {
    title: String,
    date: String,
    picture: Widget,
    open: Rc<dyn Fn()>,
}

impl Article {
    /// `date` is as it should be read. `picture` fills its place, so it
    /// should crop itself. `open` should show the article.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        date: impl Into<String>,
        picture: impl Into<Widget>,
        open: impl Fn() + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            date: date.into(),
            picture: picture.into(),
            open: Rc::new(open),
        }
    }

    fn build(&self) -> Widget {
        const CORNER: f32 = 14.0;
        let (article, open) = (self.clone(), Rc::clone(&self.open));
        let date = self.date.clone();
        Pressable::new(self.title.clone(), move |theme, state| {
            let fill = if state.hovered {
                theme.muted
            } else {
                Color::TRANSPARENT
            };
            let grown = if state.hovered { 1.04 } else { 1.0 };
            let picture = article.picture.clone();
            let picture = glide(
                grown,
                grown,
                Duration::from_millis(250),
                move |size: f32| Transform::scale(size, picture.clone()).into(),
            );
            let picture = ClipRRect::new(BorderRadius::circular(CORNER - 4.0), picture);
            let picture = AspectRatio::new(1200.0 / 630.0, picture);
            let title = Text::new(article.title.clone())
                .style(Theme::label(theme.foreground).line_height_absolute(22.0))
                .max_lines(Some(3))
                .overflow(TextOverflow::Ellipsis);
            let date = Text::new(article.date.clone()).style(Theme::text(theme.muted_foreground));
            let words = Column::new([title, date])
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .spacing(6.0);
            let all = Column::new([
                Widget::from(picture),
                Padding::new(EdgeInsets::all(8.0), words).into(),
            ])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(6.0);
            Container::new()
                .padding(EdgeInsets::all(8.0))
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border_radius(BorderRadius::circular(CORNER)),
                )
                .child(all)
                .into()
        })
        .radius(CORNER)
        .semantics(move |semantics| semantics.role(SemanticRole::Link).description(date.clone()))
        .on_press(move || open())
        .into()
    }
}

/// As wide as its parent, with as many columns as there is room for, up to
/// three.
#[derive(Clone)]
pub struct ArticleGrid {
    articles: Rc<[Article]>,
}

impl ArticleGrid {
    #[must_use]
    pub fn new(articles: impl IntoIterator<Item = Article>) -> Self {
        Self {
            articles: articles.into_iter().collect(),
        }
    }
}

impl From<ArticleGrid> for Widget {
    fn from(value: ArticleGrid) -> Self {
        LayoutBuilder::new(move |_, room| {
            const LEAST: f32 = 210.0;
            let wide = room.max_width();
            let fits = |count: &usize| wide / position(*count) >= LEAST;
            let columns = [3, 2].into_iter().find(fits).unwrap_or(1);
            let rows = value.articles.chunks(columns).map(|articles| {
                let cells = (0..columns).map(|column| {
                    let article = articles.get(column).map(Article::build);
                    Expanded::new(article.unwrap_or_else(|| SizedBox::shrink().into()))
                });
                Row::new(cells)
                    .cross_axis_alignment(CrossAxisAlignment::Start)
                    .spacing(8.0)
            });
            Column::new(rows)
                .main_axis_size(MainAxisSize::Min)
                .spacing(12.0)
                .into()
        })
        .into()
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
