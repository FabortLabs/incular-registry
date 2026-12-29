# Task toaster

Work that goes on behind the page, in a corner: what is under way, what went well and what did not.

```sh
cargo incular add kokonutui/task_toaster
```

- Works with incular 0.1.6
- Also adds: button, countdown, drawing, icon, motion, spinner, theme

## Usage

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    countdown::pause, kokonutui::task_toaster::{TaskToast, TaskToaster, TaskToasts},
};
use incular::{prelude::*, widgets::{KeyedSubtree, ValueKey}};
use std::time::Duration;

const PAGES: u16 = 24;

/// Work that is under way, by the toast that tells about it.
#[derive(Clone, Copy, Eq, PartialEq)]
enum Work {
    Publish(u16),
    Invite { fails: bool },
}

#[derive(Clone)]
struct Tasks {
    toasts: TaskToasts,
    work: Signal<Vec<(u64, Work)>>,
}

fn toast(work: Work) -> TaskToast {
    match work {
        Work::Publish(done) => TaskToast::working("Publishing site")
            .about(format!("Building {done} of {PAGES} pages"))
            .part(f32::from(done) / f32::from(PAGES)),
        Work::Invite { .. } => TaskToast::working("Inviting Maya").about("maya@example.com"),
    }
}

impl Tasks {
    fn start(&self, work: Work) {
        let id = self.toasts.start(toast(work));
        self.work.update(|all| all.push((id, work)));
    }

    /// One step of the work of `id`.
    fn step(&self, id: u64, work: Work) {
        self.work.update(|all| all.retain(|one| one.0 != id));
        match work {
            Work::Publish(done) if done < PAGES => {
                let next = Work::Publish(done + 4);
                self.toasts.update(id, toast(next));
                self.work.update(|all| all.push((id, next)));
            }
            Work::Publish(_) => {
                let site = TaskToast::done("Site published").about("example.com");
                self.toasts.update(id, site.action("Undo", || {}));
            }
            Work::Invite { fails: true } => {
                let tasks = self.clone();
                let failed = TaskToast::failed("Maya was not invited")
                    .about("The mail server did not answer")
                    .action("Retry", move || {
                        let again = Work::Invite { fails: false };
                        tasks.toasts.update(id, toast(again));
                        tasks.work.update(|all| all.push((id, again)));
                    });
                self.toasts.update(id, failed);
            }
            Work::Invite { fails: false } => {
                self.toasts.update(id, TaskToast::done("Maya invited"));
            }
        }
    }

    fn timers(&self) -> Widget {
        let timers = self.work.get().into_iter().map(|(id, work)| {
            let (tasks, time) = (
                self.clone(),
                match work {
                    Work::Publish(_) => 350,
                    Work::Invite { .. } => 1600,
                },
            );
            let done = match work {
                Work::Publish(done) => done,
                Work::Invite { .. } => 0,
            };
            let time = Duration::from_millis(time);
            let timer = pause(time, SizedBox::shrink(), move || tasks.step(id, work));
            KeyedSubtree::new(ValueKey::new((id, done)), timer)
        });
        Stack::new(timers).into()
    }
}

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Tasks {
            toasts: TaskToasts::new(),
            work: Signal::new(Vec::new()),
        },
        |tasks, _| {
            let button = |label: &str, work| {
                let tasks = tasks.clone();
                Button::new(label)
                    .variant(ButtonVariant::Outline)
                    .on_press(move || tasks.start(work))
            };
            let buttons = Wrap::new([
                button("Publish site", Work::Publish(0)),
                button("Invite Maya", Work::Invite { fails: true }),
            ])
            .spacing(8.0);
            let page = Align::new(Alignment::TOP_CENTER, buttons);
            let own = tasks.clone();
            let timers = Positioned::new(Builder::new(move |_| own.timers()))
                .left(0.0)
                .top(0.0);
            let page = SizedBox::new()
                .height(300.0)
                .child(Stack::new([Positioned::fill(page), timers]));
            TaskToaster::new(tasks.toasts.clone(), page).into()
        },
    )
}
```

## ui/kokonutui/task_toaster.rs

```rust
//! Work that goes on behind the page, in a corner: what is under way, what
//! went well and what did not.

use super::super::{
    button::{Button, ButtonSize, ButtonVariant},
    countdown::countdown,
    drawing::{center, drawing, square, stroke},
    icon::{Glyph, icon},
    motion::glide,
    spinner::Spinner,
    theme::{Theme, hex},
};
use incular::{
    prelude::*,
    widgets::{BuildContext, Clip, Dismissible, KeyedSubtree, MouseRegion, ValueKey},
};
use std::{f32::consts::TAU, rc::Rc, time::Duration};

