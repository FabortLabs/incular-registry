# Check alert

Why something cannot go out yet, and what to do about it.

```sh
cargo incular add kokonutui/check_alert
```

- Works with incular 0.1.6
- Also adds: button, drawing, icon, marks, motion, pressable, spinner, theme

## Usage

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    countdown::{countdown, pause},
    kokonutui::check_alert::{Check, CheckAlert, CheckState, Deployment},
};
use incular::{prelude::*, widgets::{KeyedSubtree, ValueKey}};
use std::time::Duration;

fn checks() -> Vec<Check> {
    vec![
        Check::passed("Build"),
        Check::failed("Unit tests", "2 failed in checkout.test"),
        Check::passed("Lint"),
        Check::failed("Type check", "Price is missing in cart.rs"),
    ]
}

#[derive(Clone)]
struct Run {
    checks: Signal<Vec<Check>>,
    deployment: Signal<Deployment>,
    shown: Signal<bool>,
}

impl Run {
    /// Starts the first check that has not passed.
    fn next(&self) {
        self.checks.update(|checks| {
            let mut left = checks.iter_mut();
            if let Some(check) = left.find(|check| check.state != CheckState::Passed) {
                check.state = CheckState::Running;
            }
        });
    }

    /// The work of a real app, as time that goes by.
    fn work(&self) -> Widget {
        let checks = self.checks.get();
        let running = |check: &Check| check.state == CheckState::Running;
        if let Some(index) = checks.iter().position(running) {
            let run = self.clone();
            let check = pause(Duration::from_millis(900), SizedBox::shrink(), move || {
                run.checks
                    .update(|checks| checks[index].state = CheckState::Passed);
                run.next();
            });
            return KeyedSubtree::new(ValueKey::new(index), check).into();
        }
        if matches!(self.deployment.get(), Deployment::Running(_)) {
            let run = self.clone();
            return pause(Duration::from_millis(1800), SizedBox::shrink(), move || {
                run.deployment.set(Deployment::Done);
            });
        }
        SizedBox::shrink().into()
    }

    fn alert(&self) -> Widget {
        let (retry, deploy, dismiss) = (self.clone(), self.clone(), self.shown.clone());
        let deployment = self.deployment.get();
        let alert = CheckAlert::new("main · 4f2a91c", self.checks.get())
            .on_retry(move || retry.next())
            .on_deploy(move || {
                deploy.deployment.set(Deployment::Running(0.0));
            })
            .on_dismiss(move || {
                dismiss.set(false);
            });
        if deployment == Deployment::Running(0.0) {
            return countdown(
                Duration::from_millis(1800),
                || {},
                move |part| alert.clone().deployment(Deployment::Running(part)).into(),
            );
        }
        alert.deployment(deployment).into()
    }
}

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Run {
            checks: Signal::new(checks()),
            deployment: Signal::new(Deployment::Waiting),
            shown: Signal::new(true),
        },
        |run, _| {
            let alert = if run.shown.get() {
                run.alert()
            } else {
                let run = run.clone();
                Button::new("Bring the alert back")
                    .variant(ButtonVariant::Outline)
                    .on_press(move || {
                        run.checks.set(checks());
                        run.deployment.set(Deployment::Waiting);
                        run.shown.set(true);
                    })
                    .into()
            };
            let work = Positioned::new(run.work()).left(0.0).top(0.0);
            SizedBox::new()
                .width(420.0)
                .child(Stack::new([alert, work.into()]))
                .into()
        },
    )
}
```

## ui/kokonutui/check_alert.rs

```rust
//! Why something cannot go out yet, and what to do about it.

