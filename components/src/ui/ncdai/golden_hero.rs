//! The start of a page, laid out by the golden ratio, whose spiral it shows.

use super::super::{
    drawing::{behind, dashes, stroke},
    path_data::path,
    theme::{Theme, mix},
};
use incular::{prelude::*, rendering::FillRule};
use std::sync::Arc;

/// As wide as its parent. Where it is narrow, the spiral is left out.
#[derive(Clone)]
pub struct GoldenHero {
    title: String,
    about: String,
    actions: Vec<Widget>,
    foot: Option<Widget>,
}

impl GoldenHero {
    #[must_use]
    pub fn new(title: impl Into<String>, about: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            about: about.into(),
            actions: Vec::new(),
            foot: None,
        }
    }

    /// The buttons under the text, the main one first.
    #[must_use]
    pub fn actions(mut self, actions: impl IntoIterator<Item = impl Into<Widget>>) -> Self {
        self.actions = actions.into_iter().map(Into::into).collect();
        self
    }

    /// Something under the buttons, such as what it is made with.
    #[must_use]
    pub fn foot(mut self, foot: impl Into<Widget>) -> Self {
        self.foot = Some(foot.into());
        self
    }

    fn words(&self, wide: bool, theme: &Theme) -> Widget {
        let size = if wide { 46.0 } else { 34.0 };
        let title = Theme::title(theme.foreground)
            .font_size(size)
            .line_height_multiplier(1.05);
        let title = Text::new(self.title.clone()).style(title);
        let title = Semantics::new(title).role(SemanticRole::Heading);
        let about = Theme::text(theme.muted_foreground)
            .font_size(16.0)
            .line_height_absolute(26.0);
        let about = Text::new(self.about.clone()).style(about);
        let mut parts = vec![Widget::from(title), about.into()];
        if !self.actions.is_empty() {
            let actions = Wrap::new(self.actions.clone());
            parts.push(actions.spacing(12.0).run_spacing(12.0).into());
        }
        parts.extend(self.foot.clone());
        Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .main_axis_alignment(MainAxisAlignment::Center)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(22.0)
            .into()
    }

    fn build(&self, wide: f32, theme: &Theme) -> Widget {
        const NARROW: f32 = 560.0;
        const GOLDEN: f32 = 1.618;
        let edge = Border::new(1.0, theme.border);
        if wide < NARROW {
            return Container::new()
                .padding(EdgeInsets::symmetric(20.0, 32.0))
                .decoration(BoxDecoration::new().border(edge))
                .child(self.words(false, theme))
                .into();
        }
        let words = Padding::new(EdgeInsets::all(28.0), self.words(true, theme));
        // The words take the large square, and it grows with them.
        let words = SizedBox::new().width(wide / GOLDEN).child(words);
        let words = Container::new()
            .constraints(Constraints::new(wide, wide, wide / GOLDEN, f32::INFINITY))
            .alignment(Alignment::CENTER_LEFT)
            .child(words);
        let lines = Lines {
            line: theme.border,
            spiral: mix(theme.border, theme.foreground, 14),
        };
        ClipRect::new(behind(words, lines, draw)).into()
    }
}

#[derive(PartialEq)]
struct Lines {
    line: Color,
    spiral: Color,
}

fn draw(lines: &Lines, canvas: &mut Canvas, size: Size) {
    /// The room of the shapes.
    const ROOM: Size = Size {
        width: 340.0,
        height: 210.0,
    };
    let (across, down) = (size.width / ROOM.width, size.height / ROOM.height);
    let at = |x: f32, y: f32| Offset::new(x * across, y * down);
    let thin = stroke(lines.line, 1.0);
    // The two diagonals meet where the spiral ends.
    for ends in [
        [at(105.1, -170.9), at(464.6, 411.6)],
        [at(-267.8, 375.2), at(600.1, -159.8)],
    ] {
        for [from, to] in dashes(&ends, 4.0, 4.0) {
            canvas.draw_line(from, to, &thin);
        }
    }
    let straight = [
        [0.0, 0.0, 340.0, 0.0],
        [0.0, 210.0, 340.0, 210.0],
        [0.0, 0.0, 0.0, 210.0],
        [340.0, 0.0, 340.0, 210.0],
        [210.0, 0.0, 210.0, 210.0],
        [210.0, 80.0, 340.0, 80.0],
        [260.0, 0.0, 260.0, 80.0],
        [210.0, 50.0, 260.0, 50.0],
        [240.0, 50.0, 240.0, 80.0],
        [240.0, 60.0, 260.0, 60.0],
    ];
    for [x, y, to_x, to_y] in straight {
        canvas.draw_line(at(x, y), at(to_x, to_y), &thin);
    }
    let spiral = path(
        "M240 60C240 54.5 244.5 50 250 50C255.5 50 260 54.5 260 60C260 71 251 80 240 80\
         C223.4 80 210 66.6 210 50C210 22.4 232.4 0 260 0C304.2 0 340 35.8 340 80\
         C340 151.8 281.8 210 210 210C94 210 0 116 0 0",
    );
    canvas.save();
    canvas.scale(across);
    let paint = stroke(lines.spiral, 2.0 / across.max(0.1));
    canvas.draw_path(Arc::new(spiral), &paint, FillRule::NonZero);
    canvas.restore();
}

impl From<GoldenHero> for Widget {
    fn from(value: GoldenHero) -> Self {
        Builder::new(move |context| {
            let (theme, value) = (Theme::of(context), value.clone());
            LayoutBuilder::new(move |_, room| value.build(room.max_width(), &theme)).into()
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
