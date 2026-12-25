# Tour

Shows people around: one part of the page after the other is lit, with a few words beside it.

```sh
cargo incular add diceui/tour
```

- Works with incular 0.1.6
- Also adds: button, drawing, focus_panel, icon, theme

## Usage

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    diceui::tour::{Tour, TourStep},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let tour = Tour::new(
        Signal::new(None),
        [
            TourStep::new("Write", "Start a new page here."),
            TourStep::new("Share", "Send a page to your team."),
            TourStep::new("Look around again", "This button shows the tour once more."),
        ],
    );
    let button = |label: &str| Button::new(label).variant(ButtonVariant::Outline);
    let start = tour.clone();
    let top = Row::new([
        tour.stop(0, button("New page")),
        tour.stop(1, button("Share")),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(24.0);
    let begin = Button::new("Show me around").on_press(move || start.start());
    Column::new([Widget::from(top), tour.stop(2, begin)])
        .main_axis_size(MainAxisSize::Min)
        .spacing(48.0)
        .into()
}
```

## ui/diceui/tour.rs

```rust
//! Shows people around: one part of the page after the other is lit, with a
//! few words beside it.

use super::super::{
    button::{Button, ButtonSize, ButtonVariant},
    drawing::{fade, filling, stroke},
    focus_panel::{focus_panel, focused_last},
    icon::{Glyph, icon},
    theme::Theme,
};
use incular::{
    prelude::*,
    widgets::{BuildContext, HitTestBehavior},
};
use std::{rc::Rc, sync::Arc};

/// What is said about a part of the page.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TourStep {
    title: String,
    text: String,
}

impl TourStep {
    #[must_use]
    pub fn new(title: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            text: text.into(),
        }
    }
}

/// Wrap each part of the page in [`Tour::stop`], then [`Tour::start`].
///
/// A stop that has scrolled away is not scrolled back: keep all stops in view.
#[derive(Clone)]
pub struct Tour {
    steps: Rc<[TourStep]>,
    at: Signal<Option<usize>>,
    on_end: Option<Rc<dyn Fn(bool)>>,
}

/// How far the light goes around the part.
const AROUND: f32 = 6.0;
const WIDTH: f32 = 280.0;

impl Tour {
    /// `at` is the step being shown, which you own.
    #[must_use]
    pub fn new(at: Signal<Option<usize>>, steps: impl IntoIterator<Item = TourStep>) -> Self {
        Self {
            steps: steps.into_iter().collect(),
            at,
            on_end: None,
        }
    }

    /// Called at the end with whether every step was seen.
    #[must_use]
    pub fn on_end(mut self, callback: impl Fn(bool) + 'static) -> Self {
        self.on_end = Some(Rc::new(callback));
        self
    }

    pub fn start(&self) {
        self.at.set(Some(0));
    }

    fn end(&self, seen: bool) {
        if self.at.set(None)
            && let Some(on_end) = &self.on_end
        {
            on_end(seen);
        }
    }

    /// Makes `child` the part of the page that the step is about, counted from
    /// 0.
    #[must_use]
    pub fn stop(&self, step: usize, child: impl Into<Widget>) -> Widget {
        let (tour, child) = (self.clone(), child.into());
        Widget::with_mounted_value(FocusScopeNode::new, move |scope, context| {
            let theme = Theme::of(context);
            let (own, scope) = (tour.clone(), scope.clone());
            OverlayPortal::new(child.clone())
                .show(tour.at.get() == Some(step))
                .root_overlay(true)
                .overlay_child_layout_builder(move |context, layout| {
                    let place = Place {
                        target: layout.anchor_rect,
                        window: layout.overlay_size,
                        line: theme.ring,
                    };
                    theme.provide(own.overlay(step, &scope, place, context))
                })
                .into()
        })
    }

    fn overlay(
        &self,
        step: usize,
        scope: &FocusScopeNode,
        place: Place,
        context: &BuildContext<'_>,
    ) -> Widget {
        let theme = Theme::of(context);
        // Nothing but the words can be pressed.
        let shade = Listener::new(filling(place, draw_shade)).behavior(HitTestBehavior::Opaque);
        let Some(said) = self.steps.get(step) else {
            return SizedBox::shrink().into();
        };
        let own = self.clone();
        let words = self.words(step, said, &theme);
        let words = focus_panel(scope.clone(), words, move || {
            own.end(false);
            true
        });
        let words = Semantics::new(words)
            .role(SemanticRole::Dialog)
            .label(said.title.clone())
            .container(true)
            .explicit_child_nodes(true);
        let words = CustomSingleChildLayout::new(place, words);
        Stack::new([Widget::from(Positioned::fill(shade)), words.into()]).into()
    }

