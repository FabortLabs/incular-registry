//! Who a player is: portrait, level, bars and abilities.

use super::{
    super::theme::Theme,
    hud_bar::{HudBar, HudKind},
    pixel::{frame, words},
};
use incular::prelude::*;

#[derive(Clone)]
pub struct CharacterSheet {
    name: String,
    class: String,
    level: u16,
    portrait: Widget,
    bars: Vec<(HudKind, f32, f32)>,
    abilities: Vec<(String, u16)>,
}

impl CharacterSheet {
    /// The `portrait` is 64 by 64.
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        class: impl Into<String>,
        level: u16,
        portrait: impl Into<Widget>,
    ) -> Self {
        Self {
            name: name.into(),
            class: class.into(),
            level,
            portrait: portrait.into(),
            bars: Vec::new(),
            abilities: Vec::new(),
        }
    }

    /// Adds a bar such as that of the health.
    #[must_use]
    pub fn bar(mut self, kind: HudKind, value: f32, max: f32) -> Self {
        self.bars.push((kind, value, max));
        self
    }

    /// Adds an ability with its points, such as strength.
    #[must_use]
    pub fn ability(mut self, name: impl Into<String>, points: u16) -> Self {
        self.abilities.push((name.into(), points));
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let portrait = SizedBox::new()
            .width(64.0)
            .height(64.0)
            .child(self.portrait.clone());
        let portrait = frame(portrait, theme.muted, theme.foreground);
        let name = words(self.name.clone(), theme.card_foreground, 18.0);
        let about = format!("Level {} {}", self.level, self.class);
        let names = Column::new([
            Widget::from(Semantics::new(name).header(true)),
            words(about, theme.muted_foreground, 12.0).into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(2.0);
        let head = Row::new([portrait, Expanded::new(names).into()]).spacing(14.0);
        let mut parts = vec![Widget::from(head)];
        parts.extend(self.bars.iter().map(|(kind, value, max)| {
            let numbers = words(format!("{value:.0}/{max:.0}"), theme.muted_foreground, 11.0);
            let numbers = SizedBox::new().width(64.0).child(numbers);
            let bar = HudBar::new(*kind, *value, *max).segments(14);
            Row::new([Widget::from(Expanded::new(bar)), numbers.into()])
                .spacing(10.0)
                .into()
        }));
        let abilities = self.abilities.chunks(2).map(|pair| {
            let cell = |ability: Option<&(String, u16)>| {
                let row = ability.map(|(name, points)| {
                    let name = words(name.clone(), theme.muted_foreground, 12.0);
                    let points = words(points.to_string(), theme.card_foreground, 13.0);
                    Row::new([Widget::from(Expanded::new(name)), points.into()])
                });
                Expanded::new(row.map_or_else(|| SizedBox::shrink().into(), Widget::from))
            };
            Row::new([cell(pair.first()), cell(pair.get(1))])
                .spacing(24.0)
                .into()
        });
        parts.extend(abilities);
        let all = Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(10.0);
        frame(
            Padding::new(EdgeInsets::all(16.0), all),
            theme.card,
            theme.foreground,
        )
    }
}

impl From<CharacterSheet> for Widget {
    fn from(value: CharacterSheet) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from 8bitcn, <https://github.com/TheOrcDev/8bitcn-ui>, under the MIT License:
//
// Copyright (c) 2025 8bitcn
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
