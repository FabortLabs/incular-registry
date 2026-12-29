//! Very large text that fades out at a slant that follows the pointer.

use super::super::{
    drawing::fade,
    letters::{spoken, tinted},
    motion::glide,
    pointer::following,
    theme::Theme,
};
use incular::{
    painting::{GradientStop, GradientStops, LinearGradient},
    prelude::*,
};
use std::time::Duration;

/// As wide as its parent, which must bound it. The text is as large as fits,
/// and its lower part is cut off, as at the foot of a page.
#[derive(Clone, Debug)]
pub struct FluidGradientText {
    text: String,
}

impl FluidGradientText {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into() }
    }

    fn build(&self, wide: f32, theme: &Theme) -> Widget {
        const SIZE: f32 = 200.0;
        let style = Theme::title(Color::WHITE)
            .font_size(SIZE)
            .line_height_multiplier(1.0)
            .font_weight(FontWeight::BOLD);
        let text = Text::new(self.text.clone()).style(style).max_lines(Some(1));
        let ink = theme.foreground;
        let shown = following(move |pointer| {
            let share = pointer.map_or(0.5, |at| (at.x / wide.max(1.0)).clamp(0.0, 1.0));
            let text = text.clone();
            glide(0.5, share, Duration::from_millis(350), move |share: f32| {
                let text = tinted(text.clone(), move |size| slant(share, ink, size));
                FittedBox::new(text).into()
            })
        });
        let shown = SizedBox::new().width(wide).child(shown);
        // Three quarters of it are seen.
        let shown = Align::new(Alignment::TOP_CENTER, shown).height_factor(0.74);
        let line = Container::new().height(1.0).color(theme.border);
        let all = Column::new([Widget::from(ClipRect::new(shown)), line.into()])
            .main_axis_size(MainAxisSize::Min);
        spoken(self.text.clone(), all)
    }
}

/// The ink, gone where the pointer is and full at the other end.
fn slant(share: f32, ink: Color, size: Size) -> LinearGradient {
    let stops = GradientStops::new(vec![
        GradientStop {
            offset: 0.0,
            color: fade(ink, 0.08),
        },
        GradientStop {
            offset: 0.45,
            color: fade(ink, 0.12),
        },
        GradientStop {
            offset: 1.0,
            color: ink,
        },
    ]);
    LinearGradient::new(
        Offset::new(share * size.width, size.height),
        Offset::new(size.width / 2.0, 0.0),
        stops,
    )
}

impl From<FluidGradientText> for Widget {
    fn from(value: FluidGradientText) -> Self {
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
