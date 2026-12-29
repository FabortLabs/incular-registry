# Wizard

Steps in a bar, which opens to show the one you are at.

```sh
cargo incular add cult/wizard
```

- Works with incular 0.1.6
- Also adds: button, icon, motionprimitives/transition_panel, pressable, theme

## Usage

```rust
use crate::ui::{
    cult::wizard::{Wizard, WizardStep},
    input::Input, radio_group::{Radio, RadioGroup},
    switch::Switch, theme::Theme,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let name = Signal::new(String::new());
    let write = name.clone();
    let text = TextEditingController::new();
    let region = Signal::new(Some("Oslo"));
    let backups = Signal::new(true);
    let steps = [
        WizardStep::new("Name", move || {
            let write = write.clone();
            Input::new("Name of the project", text.clone())
                .placeholder("atlas")
                .on_change(move |text| {
                    write.set(text);
                })
                .into()
        })
        .ready(move || !name.get().trim().is_empty()),
        WizardStep::new("Region", move || {
            let regions = ["Oslo", "Dublin", "Osaka"];
            let regions = regions.map(|region| Radio::new(region, region));
            RadioGroup::new("Region", region.clone(), regions).into()
        }),
        WizardStep::new("Backups", move || {
            Switch::new("Back up every night", backups.clone()).into()
        }),
    ];
    let made = Signal::new(false);
    let done = made.clone();
    let wizard =
        Wizard::new("New project", Signal::new(0), Signal::new(true), steps).on_done(move || {
            done.set(true);
        });
    let told = Builder::new(move |context| {
        let told = if made.get() {
            "Your project is ready."
        } else {
            "Press a step to open or close it."
        };
        let style = Theme::small(Theme::of(context).muted_foreground);
        Text::new(told).style(style).into()
    });
    Column::new([Widget::from(wizard), told.into()])
        .main_axis_size(MainAxisSize::Min)
        .spacing(12.0)
        .into()
}
```

## ui/cult/wizard.rs

