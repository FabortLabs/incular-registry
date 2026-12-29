//! Four buttons to move something, such as a camera.

use super::{
    super::{
        button::{Button, ButtonVariant},
        icon::{Glyph, icon},
        theme::Theme,
    },
    tile::{Shape, tile},
};
use incular::prelude::*;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Way {
    Up,
    Left,
    Right,
    Down,
}

#[derive(Clone)]
pub struct DirectionPad {
    subject: String,
    on_move: Rc<dyn Fn(Way)>,
}

impl DirectionPad {
    /// `subject` is what moves, such as "Camera". It begins the names of the
    /// buttons, for assistive technology.
    #[must_use]
    pub fn new(subject: impl Into<String>, on_move: impl Fn(Way) + 'static) -> Self {
        Self {
            subject: subject.into(),
            on_move: Rc::new(on_move),
        }
    }

    fn button(&self, way: Way) -> Widget {
        let (word, glyph) = match way {
            Way::Up => ("up", Glyph::ChevronUp),
            Way::Left => ("left", Glyph::ChevronLeft),
            Way::Right => ("right", Glyph::ChevronRight),
            Way::Down => ("down", Glyph::ChevronDown),
        };
        let on_move = self.on_move.clone();
        Button::icon(format!("{} {word}", self.subject), move |color| {
            icon(glyph, 18.0, color)
        })
        .variant(ButtonVariant::Outline)
        .on_press(move || on_move(way))
        .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let dot = Container::new().width(14.0).height(14.0).decoration(
            BoxDecoration::new()
                .border(Border::new(2.0, theme.muted_foreground))
                .border_radius(BorderRadius::circular(7.0)),
        );
        let middle = Row::new([
            self.button(Way::Left),
            SizedBox::new()
                .width(36.0)
                .height(36.0)
                .child(Center::new(dot))
                .into(),
            self.button(Way::Right),
        ])
        .main_axis_size(MainAxisSize::Min)
        .spacing(6.0);
        let pad = Column::new([self.button(Way::Up), middle.into(), self.button(Way::Down)])
            .main_axis_size(MainAxisSize::Min)
            .spacing(6.0);
        tile(theme, Shape::Square, Center::new(pad))
    }
}

impl From<DirectionPad> for Widget {
    fn from(value: DirectionPad) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Wigggle UI, <https://github.com/wigggle-ui/ui>, under the MIT License:
//
// Copyright (c) 2025 wigggle-ui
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
