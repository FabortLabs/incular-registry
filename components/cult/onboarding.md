# Onboarding

What a new user sees first: a few pages with a picture, choices or tips.

```sh
cargo incular add cult/onboarding
```

- Works with incular 0.1.6
- Also adds: button, icon, motionprimitives/transition_panel, pressable, theme

## Usage

```rust
use crate::ui::{
    cult::{
        onboarding::{Onboarding, OnboardingPage, choices, tips},
        section_band::{BandShape, SectionBand},
    },
    theme::{Theme, hex},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let picture = || -> Widget {
        let hills = SectionBand::new(BandShape::Waves(3))
            .height(70.0)
            .color(hex(0x3f_7d_58));
        Container::new()
            .height(150.0)
            .decoration(
                BoxDecoration::new()
                    .color(hex(0xbf_e3_f2))
                    .border_radius(BorderRadius::circular(10.0)),
            )
            .child(ClipRRect::new(
                10.0,
                Align::new(Alignment::BOTTOM_CENTER, hills),
            ))
            .into()
    };
    let chosen = Signal::new(vec![0]);
    let pages = [
        OnboardingPage::new(
            "Welcome to Trail",
            "Plan your walks and find them again.",
            picture,
        ),
        OnboardingPage::new(
            "What do you like?",
            "We show you such walks first.",
            move || choices("Interests", ["Forests", "Mountains", "Coasts"], &chosen),
        ),
        OnboardingPage::new("Before you go", "Three things that help.", || {
            Builder::new(|context| {
                let advice = [
                    "Save the map for when you have no signal.",
                    "Tell a friend when you will be back.",
                    "Press the flag to mark a place.",
                ];
                tips(&Theme::of(context), advice)
            })
            .into()
        }),
    ];
    let at = Signal::new(0);
    let again = at.clone();
    Onboarding::new(at, pages)
        .on_done(move || {
            again.set(0);
        })
        .into()
}

/// Tips
pub fn advice() -> Widget {
    Builder::new(|context| {
        let advice = [
            "Save the map for when you have no signal.",
            "Tell a friend when you will be back.",
        ];
        tips(&Theme::of(context), advice)
    })
    .into()
}
```

## Examples

### Choices

```rust
use crate::ui::cult::onboarding::choices;
use incular::prelude::*;

pub fn questions() -> Widget {
    choices(
        "Interests",
        ["Forests", "Mountains", "Coasts"],
        &Signal::new(vec![1]),
    )
}
```

### Tips

```rust
use crate::ui::{cult::onboarding::tips, theme::Theme};
use incular::prelude::*;

pub fn advice() -> Widget {
    Builder::new(|context| {
        let advice = [
            "Save the map for when you have no signal.",
            "Tell a friend when you will be back.",
        ];
        tips(&Theme::of(context), advice)
    })
    .into()
}
```

## ui/cult/onboarding.rs

