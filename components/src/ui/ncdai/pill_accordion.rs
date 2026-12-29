//! Pills over a picture that grow into cards, one at a time.

use super::super::{
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    pressable::Pressable,
    theme::Theme,
};
use incular::{
    prelude::*,
    widgets::{AnimatedSize, AnimatedSwitcher},
};
use std::{rc::Rc, time::Duration};

#[derive(Clone)]
pub struct Pill {
    title: String,
    text: String,
    picture: Option<Widget>,
}

impl Pill {
    /// `title` is on the pill. The card says `text`.
    #[must_use]
    pub fn new(title: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            text: text.into(),
            picture: None,
        }
    }

    /// What is behind the pills while this one is open. It fills its place.
    #[must_use]
    pub fn picture(mut self, picture: impl Into<Widget>) -> Self {
        self.picture = Some(picture.into());
        self
    }
}

/// Which one is open is a signal you own. Escape closes it.
#[derive(Clone)]
pub struct PillAccordion {
    label: String,
    pills: Rc<[Pill]>,
    open: Signal<Option<usize>>,
    picture: Widget,
    height: f32,
}

impl PillAccordion {
    /// `picture` is behind the pills while all are closed.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        open: Signal<Option<usize>>,
        picture: impl Into<Widget>,
        pills: impl IntoIterator<Item = Pill>,
    ) -> Self {
        Self {
            label: label.into(),
            pills: pills.into_iter().collect(),
            open,
            picture: picture.into(),
            height: 460.0,
        }
    }

    /// Defaults to 460.
    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    fn pill(&self, index: usize) -> Widget {
        let pill = self.pills[index].clone();
        let open = self.open.get() == Some(index);
        let (press, escape, said) = (self.open.clone(), self.open.clone(), pill.text.clone());
        // It stays one button, so that the focus stays on it.
        let button = Pressable::new(pill.title.clone(), move |theme, state| {
            let fill = if state.hovered && !open {
                theme.accent
            } else {
                theme.popover
            };
            let title = Theme::label(theme.popover_foreground).font_size(15.0);
            let inside: Widget = if open {
                let text = Theme::text(theme.muted_foreground).line_height_absolute(22.0);
                let text = [(pill.title.clone(), title), (pill.text.clone(), text)];
                let text = text.map(|(text, style)| Text::new(text).style(style));
                let text = Column::new(text)
                    .main_axis_size(MainAxisSize::Min)
                    .cross_axis_alignment(CrossAxisAlignment::Start)
                    .spacing(8.0);
                Container::new()
                    .constraints(Constraints::new(0.0, 300.0, 0.0, f32::INFINITY))
                    .padding(EdgeInsets::all(24.0))
                    .child(text)
                    .into()
            } else {
                let plus = Container::new()
                    .padding(EdgeInsets::all(3.0))
                    .decoration(
                        BoxDecoration::new()
                            .border(Border::new(1.5, theme.popover_foreground))
                            .border_radius(BorderRadius::circular(12.0)),
                    )
                    .child(icon(Glyph::Plus, 14.0, theme.popover_foreground));
                let title = Text::new(pill.title.clone())
                    .style(title)
                    .max_lines(Some(1));
                let row = Row::new([Widget::from(plus), Flexible::new(title).into()])
                    .main_axis_size(MainAxisSize::Min)
                    .spacing(12.0);
                Container::new()
                    .padding(EdgeInsets::only(16.0, 14.0, 28.0, 14.0))
                    .child(row)
                    .into()
            };
            Container::new()
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border(Border::new(1.0, theme.border))
                        .border_radius(BorderRadius::circular(CORNER)),
                )
                .child(
                    AnimatedSize::new(Duration::from_millis(350), inside).curve(Curve::EaseInOut),
                )
                .into()
        });
        button
            .radius(CORNER)
            .semantics(move |semantics| {
                let semantics = semantics.expanded(open);
                if open {
                    semantics.description(said.clone())
                } else {
                    semantics
                }
            })
            .on_key(move |event| {
                let closes = event.code == Code::Escape && escape.get_untracked().is_some();
                if closes {
                    escape.set(None);
                }
                closes
            })
            .on_press(move || {
                press.set((!open).then_some(index));
            })
            .into()
    }

    /// A round button that opens `goal`, or closes when there is none.
    fn go(&self, label: &str, glyph: Glyph, enabled: bool, goal: Option<usize>) -> Widget {
        let open = self.open.clone();
        Button::icon(label, move |color| icon(glyph, 16.0, color))
            .variant(ButtonVariant::Outline)
            .enabled(enabled)
            .on_press(move || {
                open.set(goal);
            })
            .into()
    }
}

const CORNER: f32 = 26.0;

impl From<PillAccordion> for Widget {
    fn from(value: PillAccordion) -> Self {
        Builder::new(move |context| {
            let theme = Theme::of(context);
            let open = value.open.get();
            let own = open.and_then(|index| value.pills.get(index)?.picture.clone());
            // Pills without a picture share the first one.
            let key = own.as_ref().and(open);
            let picture = own.unwrap_or_else(|| value.picture.clone());
            let picture = KeyedSubtree::new(ValueKey::new(key), picture);
            let picture = AnimatedSwitcher::new(Duration::from_millis(400), Some(picture.into()));
            let pills = (0..value.pills.len()).map(|index| value.pill(index));
            let pills = Column::new(pills)
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .spacing(12.0);
            let mut row = vec![];
            if let Some(index) = open {
                let last = index + 1 >= value.pills.len();
                let ways = [
                    value.go(
                        "Previous",
                        Glyph::ChevronUp,
                        index > 0,
                        Some(index.saturating_sub(1)),
                    ),
                    value.go("Next", Glyph::ChevronDown, !last, Some(index + 1)),
                ];
                let ways = Column::new(ways).main_axis_size(MainAxisSize::Min);
                row.push(Self::from(ways.spacing(10.0)));
            }
            // Always the last one, or the focus would be lost.
            let pills = KeyedSubtree::new(ValueKey::new("pills"), pills);
            row.push(Flexible::new(pills).into());
            let row = Row::new(row).spacing(16.0);
            let row = Container::new()
                .padding(EdgeInsets::all(24.0))
                .alignment(Alignment::CENTER_LEFT)
                .child(row);
            let mut layers: Vec<Self> = vec![
                Positioned::fill(picture).into(),
                Positioned::fill(row).into(),
            ];
            if open.is_some() {
                let close = value.go("Close", Glyph::Close, true, None);
                layers.push(Positioned::new(close).top(16.0).right(16.0).into());
            }
            let all = SizedBox::new()
                .width(f32::INFINITY)
                .height(value.height)
                .child(Stack::new(layers));
            let all = ClipRRect::new(BorderRadius::circular(theme.radius * 2.0), all);
            Semantics::new(all)
                .role(SemanticRole::Group)
                .label(value.label.clone())
                .container(true)
                .explicit_child_nodes(true)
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