```rust
//! Steps in a bar, which opens to show the one you are at.

use super::super::{
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    motionprimitives::transition_panel::TransitionPanel,
    pressable::{Interaction, Pressable},
    theme::Theme,
};
use incular::{
    prelude::*,
    widgets::{AnimatedSize, ExcludeSemantics},
};
use std::{rc::Rc, time::Duration};

/// One step of a [`Wizard`].
#[derive(Clone)]
pub struct WizardStep {
    title: String,
    panel: Rc<dyn Fn() -> Widget>,
    ready: Rc<dyn Fn() -> bool>,
}

impl WizardStep {
    #[must_use]
    pub fn new(title: impl Into<String>, panel: impl Fn() -> Widget + 'static) -> Self {
        Self {
            title: title.into(),
            panel: Rc::new(panel),
            ready: Rc::new(|| true),
        }
    }

    /// The later steps can be reached once this returns true. Signals that it
    /// reads are followed.
    #[must_use]
    pub fn ready(mut self, ready: impl Fn() -> bool + 'static) -> Self {
        self.ready = Rc::new(ready);
        self
    }
}

/// `at` is the step, from 0, and `open` says whether it shows.
#[derive(Clone)]
pub struct Wizard {
    label: String,
    at: Signal<usize>,
    open: Signal<bool>,
    steps: Rc<[WizardStep]>,
    on_done: Rc<dyn Fn()>,
}

impl Wizard {
    /// `label` says what the steps are for, for assistive technology.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        at: Signal<usize>,
        open: Signal<bool>,
        steps: impl IntoIterator<Item = WizardStep>,
    ) -> Self {
        Self {
            label: label.into(),
            at,
            open,
            steps: steps.into_iter().collect(),
            on_done: Rc::new(|| {}),
        }
    }

    /// Runs when the last step is finished. The wizard closes itself.
    #[must_use]
    pub fn on_done(mut self, on_done: impl Fn() + 'static) -> Self {
        self.on_done = Rc::new(on_done);
        self
    }

    /// The first step that keeps the others from being reached.
    fn reach(&self) -> usize {
        let stop = self.steps.iter().position(|step| !(step.ready)());
        stop.unwrap_or(self.steps.len())
    }

    fn tab(&self, place: usize, at: usize, open: bool, reach: usize) -> Widget {
        let title = self.steps[place].title.clone();
        let (current, done) = (open && at == place, place < at);
        let (go, show) = (self.at.clone(), self.open.clone());
        Pressable::new(title.clone(), move |theme, state| {
            tab(theme, state, place, &title, current, done)
        })
        .enabled(place <= reach)
        .semantics(move |tab| tab.role(SemanticRole::Tab).selected(current))
        .on_press(move || {
            go.set(place);
            show.set(!current);
        })
        .into()
    }

    fn footer(&self, at: usize, reach: usize) -> Widget {
        let last = at + 1 == self.steps.len();
        let (back, next, on_done) = (self.at.clone(), self.at.clone(), self.on_done.clone());
        let open = self.open.clone();
        let back = Button::new("Back")
            .variant(ButtonVariant::Ghost)
            .enabled(at > 0)
            .on_press(move || {
                back.set(at.saturating_sub(1));
            });
        let next = Button::new(if last { "Finish" } else { "Next" })
            .enabled(reach > at)
            .on_press(move || {
                if last {
                    open.set(false);
                    on_done();
                } else {
                    next.set(at + 1);
                }
            });
        Row::new([back, next])
            .main_axis_alignment(MainAxisAlignment::SpaceBetween)
            .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let (at, open, reach) = (self.at.get(), self.open.get(), self.reach());
        let tabs = (0..self.steps.len()).map(|place| self.tab(place, at, open, reach));
        let tabs = Row::new(tabs).main_axis_size(MainAxisSize::Min);
        let tabs = SingleChildScrollView::new(tabs).scroll_direction(Axis::Horizontal);
        let tabs = Semantics::new(tabs)
            .role(SemanticRole::TabList)
            .label(self.label.clone())
            .container(true)
            .explicit_child_nodes(true);
        let mut parts: Vec<Widget> = vec![tabs.into()];
        if open {
            let steps = self.steps.clone();
            let panel = TransitionPanel::new(self.at.clone(), move |place| {
                let step = steps.get(place);
                step.map_or_else(|| SizedBox::shrink().into(), |step| (step.panel)())
            });
            let line = Container::new().height(1.0).color(theme.border);
            let panel = Column::new([panel.into(), self.footer(at, reach)])
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .spacing(16.0);
            parts.push(line.into());
            parts.push(Padding::new(EdgeInsets::all(16.0), panel).into());
        }
        let parts = Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        let radius = theme.radius + 2.0;
        let frame = BoxDecoration::new()
            .color(theme.background)
            .border(Border::new(1.0, theme.border))
            .border_radius(BorderRadius::circular(radius));
        Container::new()
            .decoration(frame)
            .child(ClipRRect::new(
                radius,
                AnimatedSize::new(Duration::from_millis(250), parts)
                    .alignment(Alignment::TOP_CENTER),
            ))
            .into()
    }
}

fn tab(
    theme: &Theme,
    state: Interaction,
    place: usize,
    title: &str,
    current: bool,
    done: bool,
) -> Widget {
    let ink = if current || state.hovered && state.enabled {
        theme.foreground
    } else {
        theme.muted_foreground
    };
    let (fill, on) = if done || current {
        (theme.primary, theme.primary_foreground)
    } else {
        (theme.muted, theme.muted_foreground)
    };
    let number = if done {
        icon(Glyph::Check, 12.0, on)
    } else {
        let number = Text::new((place + 1).to_string());
        number.style(Theme::small(on).font_size(11.0)).into()
    };
    let number = Container::new()
        .width(20.0)
        .height(20.0)
        .alignment(Alignment::CENTER)
        .decoration(
            BoxDecoration::new()
                .color(fill)
                .border_radius(BorderRadius::circular(10.0)),
        )
        .child(ExcludeSemantics::new(number));
    let back = if current {
        theme.muted
    } else {
        theme.background
    };
    let content = Row::new([
        Widget::from(number),
        Text::new(title).style(Theme::label(ink)).into(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(8.0);
    let tab = Container::new()
        .height(48.0)
        .padding(EdgeInsets::symmetric(16.0, 0.0))
        .color(back)
        .child(content);
    Opacity::new(if state.enabled { 1.0 } else { 0.5 }, tab).into()
}

impl From<Wizard> for Widget {
    fn from(value: Wizard) -> Self {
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
