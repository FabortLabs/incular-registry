//! The days around today, and what is planned for the chosen one.

use super::{
    super::{
        date::Date,
        pressable::Pressable,
        roving::Direction,
        roving_group::{Choice, RovingGroup},
        theme::Theme,
    },
    hues::hue,
    tile::{Shape, tile},
};
use incular::prelude::*;
use std::rc::Rc;

/// The plans of a day: what, and when.
type Plans = Rc<dyn Fn(Date) -> Vec<(String, String)>>;

/// A week, with today in the middle. One Tab stop; the arrow keys choose.
/// `chosen` counts days from today, so yesterday is -1.
#[derive(Clone)]
pub struct DayStrip {
    today: Date,
    chosen: Signal<i32>,
    plans: Plans,
}

impl DayStrip {
    /// `plans` finds what and when for a day. There is room for two; more are
    /// counted.
    #[must_use]
    pub fn new(
        today: Date,
        chosen: Signal<i32>,
        plans: impl Fn(Date) -> Vec<(String, String)> + 'static,
    ) -> Self {
        Self {
            today,
            chosen,
            plans: Rc::new(plans),
        }
    }

    fn day(&self, away: i32) -> Choice {
        let signal = self.chosen.clone();
        let day = self.today.add_days(away);
        let (today, busy) = (away == 0, !(self.plans)(day).is_empty());
        Choice {
            enabled: true,
            control: Rc::new(move |chosen| {
                Pressable::new(day.long(), move |theme, state| {
                    look(theme, day, [chosen, today, busy], state.hovered)
                })
                .radius(RADIUS)
                .semantics(move |semantics| semantics.role(SemanticRole::Radio).checked(chosen))
            }),
            on_select: Rc::new(move || {
                signal.set(away);
            }),
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        /// How many days there are before and after today.
        const AROUND: i32 = 3;
        const ROOM: usize = 2;
        let chosen = self.chosen.get();
        let choices = (-AROUND..=AROUND).map(|away| self.day(away));
        let selected = usize::try_from(chosen + AROUND).ok();
        let selected = selected.filter(|_| chosen <= AROUND);
        let group = RovingGroup::new(Direction::Horizontal, choices, selected, |days| {
            Row::new(days.into_iter().map(Expanded::new)).into()
        });
        let group = Semantics::new(group)
            .role(SemanticRole::RadioGroup)
            .label("Day")
            .container(true)
            .explicit_child_nodes(true);
        let plans = (self.plans)(self.today.add_days(chosen));
        let more = plans.len().saturating_sub(ROOM);
        let small = |text: String| Text::new(text).style(Theme::small(theme.muted_foreground));
        let rows = plans.iter().take(ROOM).enumerate();
        let rows = rows.map(|(index, (what, when))| {
            let bar = Container::new().width(3.0).height(18.0).decoration(
                BoxDecoration::new()
                    .color(hue(index))
                    .border_radius(BorderRadius::circular(2.0)),
            );
            let what = Text::new(what.clone())
                .style(Theme::small(theme.card_foreground))
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis);
            Row::new([
                Widget::from(bar),
                Expanded::new(what).into(),
                small(when.clone()).into(),
            ])
            .spacing(8.0)
            .into()
        });
        let last = if plans.is_empty() {
            Some("Nothing planned".to_owned())
        } else {
            (more > 0).then(|| format!("and {more} more"))
        };
        let last: Option<Widget> = last.map(|last| small(last).into());
        let rows = Column::new(rows.chain(last))
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(5.0);
        let rows = Expanded::new(Semantics::new(rows).live_region(true));
        let content = Column::new([Widget::from(group), rows.into()])
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(12.0);
        tile(theme, Shape::Wide, content)
    }
}

/// Of a day.
const RADIUS: f32 = 8.0;

fn look(theme: &Theme, day: Date, [chosen, today, busy]: [bool; 3], hovered: bool) -> Widget {
    let (fill, ink) = if chosen {
        (theme.primary, theme.primary_foreground)
    } else if hovered {
        (theme.accent, theme.accent_foreground)
    } else {
        (Color::TRANSPARENT, theme.card_foreground)
    };
    let number = Theme::label(ink);
    let number = if today {
        number.font_weight(FontWeight::BOLD)
    } else {
        number
    };
    let letters: String = day.weekday().name().chars().take(2).collect();
    let dot = Container::new().width(4.0).height(4.0).decoration(
        BoxDecoration::new()
            .color(if busy { ink } else { Color::TRANSPARENT })
            .border_radius(BorderRadius::circular(2.0)),
    );
    let gray = if chosen { ink } else { theme.muted_foreground };
    let words = Column::new([
        Widget::from(Text::new(letters).style(Theme::small(gray))),
        Text::new(day.day().to_string()).style(number).into(),
        dot.into(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(2.0);
    Container::new()
        .padding(EdgeInsets::symmetric(0.0, 6.0))
        .decoration(
            BoxDecoration::new()
                .color(fill)
                .border_radius(BorderRadius::circular(RADIUS)),
        )
        .child(Center::new(words).height_factor(1.0))
        .into()
}

impl From<DayStrip> for Widget {
    fn from(value: DayStrip) -> Self {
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