use super::super::{
    button::{Button, ButtonSize, ButtonVariant},
    drawing::{drawing, fade, stroke},
    icon::{Glyph, icon},
    marks::{Mark, mark},
    motion::glide,
    pressable::Pressable,
    spinner::Spinner,
    theme::{Theme, hex, mix},
};
use incular::{
    prelude::*,
    widgets::{AnimatedSize, ClipRect},
};
use std::{f32::consts::PI, rc::Rc, time::Duration};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CheckState {
    Failed,
    Running,
    Passed,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Check {
    pub name: String,
    pub state: CheckState,
    /// What went wrong.
    pub detail: Option<String>,
}

impl Check {
    #[must_use]
    pub fn passed(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            state: CheckState::Passed,
            detail: None,
        }
    }

    #[must_use]
    pub fn failed(name: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            state: CheckState::Failed,
            detail: Some(detail.into()),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Deployment {
    #[default]
    Waiting,
    /// The part that is done, from 0 to 1.
    Running(f32),
    Done,
}

/// What the checks and the deployment come to.
#[derive(Clone, Copy, Eq, PartialEq)]
enum Phase {
    Failed,
    Checking,
    Ready,
    Deploying,
    Deployed,
}

/// The checks and the deployment are yours: run them in the callbacks and
/// build the alert again with what has changed.
#[derive(Clone)]
pub struct CheckAlert {
    target: String,
    checks: Rc<[Check]>,
    deployment: Deployment,
    on_retry: Option<Rc<dyn Fn()>>,
    on_deploy: Option<Rc<dyn Fn()>>,
    on_dismiss: Option<Rc<dyn Fn()>>,
}

const GOOD: Color = hex(0x0010_b981);
const BAD: Color = hex(0x00f4_3f5e);

impl CheckAlert {
    /// `target` is what the checks ran on, such as "main · 4f2a91c".
    #[must_use]
    pub fn new(target: impl Into<String>, checks: impl IntoIterator<Item = Check>) -> Self {
        Self {
            target: target.into(),
            checks: checks.into_iter().collect(),
            deployment: Deployment::default(),
            on_retry: None,
            on_deploy: None,
            on_dismiss: None,
        }
    }

    #[must_use]
    pub const fn deployment(mut self, deployment: Deployment) -> Self {
        self.deployment = deployment;
        self
    }

    /// Without it there is no button to run the failed checks again.
    #[must_use]
    pub fn on_retry(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_retry = Some(Rc::new(callback));
        self
    }

    /// Without it there is no button to deploy.
    #[must_use]
    pub fn on_deploy(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_deploy = Some(Rc::new(callback));
        self
    }

    /// Without it the alert cannot be closed.
    #[must_use]
    pub fn on_dismiss(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(callback));
        self
    }

    fn passed(&self) -> usize {
        let checks = self.checks.iter();
        checks
            .filter(|check| check.state == CheckState::Passed)
            .count()
    }

    fn phase(&self) -> Phase {
        match self.deployment {
            Deployment::Running(_) => Phase::Deploying,
            Deployment::Done => Phase::Deployed,
            Deployment::Waiting if self.passed() == self.checks.len() => Phase::Ready,
            Deployment::Waiting => {
                let running = |check: &Check| check.state == CheckState::Running;
                if self.checks.iter().any(running) {
                    Phase::Checking
                } else {
                    Phase::Failed
                }
            }
        }
    }

    fn message(&self, phase: Phase) -> (&'static str, String) {
        let (all, left) = (self.checks.len(), self.checks.len() - self.passed());
        let target = &self.target;
        match phase {
            Phase::Failed => {
                let checks = if all == 1 { "check" } else { "checks" };
                let message = format!("{left} of {all} {checks} failed on {target}");
                ("Deploy blocked", message)
            }
            Phase::Checking => ("Running checks again", format!("{left} left on {target}")),
            Phase::Ready if all == 1 => ("Ready to deploy", "The check passed".to_owned()),
            Phase::Ready => ("Ready to deploy", format!("All {all} checks passed")),
            Phase::Deploying => ("Deploying", "Uploading to production".to_owned()),
            Phase::Deployed => ("Deployed", "Live on production".to_owned()),
        }
    }

    fn head(&self, phase: Phase, theme: &Theme) -> Widget {
        let (title, message) = self.message(phase);
        let style = Theme::label(theme.foreground).font_weight(FontWeight::W600);
        let muted = Theme::small(mix(theme.muted_foreground, theme.foreground, 30));
        let texts = Column::new([
            Text::new(title).style(style),
            Text::new(message).style(muted),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(2.0);
        let texts = Semantics::new(texts)
            .role(if phase == Phase::Failed {
                SemanticRole::Alert
            } else {
                SemanticRole::Status
            })
            .live_region(true)
            .container(true);
        let mut parts = vec![Widget::from(Expanded::new(texts))];
        parts.extend(self.on_dismiss.clone().map(|dismiss| {
            Button::icon("Dismiss", |color| icon(Glyph::Close, 14.0, color))
                .variant(ButtonVariant::Ghost)
                .on_press(move || dismiss())
                .into()
        }));
        Row::new(parts)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .into()
    }

    fn buttons(&self, phase: Phase, open: &Signal<bool>) -> Option<Widget> {
        let mut buttons: Vec<Widget> = Vec::new();
        match phase {
            Phase::Deploying | Phase::Deployed => return None,
            Phase::Checking => {}
            Phase::Failed => {
                let failed = self.checks.len() - self.passed();
                buttons.extend(self.on_retry.clone().map(|retry| {
                    Button::new(format!("Retry {failed} failed"))
                        .size(ButtonSize::Small)
                        .on_press(move || retry())
                        .into()
                }));
            }
            Phase::Ready => buttons.extend(self.on_deploy.clone().map(|deploy| {
                Button::new("Deploy")
                    .size(ButtonSize::Small)
                    .leading(|color| mark(Mark::ArrowUp, 14.0, color))
                    .on_press(move || deploy())
                    .into()
            })),
        }
        let (shown, own) = (open.get(), open.clone());
        let label = if shown { "Hide checks" } else { "Show checks" };
        let more = Pressable::new(label, move |theme, state| {
            let color = if state.hovered {
                theme.foreground
            } else {
                mix(theme.muted_foreground, theme.foreground, 30)
            };
            let turn = if shown { PI } else { 0.0 };
            let chevron = glide(turn, turn, Duration::from_millis(200), move |turn: f32| {
                Transform::rotation(turn, icon(Glyph::ChevronDown, 14.0, color)).into()
            });
            let row = Row::new([Text::new(label).style(Theme::label(color)).into(), chevron]);
            Container::new()
                .height(32.0)
                .padding(EdgeInsets::symmetric(10.0, 0.0))
                .child(row.main_axis_size(MainAxisSize::Min).spacing(4.0))
                .into()
        })
        .semantics(move |own| own.expanded(shown))
        .on_press(move || own.update(|open| *open = !*open));
        buttons.push(more.into());
        let buttons = Wrap::new(buttons).spacing(8.0).run_spacing(8.0);
        Some(Padding::new(EdgeInsets::only(0.0, 12.0, 0.0, 0.0), buttons).into())
    }

    fn build(&self, open: &Signal<bool>, theme: &Theme) -> Widget {
        let phase = self.phase();
        let mut parts = vec![self.head(phase, theme)];
        if open.get() && phase != Phase::Deployed {
            parts.extend(self.checks.iter().map(|check| row(check, theme)));
        }
        parts.extend(self.buttons(phase, open));
        let parts = Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        let parts =
            AnimatedSize::new(Duration::from_millis(250), parts).alignment(Alignment::TOP_LEFT);
        let content = Row::new([
            sign(phase),
            Expanded::new(Padding::new(EdgeInsets::only(0.0, 2.0, 0.0, 0.0), parts)).into(),
        ])
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(12.0);
        let content = Padding::new(EdgeInsets::all(16.0), content);

        // Green comes in from the start as checks pass.
        let green = match phase {
            Phase::Failed => 0.0,
            Phase::Checking => share(self.passed(), self.checks.len()),
            Phase::Ready | Phase::Deploying | Phase::Deployed => 1.0,
        };
        let theme = *theme;
        let wash = glide(green, green, Duration::from_millis(600), move |green| {
            Stack::new([
                Positioned::fill(card(BAD, &theme)),
                Positioned::fill(shown_to(green, card(GOOD, &theme))),
            ])
            .into()
        });
        let mut layers = vec![Positioned::fill(wash).into(), Widget::from(content)];
        if let Deployment::Running(part) = self.deployment {
            let part = part.clamp(0.0, 1.0);
            let line = glide(0.0, part, Duration::from_millis(200), |part| {
                let line = Container::new().height(3.0).color(GOOD);
                FractionallySizedBox::new(line)
                    .width_factor(part)
                    .alignment(Alignment::CENTER_LEFT)
                    .into()
            });
            layers.push(
                Positioned::new(line)
                    .left(0.0)
                    .right(0.0)
                    .bottom(0.0)
                    .into(),
            );
        }
        ClipRRect::new(BorderRadius::circular(RADIUS), Stack::new(layers)).into()
    }
}

const RADIUS: f32 = 16.0;

fn share(part: usize, all: usize) -> f32 {
    let number = |count: usize| u16::try_from(count).map_or(65_535.0, f32::from);
    number(part) / number(all.max(1))
}

fn card(color: Color, theme: &Theme) -> Widget {
    Container::new()
        .decoration(
            BoxDecoration::new()
                .color(mix(theme.card, color, 10))
                .border(Border::new(1.0, mix(theme.card, color, 35)))
                .border_radius(BorderRadius::circular(RADIUS)),
        )
        .into()
}

/// The first part of `child`, which keeps its size.
fn shown_to(part: f32, child: Widget) -> Widget {
    LayoutBuilder::new(move |_, constraints| {
        let (width, height) = (constraints.max_width(), constraints.max_height());
        let child = SizedBox::new()
            .width(width)
            .height(height)
            .child(child.clone());
        let clipped = Align::new(Alignment::TOP_LEFT, child).width_factor(part);
        Align::new(Alignment::TOP_LEFT, ClipRect::new(clipped)).into()
    })
    .into()
}

fn sign(phase: Phase) -> Widget {
    let white = hex(0x00ff_ffff);
    let (color, sign) = match phase {
        Phase::Failed => (BAD, mark(Mark::Alert, 16.0, white)),
        Phase::Checking => (
            hex(0x000e_a5e9),
            Spinner::new("Running").size(16.0).color(white).into(),
        ),
        Phase::Ready | Phase::Deploying => (GOOD, icon(Glyph::Check, 16.0, white)),
        Phase::Deployed => (GOOD, mark(Mark::ArrowUp, 16.0, white)),
    };
    Container::new()
        .width(28.0)
        .height(28.0)
        .alignment(Alignment::CENTER)
        .decoration(
            BoxDecoration::new()
                .color(color)
                .border_radius(BorderRadius::circular(14.0)),
        )
        .child(sign)
        .into()
}

fn row(check: &Check, theme: &Theme) -> Widget {
    let (word, sign) = match check.state {
        CheckState::Running => (
            "Running",
            Spinner::new("Running")
                .size(16.0)
                .color(hex(0x000e_a5e9))
                .into(),
        ),
        CheckState::Passed => ("Passed", glyph(true)),
        CheckState::Failed => ("Failed", glyph(false)),
    };
    let muted = mix(theme.muted_foreground, theme.foreground, 30);
    let name = Text::new(check.name.clone())
        .style(Theme::small(theme.foreground).font_weight(FontWeight::MEDIUM));
    let word = Text::new(word).style(Theme::small(muted));
    let mut texts: Vec<Widget> =
        vec![Row::new([Widget::from(Expanded::new(name)), word.into()]).into()];
    let detail = check.detail.clone();
    texts.extend(
        detail
            .filter(|_| check.state != CheckState::Passed)
            .map(|detail| {
                Text::new(detail)
                    .style(Theme::mono(Theme::small(muted)))
                    .into()
            }),
    );
    let texts = Column::new(texts)
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch);
    let row = Row::new([sign, Expanded::new(texts).into()])
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(10.0);
    Padding::new(EdgeInsets::only(0.0, 10.0, 0.0, 0.0), row).into()
}

/// A tick or a cross on a faint disc.
fn glyph(passed: bool) -> Widget {
    let color = if passed { GOOD } else { BAD };
    glide(0.0, 1.0, Duration::from_millis(250), move |part: f32| {
        drawing(
            Size::new(16.0, 16.0),
            (part, passed, color),
            |(part, passed, color), canvas, _| {
                let at = Offset::new;
                canvas.draw_circle(at(8.0, 8.0), 8.0, &Paint::new().color(fade(*color, 0.15)));
                let line = stroke(*color, 1.8);
                let lines = if *passed {
                    [
                        (at(5.0, 8.2), at(7.0, 10.2)),
                        (at(7.0, 10.2), at(11.0, 6.0)),
                    ]
                } else {
                    [
                        (at(5.8, 5.8), at(10.2, 10.2)),
                        (at(10.2, 5.8), at(5.8, 10.2)),
                    ]
                };
                // One after the other.
                for ((from, to), start) in lines.into_iter().zip([0.0, 0.5]) {
                    let along = ((part - start) * 2.0).clamp(0.0, 1.0);
                    if along > 0.0 {
                        let to = at(
                            (to.x - from.x).mul_add(along, from.x),
                            (to.y - from.y).mul_add(along, from.y),
                        );
                        canvas.draw_line(from, to, &line);
                    }
                }
            },
        )
    })
}

impl From<CheckAlert> for Widget {
    fn from(value: CheckAlert) -> Self {
        Self::with_mounted_value(
            || Signal::new(true),
            move |open, context| value.build(open, &Theme::of(context)),
        )
    }
}

// Adapted from Kokonut UI, <https://github.com/kokonut-labs/kokonutui>, under the MIT License:
//
// Copyright (c) 2025 kokonutUI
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
