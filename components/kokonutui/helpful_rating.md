# Helpful rating

Asks how something was, with a face that shows the answer.

```sh
cargo incular add kokonutui/helpful_rating
```

- Works with incular 0.1.6
- Also adds: button, drawing, motion, pressable, roving, roving_group, textarea, theme

## Usage

```rust
use crate::ui::kokonutui::helpful_rating::HelpfulRating;
use incular::prelude::*;

pub fn preview() -> Widget {
    HelpfulRating::new("Was this page helpful?", |_| {}).into()
}
```

## ui/kokonutui/helpful_rating.rs

```rust
//! Asks how something was, with a face that shows the answer.

use super::super::{
    button::{Button, ButtonSize},
    drawing::{drawing, stroke},
    motion::glide,
    pressable::Pressable,
    roving::Direction,
    roving_group::{Choice, RovingGroup},
    textarea::Textarea,
    theme::{Theme, hex},
};
use incular::{core::Lerp, prelude::*, rendering::FillRule};
use std::{rc::Rc, sync::Arc, time::Duration};

/// How the face looks for one of the answers.
struct Level {
    name: &'static str,
    color: Color,
    mood: Mood,
}

/// The mouth bends down below 0 and up above it. Brows of 0 are not drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Mood {
    mouth: f32,
    brow: f32,
    eye: f32,
    color: Color,
}

impl Lerp for Mood {
    fn lerp(&self, end: &Self, t: f32) -> Self {
        let between = |from: f32, to: f32| (to - from).mul_add(t, from);
        Self {
            mouth: between(self.mouth, end.mouth),
            brow: between(self.brow, end.brow),
            eye: between(self.eye, end.eye),
            color: self.color.lerp_unclamped(end.color, t.clamp(0.0, 1.0)),
        }
    }
}

const fn level(name: &'static str, color: u32, mouth: f32, brow: f32, eye: f32) -> Level {
    let color = hex(color);
    Level {
        name,
        color,
        mood: Mood {
            mouth,
            brow,
            eye,
            color,
        },
    }
}

const LEVELS: [Level; 5] = [
    level("Awful", 0x00f4_3f5e, -13.0, 6.0, 6.0),
    level("Meh", 0x00f9_7316, -6.0, 3.0, 6.0),
    level("Okay", 0x00a1_a1aa, 0.0, 0.0, 6.0),
    level("Good", 0x000e_a5e9, 9.0, 0.0, 5.5),
    level("Love it", 0x0010_b981, 17.0, 0.0, 3.0),
];
const MIDDLE: usize = 2;

/// What the user answered.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Rating {
    /// From 0, the worst, to 4.
    pub level: usize,
    pub reasons: Vec<String>,
    pub note: String,
}

type Sent = Rc<dyn Fn(Rating)>;

#[derive(Clone)]
pub struct HelpfulRating {
    question: String,
    low: Rc<[String]>,
    high: Rc<[String]>,
    on_send: Sent,
}

struct Local {
    level: Signal<Option<usize>>,
    reasons: Signal<Vec<String>>,
    sent: Signal<bool>,
    note: TextEditingController,
}

fn strings(all: &[&str]) -> Rc<[String]> {
    all.iter().map(|one| (*one).to_owned()).collect()
}

impl HelpfulRating {
    #[must_use]
    pub fn new(question: impl Into<String>, on_send: impl Fn(Rating) + 'static) -> Self {
        Self {
            question: question.into(),
            low: strings(&["Hard to follow", "Missing an example", "Out of date"]),
            high: strings(&["Clear steps", "Good examples", "Found it fast"]),
            on_send: Rc::new(on_send),
        }
    }

    /// What can be said about the two lower answers, and about the others.
    #[must_use]
    pub fn reasons(mut self, low: &[&str], high: &[&str]) -> Self {
        self.low = strings(low);
        self.high = strings(high);
        self
    }

    fn answers(theme: &Theme, local: &Local) -> Widget {
        let picked = local.level.get();
        let choices = LEVELS.iter().enumerate().map(|(index, level)| {
            let (own, reasons) = (local.level.clone(), local.reasons.clone());
            Choice {
                enabled: true,
                control: Rc::new(move |selected| {
                    Pressable::new(level.name, move |theme, state| {
                        let fill = if selected || state.hovered {
                            theme.accent
                        } else {
                            Color::TRANSPARENT
                        };
                        let color = if selected {
                            level.color
                        } else {
                            theme.muted_foreground
                        };
                        let mood = Mood {
                            color: Color::TRANSPARENT,
                            ..level.mood
                        };
                        let small = drawing(Size::new(28.0, 28.0), (mood, color), small_face);
                        Container::new()
                            .padding(EdgeInsets::all(8.0))
                            .decoration(
                                BoxDecoration::new()
                                    .color(fill)
                                    .border_radius(BorderRadius::circular(12.0)),
                            )
                            .child(small)
                            .into()
                    })
                    .radius(12.0)
                    .semantics(move |answer| answer.role(SemanticRole::Radio).checked(selected))
                }),
                on_select: Rc::new(move || {
                    let before = own.get_untracked().map(|level| level < MIDDLE);
                    if before.is_some_and(|low| low != (index < MIDDLE)) {
                        reasons.set(Vec::new());
                    }
                    own.set(Some(index));
                }),
            }
        });
        let answers = RovingGroup::new(Direction::Horizontal, choices, picked, |answers| {
            Row::new(answers)
                .main_axis_size(MainAxisSize::Min)
                .spacing(4.0)
                .into()
        });
        let answers = Semantics::new(answers)
            .role(SemanticRole::RadioGroup)
            .label("Answer")
            .explicit_child_nodes(true);
        let name = picked.map_or("Pick an answer", |level| LEVELS[level].name);
        let name = Text::new(name).style(Theme::small(theme.muted_foreground));
        Column::new([Widget::from(answers), name.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(4.0)
            .into()
    }

    /// The reasons, a note and the button, once there is an answer.
    fn more(&self, local: &Local, level: usize) -> Widget {
        let all = if level < MIDDLE {
            &self.low
        } else {
            &self.high
        };
        let chosen = local.reasons.get();
        let reasons = all.iter().map(|reason| {
            let on = chosen.contains(reason);
            let (own, text) = (local.reasons.clone(), reason.clone());
            Pressable::new(reason.clone(), move |theme, state| {
                let (fill, color) = if on {
                    (theme.primary, theme.primary_foreground)
                } else if state.hovered {
                    (theme.accent, theme.foreground)
                } else {
                    (theme.background, theme.foreground)
                };
                Container::new()
                    .padding(EdgeInsets::symmetric(12.0, 6.0))
                    .decoration(
                        BoxDecoration::new()
                            .color(fill)
                            .border(Border::new(1.0, theme.input))
                            .border_radius(BorderRadius::circular(14.0)),
                    )
                    .child(Text::new(text.clone()).style(Theme::small(color)))
                    .into()
            })
            .radius(14.0)
            .semantics(move |own| own.toggled(on))
            .on_press({
                let reason = reason.clone();
                move || {
                    own.update(|all| {
                        if all.contains(&reason) {
                            all.retain(|one| *one != reason);
                        } else {
                            all.push(reason.clone());
                        }
                    });
                }
            })
        });
        let reasons = Wrap::new(reasons)
            .alignment(WrapAlignment::Center)
            .spacing(6.0)
            .run_spacing(6.0);
        let note = Textarea::new("Note", local.note.clone())
            .lines(2, 4)
            .input(|input| input.placeholder("Anything else? (optional)"));
        let (send, sent) = (self.on_send.clone(), local.sent.clone());
        let (reasons_of, words) = (local.reasons.clone(), local.note.clone());
        let send = Button::new("Send")
            .size(ButtonSize::Small)
            .on_press(move || {
                send(Rating {
                    level,
                    reasons: reasons_of.get_untracked(),
                    note: words.text(),
                });
                sent.set(true);
            });
        Column::new([Widget::from(reasons), note.into(), send.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(12.0)
            .into()
    }

    fn build(&self, local: &Local, theme: &Theme) -> Widget {
        const SIZE: f32 = 80.0;
        let picked = local.level.get();
        let sent = local.sent.get();
        let shown = &LEVELS[picked.unwrap_or(MIDDLE)];
        // Once sent, it smiles in the color of the answer.
        let mood = if sent {
            Mood {
                color: shown.color,
                ..LEVELS[4].mood
            }
        } else {
            shown.mood
        };
        let face = glide(mood, mood, Duration::from_millis(300), |mood| {
            drawing(Size::new(SIZE, SIZE), mood, large_face)
        });
        let title = if sent {
            "Thank you for telling us"
        } else {
            &self.question
        };
        let title = Text::new(title).style(Theme::title(theme.foreground).font_size(16.0));
        let mut rows = vec![face, Semantics::new(title).live_region(true).into()];
        if !sent {
            rows.push(Self::answers(theme, local));
            rows.extend(picked.map(|level| self.more(local, level)));
        }
        let rows = Column::new(rows)
            .main_axis_size(MainAxisSize::Min)
            .spacing(14.0);
        Container::new()
            .width(320.0)
            .padding(EdgeInsets::all(20.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(20.0)),
            )
            .child(rows)
            .into()
    }
}

/// White on a circle in the color of the mood.
fn large_face(mood: &Mood, canvas: &mut Canvas, size: Size) {
    let unit = size.width / 100.0;
    let at = |x: f32, y: f32| Offset::new(x * unit, y * unit);
    canvas.draw_circle(at(50.0, 50.0), 47.0 * unit, &Paint::new().color(mood.color));
    features(mood, Color::WHITE, canvas, unit);
}

fn small_face((mood, color): &(Mood, Color), canvas: &mut Canvas, size: Size) {
    let unit = size.width / 100.0;
    let middle = Offset::new(50.0 * unit, 50.0 * unit);
    canvas.draw_circle(middle, 45.0 * unit, &stroke(*color, 7.0 * unit));
    features(mood, *color, canvas, unit);
}

fn features(mood: &Mood, color: Color, canvas: &mut Canvas, unit: f32) {
    let at = |x: f32, y: f32| Offset::new(x * unit, y * unit);
    let line = |width: f32| stroke(color, width * unit);
    for (x, side) in [(36.0, -1.0_f32), (64.0, 1.0)] {
        let eye = Rect::from_origin_size(
            at(x - 5.0, 44.0 - mood.eye),
            Size::new(10.0 * unit, mood.eye * 2.0 * unit),
        );
        canvas.draw_oval(eye, &Paint::new().color(color));
        if mood.brow > 0.1 {
            // Up in the middle when sad.
            canvas.draw_line(
                at(side.mul_add(-7.0, x), 32.0 - mood.brow),
                at(side.mul_add(7.0, x), 32.0),
                &line(4.0),
            );
        }
    }
    let mut path = Path::builder();
    let ends = mood.mouth.mul_add(-0.3, 66.0);
    path.move_to(at(33.0, ends))
        .quadratic_to(at(50.0, mood.mouth.mul_add(1.2, ends)), at(67.0, ends));
    canvas.draw_path(Arc::new(path.build()), &line(6.0), FillRule::NonZero);
}

impl From<HelpfulRating> for Widget {
    fn from(value: HelpfulRating) -> Self {
        Self::with_mounted_value(
            || Local {
                level: Signal::new(None),
                reasons: Signal::new(Vec::new()),
                sent: Signal::new(false),
                note: TextEditingController::new(),
            },
            move |local, context| value.build(local, &Theme::of(context)),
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