const WIDTH: f32 = 340.0;
const HEIGHT: f32 = 64.0;
const GAP: f32 = 8.0;
/// How much of an older one is seen behind a newer one.
const PEEK: f32 = 12.0;
/// The older ones after these are hidden.
const SHOWN: usize = 3;
/// How long good news stays.
const STAY: Duration = Duration::from_secs(5);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum State {
    Working,
    Done,
    Failed,
}

/// How a task is getting on.
#[derive(Clone)]
pub struct TaskToast {
    title: String,
    about: Option<String>,
    state: State,
    part: Option<f32>,
    action: Option<(String, Rc<dyn Fn()>)>,
}

impl TaskToast {
    fn new(title: impl Into<String>, state: State) -> Self {
        Self {
            title: title.into(),
            about: None,
            state,
            part: None,
            action: None,
        }
    }

    /// Stays until the task is updated.
    #[must_use]
    pub fn working(title: impl Into<String>) -> Self {
        Self::new(title, State::Working)
    }

    /// Goes away after five seconds.
    #[must_use]
    pub fn done(title: impl Into<String>) -> Self {
        Self::new(title, State::Done)
    }

    /// Stays until it is closed.
    #[must_use]
    pub fn failed(title: impl Into<String>) -> Self {
        Self::new(title, State::Failed)
    }

    #[must_use]
    pub fn about(mut self, about: impl Into<String>) -> Self {
        self.about = Some(about.into());
        self
    }

    /// The part of the work that is done, from 0 to 1.
    #[must_use]
    pub const fn part(mut self, part: f32) -> Self {
        self.part = Some(part);
        self
    }

    /// A button such as "Undo" or "Retry". `on_press` can update the same
    /// task; if it does not, the toast closes.
    #[must_use]
    pub fn action(mut self, label: impl Into<String>, on_press: impl Fn() + 'static) -> Self {
        self.action = Some((label.into(), Rc::new(on_press)));
        self
    }
}

#[derive(Clone)]
struct Shown {
    id: u64,
    /// Goes up with every update.
    version: u64,
    toast: TaskToast,
}

/// Starts and updates tasks. Create it once, keep it with the app's state and
/// clone it to wherever work is done.
#[derive(Clone)]
pub struct TaskToasts {
    /// The newest is last.
    shown: Signal<Vec<Shown>>,
    next: Signal<u64>,
}

impl Default for TaskToasts {
    fn default() -> Self {
        Self::new()
    }
}

impl TaskToasts {
    #[must_use]
    pub fn new() -> Self {
        Self {
            shown: Signal::new(Vec::new()),
            next: Signal::new(0),
        }
    }

    /// Shows `toast` and returns an id to [`update`](Self::update) it with.
    #[must_use]
    pub fn start(&self, toast: TaskToast) -> u64 {
        let id = self.next.get_untracked();
        self.next.set(id + 1);
        let version = 0;
        self.shown
            .update(|shown| shown.push(Shown { id, version, toast }));
        id
    }

    /// Does nothing when the user has closed it.
    pub fn update(&self, id: u64, toast: TaskToast) {
        self.shown.update(|shown| {
            if let Some(one) = shown.iter_mut().find(|one| one.id == id) {
                one.version += 1;
                one.toast = toast;
            }
        });
    }

    pub fn close(&self, id: u64) {
        self.shown.update(|shown| shown.retain(|one| one.id != id));
    }

    fn version(&self, id: u64) -> Option<u64> {
        let shown = self.shown.get_untracked();
        shown.iter().find(|one| one.id == id).map(|one| one.version)
    }

    fn button(&self, one: &Shown, paused: bool) -> Option<Widget> {
        let (label, on_press) = one.toast.action.clone()?;
        let (toasts, id, version) = (self.clone(), one.id, one.version);
        let mut button = Button::new(label)
            .size(ButtonSize::Small)
            .variant(ButtonVariant::Outline)
            .on_press(move || {
                on_press();
                if toasts.version(id) == Some(version) {
                    toasts.close(id);
                }
            });
        if one.toast.state == State::Done {
            // How long there still is for it.
            button = button.leading(move |color| {
                if paused {
                    ring(1.0, color)
                } else {
                    countdown(STAY, || {}, move |part| ring(1.0 - part, color))
                }
            });
        }
        Some(button.into())
    }

