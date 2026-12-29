//! Large cards that slide by one after another, with dots, of which the
//! current one fills up until the next card, and a button to pause.

use super::super::{
    button::{Button, ButtonVariant},
    drawing::fade,
    icon::{Glyph, icon},
    letters::position,
    motion::glide,
    pressable::Pressable,
    theme::Theme,
    timer::every,
};
use incular::{
    prelude::*,
    widgets::{BuildContext, ExcludeFocus, ExcludeSemantics, HitTestBehavior, OverflowBox},
};
use std::{rc::Rc, time::Duration};

/// A card and what it is called.
#[derive(Clone)]
pub struct GalleryCard {
    label: String,
    child: Widget,
}

impl GalleryCard {
    /// `child` fills the card.
    #[must_use]
    pub fn new(label: impl Into<String>, child: impl Into<Widget>) -> Self {
        Self {
            label: label.into(),
            child: child.into(),
        }
    }
}

/// Which card shows is a signal you own. Drag the cards, or press a dot. For
/// people who want less motion it only plays when they start it.
#[derive(Clone)]
pub struct CardGallery {
    label: String,
    current: Signal<usize>,
    cards: Rc<[GalleryCard]>,
    each: Duration,
    height: f32,
}

#[derive(Clone)]
struct Local {
    /// How much of the time of the current card is over.
    part: Signal<f32>,
    /// `None` until somebody pauses or plays it.
    playing: Signal<Option<bool>>,
    running: Signal<bool>,
    /// How far the cards are dragged.
    drag: Signal<Option<f32>>,
}