    fn words(&self, step: usize, said: &TourStep, theme: &Theme) -> Widget {
        let count = self.steps.len();
        let small = |label: &str| Button::new(label).size(ButtonSize::Small);
        let (back, next, skip) = (self.clone(), self.clone(), self.clone());
        let last = step + 1 >= count;
        let back = (step > 0).then(|| {
            small("Back")
                .variant(ButtonVariant::Outline)
                .on_press(move || {
                    back.at.set(Some(step - 1));
                })
                .into()
        });
        let next = small(if last { "Done" } else { "Next" }).on_press(move || {
            if last {
                next.end(true);
            } else {
                next.at.set(Some(step + 1));
            }
        });
        let skip = Button::icon("End the tour", |color| icon(Glyph::Close, 14.0, color))
            .variant(ButtonVariant::Ghost)
            .on_press(move || skip.end(false));
        let title = Text::new(said.title.clone()).style(Theme::label(theme.popover_foreground));
        let text = Text::new(said.text.clone()).style(Theme::text(theme.muted_foreground));
        let place = format!("{} of {count}", step + 1);
        let place = Text::new(place).style(Theme::small(theme.muted_foreground));
        let head = Row::new([
            Widget::from(Expanded::new(title)),
            focused_last(skip.into_pressable()),
        ]);
        let foot = std::iter::once(Expanded::new(place).into())
            .chain(back)
            .chain([next.into()]);
        let foot = Row::new(foot.collect::<Vec<Widget>>()).spacing(8.0);
        let words = Column::new([Widget::from(head), text.into(), foot.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(10.0);
        Container::new()
            .width(WIDTH)
            .padding(EdgeInsets::all(14.0))
            .decoration(theme.popover_decoration())
            .child(words)
            .into()
    }
}

/// The part of the page in the window.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Place {
    target: Rect,
    window: Size,
    /// The colour of the line around the part.
    line: Color,
}

fn draw_shade(place: &Place, canvas: &mut Canvas, size: Size) {
    let mut shade = Path::builder();
    shade.add_rect(Rect::from_origin_size(Offset::ZERO, size));
    let part = place.target;
    let lit = Rect::from_origin_size(
        Offset::new(part.origin.x - AROUND, part.origin.y - AROUND),
        Size::new(
            AROUND.mul_add(2.0, part.size.width),
            AROUND.mul_add(2.0, part.size.height),
        ),
    );
    let lit = RRect::uniform(lit, 8.0);
    shade.add_rrect(lit);
    let paint = Paint::new().color(fade(Color::BLACK, 0.55));
    canvas.draw_path(Arc::new(shade.build()), &paint, FillRule::EvenOdd);
    canvas.draw_rrect(lit, &stroke(place.line, 2.0));
}

impl SingleChildLayoutDelegate for Place {
    fn get_size(&self, _: Constraints) -> Size {
        self.window
    }

    fn get_constraints_for_child(&self, _: Constraints) -> Constraints {
        Constraints::new(0.0, self.window.width, 0.0, self.window.height)
    }

    /// Under the part, or over it when there is more room.
    fn get_position_for_child(&self, _: Size, words: Size) -> Offset {
        /// The least space around the words.
        const GAP: f32 = 12.0;
        let (part, window) = (self.target, self.window);
        let under = part.origin.y + part.size.height + AROUND + GAP;
        let over = part.origin.y - AROUND - GAP - words.height;
        let y = if under + words.height + GAP <= window.height || over < GAP {
            under
        } else {
            over
        };
        let most = |window: f32, words: f32| (window - words - GAP).max(GAP);
        Offset::new(
            part.origin.x.clamp(GAP, most(window.width, words.width)),
            y.clamp(GAP, most(window.height, words.height)),
        )
    }

    fn should_relayout(&self, old: &Self) -> bool {
        self != old
    }
}

// Adapted from Dice UI, <https://github.com/sadmann7/diceui>, under the MIT License:
//
// Copyright (c) 2024 Sadman Sakib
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
