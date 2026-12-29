# Patch cable

Sockets that are wired up with cables, like an old switchboard.

```sh
cargo incular add kokonutui/patch_cable
```

- Works with incular 0.1.6
- Also adds: drawing, letters, motion, pressable, theme

## Usage

```rust
use crate::ui::kokonutui::patch_cable::PatchCable;
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new([(0, 1), (2, 0)].into()),
        |cables, _| {
            PatchCable::new(
                ["Microphone", "Keyboard", "Guitar", "Drums"],
                ["Speakers", "Recorder", "Headphones", "Stream"],
                cables.clone(),
            )
            .into()
        },
    )
}
```

## ui/kokonutui/patch_cable.rs

```rust
//! Sockets that are wired up with cables, like an old switchboard.

use super::super::{
    drawing::{filling, square, stroke},
    letters::position,
    motion::glide,
    pressable::Pressable,
    theme::{Theme, hex, mix},
};
use incular::{
    prelude::*,
    rendering::FillRule,
    widgets::{ExcludeSemantics, HitTestBehavior},
};
use std::{collections::BTreeMap, rc::Rc, sync::Arc, time::Duration};

/// From which source a cable goes to which target.
pub type Cables = BTreeMap<usize, usize>;

const COLORS: [Color; 6] = [
    hex(0x00ef_4444),
    hex(0x00f5_9e0b),
    hex(0x0022_c55e),
    hex(0x003b_82f6),
    hex(0x00a8_55f7),
    hex(0x00ec_4899),
];

/// Pull a cable from a source to a target, or press the one and then the
/// other. Press a source to take its cable out.
#[derive(Clone)]
pub struct PatchCable {
    sources: Rc<[String]>,
    targets: Rc<[String]>,
    cables: Signal<Cables>,
    width: f32,
}

const ROW: f32 = 48.0;
const SOCKET: f32 = 26.0;
const NAMES: f32 = 104.0;

/// The cable in the hand: its source, and where its other end is.
type Held = Option<(usize, Option<Offset>)>;

impl PatchCable {
    #[must_use]
    pub fn new(
        sources: impl IntoIterator<Item = impl Into<String>>,
        targets: impl IntoIterator<Item = impl Into<String>>,
        cables: Signal<Cables>,
    ) -> Self {
        Self {
            sources: sources.into_iter().map(Into::into).collect(),
            targets: targets.into_iter().map(Into::into).collect(),
            cables,
            width: 400.0,
        }
    }

    /// Defaults to 400.
    #[must_use]
    pub const fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    fn socket(&self, target: bool, index: usize) -> Offset {
        let away = NAMES + SOCKET / 2.0;
        let x = if target { self.width - away } else { away };
        Offset::new(x, (position(index) + 0.5) * ROW)
    }

    /// The target that a place is near to.
    fn near(&self, at: Offset) -> Option<usize> {
        (0..self.targets.len()).find(|index| {
            let socket = self.socket(true, *index);
            (socket.x - at.x).hypot(socket.y - at.y) < ROW * 0.6
        })
    }

    /// A target takes one cable.
    fn connect(&self, source: usize, target: usize) {
        self.cables.update(|cables| {
            cables.retain(|_, other| *other != target);
            cables.insert(source, target);
        });
    }

    fn end(&self, target: bool, index: usize, held: &Signal<Held>, theme: &Theme) -> [Widget; 2] {
        let cables = self.cables.get();
        let (names, others) = if target {
            (&self.targets, &self.sources)
        } else {
            (&self.sources, &self.targets)
        };
        let source = if target {
            cables
                .iter()
                .find(|(_, to)| **to == index)
                .map(|(from, _)| *from)
        } else {
            cables.contains_key(&index).then_some(index)
        };
        let other = if target {
            source
        } else {
            cables.get(&index).copied()
        };
        let said = other.and_then(|other| others.get(other)).map_or_else(
            || "Not connected".to_owned(),
            |name| format!("Connected to {name}"),
        );
        let armed = !target && held.get().is_some_and(|(from, _)| from == index);
        let color = source.map(|source| COLORS[source % COLORS.len()]);
        let (press, hand) = (self.clone(), held.clone());
        let name = names[index].clone();
        let socket = Pressable::new(name.clone(), move |theme, state| {
            let edge = if armed || state.hovered {
                theme.foreground
            } else {
                theme.input
            };
            let inside = Container::new().width(12.0).height(12.0).decoration(
                BoxDecoration::new()
                    .color(color.unwrap_or(theme.muted_foreground))
                    .border_radius(BorderRadius::circular(6.0)),
            );
            Container::new()
                .width(SOCKET)
                .height(SOCKET)
                .alignment(Alignment::CENTER)
                .decoration(
                    BoxDecoration::new()
                        .color(theme.muted)
                        .border(Border::new(2.0, edge))
                        .border_radius(BorderRadius::circular(SOCKET / 2.0)),
                )
                .child(inside)
                .into()
        })
        .radius(SOCKET / 2.0)
        .semantics(move |semantics| semantics.description(said.clone()))
        .on_press(move || {
            let in_hand = hand.get_untracked();
            if target {
                if let Some((source, _)) = in_hand {
                    press.connect(source, index);
                    hand.set(None);
                }
            } else if press.cables.get_untracked().contains_key(&index) {
                press.cables.update(|cables| {
                    cables.remove(&index);
                });
                hand.set(None);
            } else {
                hand.set((!armed).then_some((index, None)));
            }
        });
        let at = self.socket(target, index);
        let socket = Positioned::new(socket)
            .left(at.x - SOCKET / 2.0)
            .top(at.y - SOCKET / 2.0);
        let words = Text::new(name)
            .style(Theme::text(theme.foreground))
            .max_lines(Some(1))
            .overflow(TextOverflow::Ellipsis)
            .align(if target {
                TextAlign::Start
            } else {
                TextAlign::End
            });
        let words = SizedBox::new()
            .width(NAMES - 12.0)
            .child(ExcludeSemantics::new(words));
        let left = if target {
            self.width - NAMES + 12.0
        } else {
            0.0
        };
        let words = Positioned::new(words).left(left).top(at.y - 10.0);
        [words.into(), socket.into()]
    }

    fn build(&self, held: &Signal<Held>, theme: &Theme) -> Widget {
        let rows = position(self.sources.len().max(self.targets.len()));
        let hand = held.get();
        let ends = (0..self.sources.len())
            .map(|index| (false, index))
            .chain((0..self.targets.len()).map(|index| (true, index)));
        let ends = ends.flat_map(|(target, index)| self.end(target, index, held, theme));
        let quick = Duration::from_millis(350);
        let cables = self.cables.get();
        let cables = cables.iter().map(|(source, target)| {
            let (from, to) = (self.socket(false, *source), self.socket(true, *target));
            let color = COLORS[source % COLORS.len()];
            // It goes on swinging a little when it is plugged in.
            glide(70.0, 34.0, quick, move |slack: f32| {
                filling(
                    Cable {
                        from,
                        to,
                        color,
                        slack,
                    },
                    draw,
                )
            })
        });
        let loose = hand.and_then(|(source, to)| {
            let from = self.socket(false, source);
            let color = COLORS[source % COLORS.len()];
            Some(filling(
                Cable {
                    from,
                    to: to?,
                    color,
                    slack: 50.0,
                },
                draw,
            ))
        });
        let cables = cables
            .chain(loose)
            .map(|cable| Widget::from(Positioned::fill(IgnorePointer::new(cable))));
        let all = SizedBox::new()
            .width(self.width)
            .height(rows * ROW)
            .child(Stack::new(ends.chain(cables)));
        let (down, moved, up) = (self.clone(), held.clone(), self.clone());
        let (start, stop, cancel) = (held.clone(), held.clone(), held.clone());
        GestureDetector::new(all)
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true)
            .on_pan_start(move |event| {
                let at = event.local_position;
                let source = (0..down.sources.len()).find(|index| {
                    let socket = down.socket(false, *index);
                    (socket.x - at.x).hypot(socket.y - at.y) < SOCKET
                });
                if let Some(source) = source {
                    down.cables.update(|cables| {
                        cables.remove(&source);
                    });
                    start.set(Some((source, Some(at))));
                }
            })
            .on_pan_update(move |event| {
                if let Some((source, _)) = moved.get_untracked() {
                    moved.set(Some((source, Some(event.local_position))));
                }
            })
            .on_pan_end(move |_| {
                if let Some((source, Some(at))) = stop.get_untracked()
                    && let Some(target) = up.near(at)
                {
                    up.connect(source, target);
                }
                stop.set(None);
            })
            .on_pan_cancel(move || {
                // A press ends the drag too, and keeps its cable in the hand.
                if matches!(cancel.get_untracked(), Some((_, Some(_)))) {
                    cancel.set(None);
                }
            })
            .into()
    }
}

#[derive(PartialEq)]
struct Cable {
    from: Offset,
    to: Offset,
    color: Color,
    /// How far it hangs down.
    slack: f32,
}

fn draw(cable: &Cable, canvas: &mut Canvas, _: Size) {
    let Cable {
        from,
        to,
        color,
        slack,
    } = *cable;
    let third = (to.x - from.x) / 3.0;
    let mut path = Path::builder();
    path.move_to(from);
    path.cubic_to(
        Offset::new(from.x + third, from.y + slack),
        Offset::new(to.x - third, to.y + slack),
        to,
    );
    let path = Arc::new(path.build());
    let shade = stroke(mix(color, Color::BLACK, 35), 6.0);
    canvas.draw_path(path.clone(), &shade, FillRule::NonZero);
    canvas.draw_path(path, &stroke(color, 4.0), FillRule::NonZero);
    for end in [from, to] {
        canvas.draw_oval(square(end, 7.0), &Paint::new().color(color));
        canvas.draw_oval(square(end, 3.0), &Paint::new().color(Color::WHITE));
    }
}

impl From<PatchCable> for Widget {
    fn from(value: PatchCable) -> Self {
        Self::with_mounted_value(
            || Signal::new(None),
            move |held, context| value.build(held, &Theme::of(context)),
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