impl CardGallery {
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        current: Signal<usize>,
        cards: impl IntoIterator<Item = GalleryCard>,
    ) -> Self {
        Self {
            label: label.into(),
            current,
            cards: cards.into_iter().collect(),
            each: Duration::from_secs(5),
            height: 320.0,
        }
    }

    /// How long a card stays. Defaults to 5 seconds.
    #[must_use]
    pub const fn each(mut self, each: Duration) -> Self {
        self.each = each;
        self
    }

    /// Of the cards. Defaults to 320.
    #[must_use]
    pub const fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    fn go(&self, local: &Local, index: usize) {
        local.part.set(0.0);
        self.current.set(index);
    }

    fn track(&self, local: &Local, wide: f32, theme: &Theme) -> Widget {
        const GAP: f32 = 16.0;
        /// How much of its neighbours shows on either side.
        const PEEK: f32 = 0.1;
        let card = 2.0f32.mul_add(-PEEK * wide, wide);
        let current = self.current.get();
        let step = card + GAP;
        let cards = self.cards.iter().enumerate().map(|(index, one)| {
            let on = index == current;
            let child = ClipRRect::new(theme.radius * 2.0, one.child.clone());
            let child = SizedBox::new().width(card).height(self.height).child(child);
            let child = Semantics::new(child)
                .role(SemanticRole::Group)
                .label(one.label.clone())
                .container(true)
                .explicit_child_nodes(true);
            // Only the current card can be used.
            let child = ExcludeSemantics::new(child).excluding(!on);
            AnimatedOpacity::new(
                if on { 1.0 } else { 0.55 },
                Duration::from_millis(300),
                ExcludeFocus::new(child).excluding(!on),
            )
        });
        let cards: Widget = Row::new(cards)
            .main_axis_size(MainAxisSize::Min)
            .spacing(GAP)
            .into();
        let dragged = local.drag.get();
        let place = position(current).mul_add(-step, PEEK * wide) + dragged.unwrap_or(0.0);
        let quick = Duration::from_millis(if dragged.is_some() { 0 } else { 500 });
        let cards = glide(place, place, quick, move |place: f32| {
            Transform::translation(Offset::new(place, 0.0), cards.clone()).into()
        });
        let cards = OverflowBox::new(cards)
            .alignment(Alignment::TOP_LEFT)
            .max_width(f32::INFINITY);
        let cards = SizedBox::new()
            .width(wide)
            .height(self.height)
            .child(ClipRect::new(cards));
        let (grab, moved, lost) = (local.clone(), local.clone(), local.clone());
        let (let_go, own) = (local.clone(), self.clone());
        GestureDetector::new(cards)
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true)
            .on_horizontal_drag_start(move |_| {
                grab.playing.set(Some(false));
                grab.drag.set(Some(0.0));
            })
            .on_horizontal_drag_update(move |event| {
                let at = moved.drag.get_untracked().unwrap_or(0.0);
                moved.drag.set(Some(at + event.delta.x));
            })
            .on_horizontal_drag_end(move |_| {
                let far = let_go.drag.get_untracked().unwrap_or(0.0);
                let_go.drag.set(None);
                let last = own.cards.len().saturating_sub(1);
                if far < -card * 0.2 {
                    own.go(&let_go, (current + 1).min(last));
                } else if far > card * 0.2 {
                    own.go(&let_go, current.saturating_sub(1));
                }
            })
            .on_horizontal_drag_cancel(move || {
                lost.drag.set(None);
            })
            .into()
    }

    fn dot(&self, local: &Local, index: usize) -> Widget {
        const LONG: f32 = 48.0;
        const DOT: f32 = 8.0;
        let on = self.current.get() == index;
        let (part, own, press) = (local.part.clone(), self.clone(), local.clone());
        Pressable::new(self.cards[index].label.clone(), move |theme, state| {
            let color = if state.hovered && !on {
                theme.foreground
            } else {
                theme.muted_foreground
            };
            let length = if on { LONG } else { DOT };
            let (part, theme) = (part.clone(), *theme);
            let dot = glide(
                length,
                length,
                Duration::from_millis(250),
                move |length: f32| {
                    let part = if on { part.get() } else { 0.0 };
                    let fill = Container::new()
                        .width(length * part)
                        .height(DOT)
                        .color(theme.foreground);
                    let dot = Container::new()
                        .width(length)
                        .height(DOT)
                        .alignment(Alignment::CENTER_LEFT)
                        .color(fade(color, 0.45))
                        .child(fill);
                    ClipRRect::new(DOT / 2.0, dot).into()
                },
            );
            // Large enough to hit with a finger.
            Padding::new(EdgeInsets::symmetric(8.0, 10.0), dot).into()
        })
        .radius(14.0)
        .semantics(move |semantics| semantics.selected(on))
        .on_press(move || own.go(&press, index))
        .into()
    }

    fn controls(&self, local: &Local, playing: bool, theme: &Theme) -> Widget {
        let dots = (0..self.cards.len()).map(|index| self.dot(local, index));
        let dots = Row::new(dots).main_axis_size(MainAxisSize::Min);
        let dots = Container::new()
            .padding(EdgeInsets::symmetric(10.0, 4.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.muted)
                    .border_radius(BorderRadius::circular(18.0)),
            )
            .child(dots);
        let (label, glyph) = if playing {
            ("Pause", Glyph::Pause)
        } else {
            ("Play", Glyph::Play)
        };
        let toggled = local.playing.clone();
        let button = Button::icon(label, move |color| icon(glyph, 16.0, color))
            .variant(ButtonVariant::Secondary)
            .on_press(move || {
                toggled.set(Some(!playing));
            });
        Row::new([Widget::from(dots), button.into()])
            .main_axis_alignment(MainAxisAlignment::Center)
            .spacing(12.0)
            .into()
    }

    fn build(&self, local: &Local, context: &BuildContext<'_>) -> Widget {
        let theme = Theme::of(context);
        let calm = context.disable_animations();
        let playing = local.playing.get().unwrap_or(!calm) && self.cards.len() > 1;
        let (own, state) = (self.clone(), local.clone());
        let track = LayoutBuilder::new(move |_, room| own.track(&state, room.max_width(), &theme));
        let all = Column::new([
            Widget::from(SizedBox::new().height(self.height).child(track)),
            self.controls(local, playing, &theme),
        ])
        .main_axis_size(MainAxisSize::Min)
        .spacing(18.0);
        let all = Semantics::new(all)
            .role(SemanticRole::Region)
            .label(self.label.clone())
            .container(true)
            .explicit_child_nodes(true);
        if !playing {
            return all.into();
        }
        let step = TICK.as_secs_f32() / self.each.as_secs_f32().max(TICK.as_secs_f32());
        let (own, state) = (self.clone(), local.clone());
        every(
            TICK,
            local.running.clone(),
            move || {
                let over = state.part.get_untracked() + step;
                if over >= 1.0 {
                    let next = (own.current.get_untracked() + 1) % own.cards.len().max(1);
                    own.go(&state, next);
                } else {
                    state.part.set(over);
                }
            },
            all,
        )
    }
}

/// How often the dot fills on.
const TICK: Duration = Duration::from_millis(50);

impl From<CardGallery> for Widget {
    fn from(value: CardGallery) -> Self {
        Self::with_mounted_value(
            || Local {
                part: Signal::new(0.0),
                playing: Signal::new(None),
                running: Signal::new(true),
                drag: Signal::new(None),
            },
            move |local, context| value.build(local, context),
        )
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