    fn card(&self, one: &Shown, paused: bool, theme: &Theme) -> Widget {
        let toast = &one.toast;
        let line = |text: &str, style| {
            Text::new(text)
                .style(style)
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis)
                .into()
        };
        let mut lines: Vec<Widget> =
            vec![line(&toast.title, Theme::label(theme.popover_foreground))];
        if let Some(about) = &toast.about {
            lines.push(line(about, Theme::small(theme.muted_foreground)));
        }
        let texts = Column::new(lines)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start);
        let texts = Semantics::new(texts)
            .role(if toast.state == State::Failed {
                SemanticRole::Alert
            } else {
                SemanticRole::Status
            })
            .live_region(true)
            .container(true);
        let mut row = vec![sign(toast.state, theme), Expanded::new(texts).into()];
        row.extend(self.button(one, paused));
        let (toasts, id) = (self.clone(), one.id);
        row.push(
            Button::icon("Dismiss", |color| icon(Glyph::Close, 14.0, color))
                .variant(ButtonVariant::Ghost)
                .on_press(move || toasts.close(id))
                .into(),
        );
        let row = Container::new()
            .height(HEIGHT)
            .padding(EdgeInsets::only(16.0, 0.0, 8.0, 0.0))
            .child(Row::new(row).spacing(10.0));
        let mut layers = vec![Widget::from(row)];
        if let Some(part) = toast.part.filter(|_| toast.state == State::Working) {
            let color = theme.primary;
            let part = part.clamp(0.0, 1.0);
            let edge = glide(0.0, part, Duration::from_millis(200), move |part| {
                FractionallySizedBox::new(Container::new().height(2.0).color(color))
                    .width_factor(part)
                    .alignment(Alignment::CENTER_LEFT)
                    .into()
            });
            layers.push(
                Positioned::new(edge)
                    .left(0.0)
                    .right(0.0)
                    .bottom(0.0)
                    .into(),
            );
        }
        if toast.state == State::Done && !paused {
            let toasts = self.clone();
            let timer = countdown(
                STAY,
                move || toasts.close(id),
                |_| SizedBox::shrink().into(),
            );
            layers.push(Positioned::new(timer).left(0.0).top(0.0).into());
        }
        let radius = BorderRadius::circular(theme.radius * 1.5);
        Container::new()
            .decoration(theme.popover_decoration().border_radius(radius))
            .child(ClipRRect::new(radius, Stack::new(layers)))
            .into()
    }
}

/// Shows the tasks of a [`TaskToasts`] over `child`, usually the whole app, in
/// the bottom corner at the end of the text direction.
///
/// They lie on one another until the pointer or focus is on them. Nothing
/// goes away in that time. Dragging one towards the edge closes it.
#[derive(Clone)]
pub struct TaskToaster {
    toasts: TaskToasts,
    child: Widget,
}

struct Local {
    hovered: Signal<bool>,
    focused: Signal<bool>,
}

impl TaskToaster {
    #[must_use]
    pub fn new(toasts: TaskToasts, child: impl Into<Widget>) -> Self {
        Self {
            toasts,
            child: child.into(),
        }
    }

    fn pile(&self, open: bool, theme: &Theme) -> Widget {
        let shown = self.toasts.shown.get();
        let count = shown.len();
        let cards = shown.iter().enumerate().map(|(index, one)| {
            // Counted from the newest, which is in front.
            let depth = number(count - 1 - index);
            let (toasts, id) = (self.toasts.clone(), one.id);
            let card = KeyedSubtree::new(
                ValueKey::new((one.version, open)),
                self.toasts.card(one, open, theme),
            );
            let card = Dismissible::new(DismissDirection::StartToEnd, card, move |_| {
                toasts.close(id);
            })
            .resize_duration(None);
            let card = Widget::from(card);
            let open = if open { 1.0 } else { 0.0 };
            let time = Duration::from_millis(260);
            // A new one comes up from below.
            let card = glide(-1.0, depth, time, move |depth: f32| {
                let card = card.clone();
                glide(open, open, time, move |open: f32| {
                    let closed = 1.0 - open;
                    let step = (HEIGHT + GAP).mul_add(open, PEEK * closed);
                    let hidden = (depth - number(SHOWN - 1)).clamp(0.0, 1.0) * closed;
                    let seen = (1.0 + depth).clamp(0.0, 1.0) * (1.0 - hidden);
                    let size = (0.05 * closed).mul_add(-depth.max(0.0), 1.0);
                    let card =
                        Transform::scale(size, card.clone()).alignment(Alignment::BOTTOM_CENTER);
                    let card = Transform::translation(
                        Offset::new(0.0, -step * depth),
                        Opacity::new(seen, card),
                    );
                    card.into()
                })
            });
            let card = KeyedSubtree::new(ValueKey::new(id), card);
            Positioned::new(card)
                .left(0.0)
                .right(0.0)
                .bottom(0.0)
                .into()
        });
        let cards: Vec<Widget> = cards.collect();
        let behind = number(count.saturating_sub(1));
        let height = if count == 0 {
            0.0
        } else if open {
            (HEIGHT + GAP).mul_add(behind, HEIGHT)
        } else {
            PEEK.mul_add(behind.min(number(SHOWN - 1)), HEIGHT)
        };
        SizedBox::new()
            .width(WIDTH)
            .height(height)
            .child(Stack::new(cards).clip_behavior(Clip::None))
            .into()
    }

