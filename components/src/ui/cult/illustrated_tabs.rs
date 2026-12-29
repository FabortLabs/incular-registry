//! Tabs that explain themselves, next to the picture of the chosen one.

use super::super::{
    motion::glide,
    pressable::Pressable,
    roving::Direction,
    roving_group::{Choice, RovingGroup},
    theme::Theme,
};
use incular::{
    prelude::*,
    widgets::{KeyedSubtree, ValueKey},
};
use std::{rc::Rc, time::Duration};

/// One tab, and what is shown for it.
#[derive(Clone)]
pub struct IllustratedTab {
    title: String,
    text: String,
    badge: Option<String>,
    picture: Rc<dyn Fn() -> Widget>,
}

impl IllustratedTab {
    /// `picture` is built each time the tab is chosen, so that what moves in
    /// it starts again.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        text: impl Into<String>,
        picture: impl Fn() -> Widget + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            text: text.into(),
            badge: None,
            picture: Rc::new(picture),
        }
    }

    /// A word next to the title, such as "New".
    #[must_use]
    pub fn badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    fn control(&self, chosen: bool) -> Pressable {
        let own = self.clone();
        let text = self.text.clone();
        Pressable::new(self.title.clone(), move |theme, state| {
            own.look(theme, chosen, state.hovered)
        })
        .radius(10.0)
        .semantics(move |semantics| {
            semantics
                .role(SemanticRole::Tab)
                .selected(chosen)
                .description(text.clone())
        })
    }

    fn look(&self, theme: &Theme, chosen: bool, hovered: bool) -> Widget {
        let ink = if chosen || hovered {
            theme.foreground
        } else {
            theme.muted_foreground
        };
        let title = Text::new(self.title.clone()).style(Theme::label(ink));
        let badge: Option<Widget> = self.badge.as_ref().map(|badge| {
            Container::new()
                .padding(EdgeInsets::symmetric(6.0, 1.0))
                .decoration(
                    BoxDecoration::new()
                        .color(theme.muted)
                        .border(Border::new(1.0, theme.border))
                        .border_radius(BorderRadius::circular(8.0)),
                )
                .child(Text::new(badge.clone()).style(Theme::small(theme.muted_foreground)))
                .into()
        });
        let title = Row::new(std::iter::once(title.into()).chain(badge))
            .main_axis_size(MainAxisSize::Min)
            .spacing(8.0);
        let text = Text::new(self.text.clone()).style(Theme::small(theme.muted_foreground));
        let words = Column::new([Widget::from(title), text.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(4.0);
        let fill = if chosen {
            theme.accent
        } else {
            Color::TRANSPARENT
        };
        Container::new()
            .padding(EdgeInsets::all(12.0))
            .decoration(
                BoxDecoration::new()
                    .color(fill)
                    .border_radius(BorderRadius::circular(10.0)),
            )
            .child(words)
            .into()
    }
}

/// One Tab stop; the arrow keys choose. `chosen` counts from 0.
#[derive(Clone)]
pub struct IllustratedTabs {
    label: String,
    chosen: Signal<usize>,
    tabs: Rc<[IllustratedTab]>,
    height: f32,
}

impl IllustratedTabs {
    /// `label` says what the tabs are about, for assistive technology.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        chosen: Signal<usize>,
        tabs: impl IntoIterator<Item = IllustratedTab>,
    ) -> Self {
        Self {
            label: label.into(),
            chosen,
            tabs: tabs.into_iter().collect(),
            height: 260.0,
        }
    }

    /// Of the picture. Defaults to 260.
    #[must_use]
    pub const fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        /// With less room than this the picture goes below the tabs.
        const NARROW: f32 = 560.0;
        let chosen = self.chosen.get();
        let choices = self.tabs.iter().enumerate().map(|(index, tab)| {
            let (tab, signal) = (tab.clone(), self.chosen.clone());
            Choice {
                enabled: true,
                control: Rc::new(move |chosen| tab.control(chosen)),
                on_select: Rc::new(move || {
                    signal.set(index);
                }),
            }
        });
        let count = self.tabs.len();
        let list = RovingGroup::new(
            Direction::Vertical,
            choices,
            Some(chosen).filter(|chosen| *chosen < count),
            |controls| {
                Column::new(controls)
                    .main_axis_size(MainAxisSize::Min)
                    .cross_axis_alignment(CrossAxisAlignment::Stretch)
                    .spacing(4.0)
                    .into()
            },
        );
        let list = Semantics::new(list)
            .role(SemanticRole::TabList)
            .label(self.label.clone())
            .container(true)
            .explicit_child_nodes(true);
        let list = Widget::from(list);
        let picture = self.tabs.get(chosen).map(|tab| {
            let picture = (tab.picture)();
            let picture = glide(0.0, 1.0, Duration::from_millis(280), move |there| {
                Opacity::new(there, picture.clone()).into()
            });
            KeyedSubtree::new(ValueKey::new(chosen), picture)
        });
        let picture = Container::new()
            .height(self.height)
            .decoration(
                BoxDecoration::new()
                    .color(theme.muted)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius * 1.5)),
            )
            .child(picture.map_or_else(
                || SizedBox::shrink().into(),
                |picture| Widget::from(ClipRRect::new(theme.radius * 1.5, picture)),
            ));
        let picture = Widget::from(picture);
        LayoutBuilder::new(move |_, room| {
            if room.max_width() < NARROW {
                return Column::new([list.clone(), picture.clone()])
                    .main_axis_size(MainAxisSize::Min)
                    .cross_axis_alignment(CrossAxisAlignment::Stretch)
                    .spacing(16.0)
                    .into();
            }
            Row::new([
                Expanded::new(list.clone()).flex(2),
                Expanded::new(picture.clone()).flex(3),
            ])
            .spacing(24.0)
            .into()
        })
        .into()
    }
}

impl From<IllustratedTabs> for Widget {
    fn from(value: IllustratedTabs) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Cult UI, <https://github.com/nolly-studio/cult-ui>, under the MIT License:
//
// Copyright (c) 2023 Jordan-Gilliam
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
