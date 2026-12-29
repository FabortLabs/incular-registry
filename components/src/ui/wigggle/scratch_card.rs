//! Something hidden under a layer that is scratched off.

use super::{
    super::{
        button::{Button, ButtonSize, ButtonVariant},
        drawing::filling,
        theme::Theme,
    },
    tile::{Shape, tile},
};
use incular::{
    painting::{BlendMode, CanvasLayerPaint, CornerRadii, GradientStops, LinearGradient},
    prelude::*,
    widgets::{ExcludeSemantics, HitTestBehavior},
};
use std::rc::Rc;

/// The layer is this many cells wide and high, to see how much is gone.
const CELLS: [u8; 2] = [16, 6];
/// Half of what one touch takes away.
const TOOL: f32 = 13.0;

/// Drag over it to see what is under it, or press the button.
#[derive(Clone)]
pub struct ScratchCard {
    title: String,
    cover: String,
    prize: String,
    on_reveal: Rc<dyn Fn()>,
}

impl ScratchCard {
    /// `cover` stands on the layer, and `prize` under it.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        cover: impl Into<String>,
        prize: impl Into<String>,
        on_reveal: impl Fn() + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            cover: cover.into(),
            prize: prize.into(),
            on_reveal: Rc::new(on_reveal),
        }
    }

    fn scratch(&self, local: &Local, at: Offset, size: Size) {
        /// Of the cells, when the rest goes by itself.
        const ENOUGH: usize = 2;
        if local.open.get_untracked() {
            return;
        }
        local.touched.update(|touched| touched.push(at));
        let touched = local.touched.get_untracked();
        let gone = |[x, y]: &[f32; 2]| {
            let near = |at: &Offset| (at.x - x).hypot(at.y - y) < TOOL * 1.2;
            touched.iter().any(near)
        };
        let gone = cells(size).filter(gone).count();
        if gone * ENOUGH >= cells(size).count() {
            self.reveal(local);
        }
    }

    fn reveal(&self, local: &Local) {
        if local.open.set(true) {
            (self.on_reveal)();
        }
    }

    fn build(&self, local: &Rc<Local>, theme: &Theme) -> Widget {
        const HEIGHT: f32 = 84.0;
        let title = Text::new(self.title.clone()).style(Theme::label(theme.card_foreground));
        let (value, own) = (self.clone(), Rc::clone(local));
        let show = Button::new("Show it")
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Small)
            .enabled(!local.open.get())
            .on_press(move || value.reveal(&own));
        let title = Row::new([Widget::from(Expanded::new(title)), show.into()]);
        let prize = Theme::title(theme.card_foreground).letter_spacing(2.0);
        let prize = Center::new(Text::new(self.prize.clone()).style(prize));
        let field = if local.open.get() {
            Semantics::new(prize).live_region(true).into()
        } else {
            self.covered(local, prize.into(), theme)
        };
        let field = Container::new()
            .height(HEIGHT)
            .decoration(
                BoxDecoration::new()
                    .color(theme.muted)
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(field);
        let content = Column::new([Widget::from(title), field.into()])
            .main_axis_alignment(MainAxisAlignment::SpaceBetween)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        tile(theme, Shape::Wide, content)
    }

    fn covered(&self, local: &Rc<Local>, prize: Widget, theme: &Theme) -> Widget {
        let radius = theme.radius;
        let colors = [theme.muted_foreground, theme.border];
        let ink = theme.background;
        let (value, local) = (self.clone(), Rc::clone(local));
        LayoutBuilder::new(move |_, room| {
            let size = Size::new(room.max_width(), room.max_height());
            let layer = Layer {
                touched: local.touched.get(),
                colors,
                radius,
            };
            let untouched = layer.touched.is_empty();
            let word = untouched.then(|| {
                let word = Text::new(value.cover.clone()).style(Theme::label(ink));
                Positioned::fill(Center::new(word)).into()
            });
            let layers = [
                // What is under it is only told once it is seen.
                Positioned::fill(ExcludeSemantics::new(prize.clone())).into(),
                Widget::from(Positioned::fill(filling(layer, draw))),
            ];
            let layers = Stack::new(layers.into_iter().chain(word));
            let (down, drag) = (value.clone(), value.clone());
            let (first, more) = (Rc::clone(&local), Rc::clone(&local));
            let field = GestureDetector::new(layers)
                .on_pan_down(move |event| down.scratch(&first, event.local_position, size))
                .on_pan_update(move |event| drag.scratch(&more, event.local_position, size))
                .behavior(HitTestBehavior::Opaque)
                .exclude_from_semantics(true);
            field.into()
        })
        .into()
    }
}

/// The middles of all cells.
fn cells(size: Size) -> impl Iterator<Item = [f32; 2]> {
    let [across, down] = CELLS;
    let middle = move |index: u8, count: u8, length: f32| {
        (f32::from(index) + 0.5) / f32::from(count) * length
    };
    (0..down).flat_map(move |y| {
        (0..across).map(move |x| [middle(x, across, size.width), middle(y, down, size.height)])
    })
}

#[derive(PartialEq)]
struct Layer {
    touched: Vec<Offset>,
    colors: [Color; 2],
    radius: f32,
}

fn draw(layer: &Layer, canvas: &mut Canvas, size: Size) {
    let all = Rect::from_origin_size(Offset::ZERO, size);
    canvas.save_layer(Some(all), CanvasLayerPaint::default());
    let end = Offset::new(size.width, size.height);
    let metal = LinearGradient::new(Offset::ZERO, end, GradientStops::even(&layer.colors));
    let all = RRect::new(all, CornerRadii::uniform(layer.radius));
    canvas.draw_rrect(all, &Paint::new().shader(metal));
    let away = Paint::new()
        .color(Color::BLACK)
        .blend_mode(BlendMode::DstOut);
    for at in &layer.touched {
        canvas.draw_circle(*at, TOOL, &away);
    }
    canvas.restore();
}

struct Local {
    touched: Signal<Vec<Offset>>,
    open: Signal<bool>,
}

impl From<ScratchCard> for Widget {
    fn from(value: ScratchCard) -> Self {
        let local = || {
            Rc::new(Local {
                touched: Signal::new(Vec::new()),
                open: Signal::new(false),
            })
        };
        Self::with_mounted_value(local, move |local, context| {
            value.build(local, &Theme::of(context))
        })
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