    fn build(&self, local: &Local, context: &BuildContext<'_>) -> Widget {
        const MARGIN: f32 = 16.0;
        let theme = Theme::of(context);
        let rtl = Directionality::maybe_of(context) == Some(TextDirection::Rtl);
        let (toaster, hovered, focused) =
            (self.clone(), local.hovered.clone(), local.focused.clone());
        let pile = Builder::new(move |_| toaster.pile(hovered.get() || focused.get(), &theme));
        let focused = local.focused.clone();
        let pile = Focus::new(pile)
            .can_request_focus(false)
            .skip_traversal(true)
            .include_semantics(false)
            .on_focus_change(move |inside| {
                focused.set(inside);
            });
        let (enter, exit) = (local.hovered.clone(), local.hovered.clone());
        let pile = MouseRegion::new(pile)
            .on_enter(move |_| {
                enter.set(true);
            })
            .on_exit(move |_| {
                exit.set(false);
            });
        let corner = Positioned::new(pile).bottom(MARGIN);
        let corner = if rtl {
            corner.left(MARGIN)
        } else {
            corner.right(MARGIN)
        };
        Stack::new([self.child.clone(), corner.into()]).into()
    }
}

fn number(count: usize) -> f32 {
    u16::try_from(count).map_or(65_535.0, f32::from)
}

/// A ring that turns, and closes around a tick or an exclamation mark.
fn sign(state: State, theme: &Theme) -> Widget {
    const SIZE: f32 = 20.0;
    let color = match state {
        State::Working => {
            let color = theme.muted_foreground;
            return Spinner::new("Working").size(SIZE).color(color).into();
        }
        State::Done => hex(0x0010_b981),
        State::Failed => theme.destructive_text(),
    };
    glide(0.0, 1.0, Duration::from_millis(450), move |part: f32| {
        let value = (part, state, color);
        drawing(
            Size::new(SIZE, SIZE),
            value,
            |(part, state, color), canvas, size| {
                let line = stroke(*color, 1.8);
                let at = Offset::new;
                let ring = (part * 2.0).min(1.0);
                let area = square(center(size), 8.6);
                canvas.draw_arc(area, -TAU / 4.0, TAU * ring, false, &line);
                let inner = part.mul_add(2.0, -1.0).max(0.0);
                if inner <= 0.0 {
                    return;
                }
                if *state == State::Done {
                    let first = (inner * 2.0).min(1.0);
                    let corner = at(2.2f32.mul_add(first, 6.6), 2.2f32.mul_add(first, 10.2));
                    canvas.draw_line(at(6.6, 10.2), corner, &line);
                    let second = inner.mul_add(2.0, -1.0).max(0.0);
                    if second > 0.0 {
                        let tip = at(4.6f32.mul_add(second, 8.8), 4.8f32.mul_add(-second, 12.4));
                        canvas.draw_line(at(8.8, 12.4), tip, &line);
                    }
                } else {
                    canvas.draw_line(at(10.0, 6.0), at(10.0, 5.0f32.mul_add(inner, 6.0)), &line);
                    canvas.draw_circle(at(10.0, 13.8), 1.1 * inner, &Paint::new().color(*color));
                }
            },
        )
    })
}

/// A ring that is still `part` full.
fn ring(part: f32, color: Color) -> Widget {
    drawing(
        Size::new(12.0, 12.0),
        (part, color),
        |(part, color), canvas, size| {
            let area = square(center(size), 5.0);
            canvas.draw_arc(area, -TAU / 4.0, -TAU * part, false, &stroke(*color, 1.6));
        },
    )
}

impl From<TaskToaster> for Widget {
    fn from(value: TaskToaster) -> Self {
        Self::with_mounted_value(
            || Local {
                hovered: Signal::new(false),
                focused: Signal::new(false),
            },
            move |local, context| value.build(local, context),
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
