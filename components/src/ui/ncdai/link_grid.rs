//! Links to the same person or project elsewhere, side by side.

use super::super::{
    letters::position,
    marks::{Mark, mark},
    pressable::Pressable,
    theme::Theme,
};
use incular::prelude::*;
use std::rc::Rc;

#[derive(Clone)]
pub struct Elsewhere {
    title: String,
    icon: Rc<dyn Fn(Color) -> Widget>,
    open: Rc<dyn Fn()>,
}

impl Elsewhere {
    /// `icon` is 18 wide and high. `open` should follow the link.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        icon: impl Fn(Color) -> Widget + 'static,
        open: impl Fn() + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            icon: Rc::new(icon),
            open: Rc::new(open),
        }
    }

    fn build(&self) -> Widget {
        let (link, open) = (self.clone(), Rc::clone(&self.open));
        Pressable::new(self.title.clone(), move |theme, state| {
            let fill = if state.hovered {
                theme.accent
            } else {
                theme.card
            };
            let tile = Container::new()
                .width(34.0)
                .height(34.0)
                .alignment(Alignment::CENTER)
                .decoration(
                    BoxDecoration::new()
                        .color(theme.muted)
                        .border(Border::new(1.0, theme.border))
                        .border_radius(BorderRadius::circular(9.0)),
                )
                .child((link.icon)(theme.foreground));
            let title = Text::new(link.title.clone())
                .style(Theme::label(theme.foreground))
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis);
            let arrow = mark(Mark::ArrowRight, 16.0, theme.muted_foreground);
            // It points out of the page.
            let arrow = Transform::rotation(-std::f32::consts::FRAC_PI_4, arrow);
            Container::new()
                .padding(EdgeInsets::all(14.0))
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border(Border::new(1.0, theme.border))
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(
                    Row::new([
                        tile.into(),
                        Widget::from(Expanded::new(title)),
                        arrow.into(),
                    ])
                    .spacing(14.0),
                )
                .into()
        })
        .semantics(|semantics| semantics.role(SemanticRole::Link))
        .on_press(move || open())
        .into()
    }
}

/// As wide as its parent, with as many columns as there is room for, up to
/// three.
#[derive(Clone)]
pub struct LinkGrid {
    links: Rc<[Elsewhere]>,
}

impl LinkGrid {
    #[must_use]
    pub fn new(links: impl IntoIterator<Item = Elsewhere>) -> Self {
        Self {
            links: links.into_iter().collect(),
        }
    }
}

impl From<LinkGrid> for Widget {
    fn from(value: LinkGrid) -> Self {
        LayoutBuilder::new(move |_, room| {
            const LEAST: f32 = 200.0;
            const GAP: f32 = 8.0;
            let wide = room.max_width();
            let fits = |count: &usize| wide / position(*count) >= LEAST;
            let columns = [3, 2].into_iter().find(fits).unwrap_or(1);
            let rows = value.links.chunks(columns).map(|links| {
                let cells = (0..columns).map(|column| {
                    let link = links.get(column).map(Elsewhere::build);
                    Expanded::new(link.unwrap_or_else(|| SizedBox::shrink().into()))
                });
                Row::new(cells).spacing(GAP)
            });
            Column::new(rows)
                .main_axis_size(MainAxisSize::Min)
                .spacing(GAP)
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