```rust
//! What a new user sees first: a few pages with a picture, choices or tips.

use super::super::{
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    motionprimitives::transition_panel::TransitionPanel,
    pressable::Pressable,
    theme::Theme,
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::rc::Rc;

/// One page of an [`Onboarding`].
#[derive(Clone)]
pub struct OnboardingPage {
    title: String,
    text: String,
    content: Rc<dyn Fn() -> Widget>,
}

impl OnboardingPage {
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        text: impl Into<String>,
        content: impl Fn() -> Widget + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            text: text.into(),
            content: Rc::new(content),
        }
    }
}

/// `at` is the page that shows, from 0.
#[derive(Clone)]
pub struct Onboarding {
    at: Signal<usize>,
    pages: Rc<[OnboardingPage]>,
    on_done: Rc<dyn Fn()>,
}

impl Onboarding {
    #[must_use]
    pub fn new(at: Signal<usize>, pages: impl IntoIterator<Item = OnboardingPage>) -> Self {
        Self {
            at,
            pages: pages.into_iter().collect(),
            on_done: Rc::new(|| {}),
        }
    }

    /// Runs after the last page, or when the user skips the rest.
    #[must_use]
    pub fn on_done(mut self, on_done: impl Fn() + 'static) -> Self {
        self.on_done = Rc::new(on_done);
        self
    }

    fn dots(&self, theme: &Theme, at: usize) -> Widget {
        let count = self.pages.len();
        let dots = (0..count).map(|place| {
            let color = if place == at {
                theme.primary
            } else {
                theme.border
            };
            let width = if place == at { 20.0 } else { 6.0 };
            Container::new().width(width).height(6.0).decoration(
                BoxDecoration::new()
                    .color(color)
                    .border_radius(BorderRadius::circular(3.0)),
            )
        });
        let dots = Row::new(dots)
            .main_axis_size(MainAxisSize::Min)
            .spacing(6.0);
        Semantics::new(dots)
            .role(SemanticRole::Image)
            .label(format!("Step {} of {count}", at + 1))
            .live_region(true)
            .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let last = self.pages.len().saturating_sub(1);
        let at = self.at.get().min(last);
        let pages = self.pages.clone();
        let colors = *theme;
        let page = TransitionPanel::new(self.at.clone(), move |at| {
            let Some(page) = pages.get(at) else {
                return SizedBox::shrink().into();
            };
            let title = Text::new(page.title.clone())
                .style(Theme::title(colors.foreground).font_size(20.0))
                .align(TextAlign::Center);
            let text = Text::new(page.text.clone())
                .style(Theme::text(colors.muted_foreground))
                .align(TextAlign::Center);
            let words = Column::new([title, text])
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .spacing(6.0);
            Column::new([(page.content)(), words.into()])
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .spacing(20.0)
                .into()
        });
        let (next, skip) = (self.at.clone(), self.on_done.clone());
        let done = self.on_done.clone();
        let next = Button::new(if at == last {
            "Get started"
        } else {
            "Continue"
        })
        .on_press(move || {
            if at == last {
                done();
            } else {
                next.set(at + 1);
            }
        });
        let first = if at == 0 {
            Button::new("Skip")
                .variant(ButtonVariant::Ghost)
                .on_press(move || skip())
        } else {
            let back = self.at.clone();
            Button::new("Back")
                .variant(ButtonVariant::Ghost)
                .on_press(move || {
                    back.set(at - 1);
                })
        };
        let footer = Row::new([Widget::from(first), self.dots(theme, at), next.into()])
            .main_axis_alignment(MainAxisAlignment::SpaceBetween);
        Container::new()
            .padding(EdgeInsets::all(20.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.background)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius + 6.0)),
            )
            .child(
                Column::new([Widget::from(page), footer.into()])
                    .main_axis_size(MainAxisSize::Min)
                    .cross_axis_alignment(CrossAxisAlignment::Stretch)
                    .spacing(24.0),
            )
            .into()
    }
}

/// Answers to choose any number of. `chosen` holds their places.
#[must_use]
pub fn choices(
    label: impl Into<String>,
    answers: impl IntoIterator<Item = impl Into<String>>,
    chosen: &Signal<Vec<usize>>,
) -> Widget {
    let answers = answers.into_iter().map(Into::into).enumerate();
    let answers = answers.map(|(place, answer): (usize, String)| {
        let chosen = chosen.clone();
        Builder::new(move |_| {
            let on = chosen.get().contains(&place);
            let (text, change) = (answer.clone(), chosen.clone());
            Pressable::new(answer.clone(), move |theme, state| {
                let line = if on { theme.primary } else { theme.border };
                let fill = if on || state.hovered {
                    theme.accent
                } else {
                    theme.background
                };
                let mark = if on {
                    icon(Glyph::Check, 16.0, theme.foreground)
                } else {
                    SizedBox::new().width(16.0).into()
                };
                Container::new()
                    .height(44.0)
                    .padding(EdgeInsets::symmetric(14.0, 0.0))
                    .decoration(
                        BoxDecoration::new()
                            .color(fill)
                            .border(Border::new(1.0, line))
                            .border_radius(BorderRadius::circular(theme.radius)),
                    )
                    .child(
                        Row::new([
                            Text::new(text.clone())
                                .style(Theme::label(theme.foreground))
                                .into(),
                            mark,
                        ])
                        .main_axis_alignment(MainAxisAlignment::SpaceBetween),
                    )
                    .into()
            })
            .semantics(move |answer| answer.role(SemanticRole::Checkbox).checked(on))
            .on_press(move || {
                change.update(|chosen| {
                    if on {
                        chosen.retain(|other| *other != place);
                    } else {
                        chosen.push(place);
                    }
                });
            })
            .into()
        })
    });
    let answers = Column::new(answers)
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(8.0);
    Semantics::new(answers)
        .role(SemanticRole::Group)
        .label(label.into())
        .container(true)
        .explicit_child_nodes(true)
        .into()
}

/// Short advice, with numbers.
#[must_use]
pub fn tips(theme: &Theme, tips: impl IntoIterator<Item = impl Into<String>>) -> Widget {
    let tips = (1_u32..).zip(tips).map(|(number, tip)| {
        let number = Container::new()
            .width(24.0)
            .height(24.0)
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(theme.muted)
                    .border_radius(BorderRadius::circular(12.0)),
            )
            .child(Text::new(number.to_string()).style(Theme::small(theme.foreground)));
        let tip = Text::new(tip.into()).style(Theme::text(theme.foreground));
        Row::new([
            ExcludeSemantics::new(number).into(),
            Widget::from(Expanded::new(tip)),
        ])
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(12.0)
    });
    Column::new(tips)
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(12.0)
        .into()
}

impl From<Onboarding> for Widget {
    fn from(value: Onboarding) -> Self {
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
```
