//! A small box that gives icons the same surface everywhere.

use super::super::{
    drawing::{fade, readable},
    theme::Theme,
};
use incular::prelude::*;
use std::rc::Rc;

/// The surface behind the icon.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TileLook {
    #[default]
    Outline,
    /// Raised, with a light ring.
    Elevated,
    /// A pale shade of its colour, twice.
    Soft,
    Solid,
    /// A box in a box.
    Framed,
}

#[derive(Clone)]
pub struct IconTile {
    draw: Rc<dyn Fn(f32, Color) -> Widget>,
    look: TileLook,
    size: f32,
    color: Option<Color>,
    round: bool,
}

impl IconTile {
    /// `draw` is given the size and colour of the icon.
    #[must_use]
    pub fn new(draw: impl Fn(f32, Color) -> Widget + 'static) -> Self {
        Self {
            draw: Rc::new(draw),
            look: TileLook::default(),
            size: 40.0,
            color: None,
            round: false,
        }
    }

    #[must_use]
    pub const fn look(mut self, look: TileLook) -> Self {
        self.look = look;
        self
    }

    /// Defaults to 40. The icon goes along.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// For `Soft` and `Solid`. Defaults to the main colour.
    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Whether it is a circle.
    #[must_use]
    pub const fn round(mut self, round: bool) -> Self {
        self.round = round;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let radius = if self.round {
            self.size / 2.0
        } else {
            theme.radius.min(self.size / 3.0)
        };
        let color = self.color.unwrap_or(theme.primary);
        let inset = (self.size * 0.07).round().max(2.0);
        let (outer, inner) = (
            BoxDecoration::new().border_radius(BorderRadius::circular(radius)),
            BoxDecoration::new().border_radius(BorderRadius::circular((radius - inset).max(0.0))),
        );
        let line = |color| Border::new(1.0, color);
        let (outer, inner, ink) = match self.look {
            TileLook::Outline => (
                outer.color(theme.background).border(line(theme.border)),
                None,
                theme.foreground,
            ),
            TileLook::Elevated => (
                outer
                    .color(theme.muted)
                    .border(Border::new(2.0, theme.background))
                    .box_shadow(Theme::elevation()),
                None,
                theme.accent_foreground,
            ),
            TileLook::Soft => (
                outer.color(fade(color, 0.1)),
                Some(
                    inner
                        .color(fade(color, 0.05))
                        .border(line(fade(color, 0.2))),
                ),
                color,
            ),
            TileLook::Solid => {
                let ink = self.color.map_or(theme.primary_foreground, readable);
                (outer.color(color), None, ink)
            }
            TileLook::Framed => (
                outer.color(theme.muted).border(line(theme.border)),
                Some(inner.color(theme.card).border(line(theme.border))),
                theme.card_foreground,
            ),
        };
        let icon = Center::new((self.draw)((self.size * 0.46).round(), ink));
        let icon: Widget = match inner {
            Some(inner) => Container::new().decoration(inner).child(icon).into(),
            None => icon.into(),
        };
        let inset = if matches!(self.look, TileLook::Soft | TileLook::Framed) {
            inset
        } else {
            0.0
        };
        Container::new()
            .width(self.size)
            .height(self.size)
            .padding(EdgeInsets::all(inset))
            .decoration(outer)
            .child(icon)
            .into()
    }
}

impl From<IconTile> for Widget {
    fn from(value: IconTile) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from ReUI, <https://github.com/keenthemes/reui>, under the MIT License:
//
// Copyright (c) 2025 Keenthemes Inc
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
