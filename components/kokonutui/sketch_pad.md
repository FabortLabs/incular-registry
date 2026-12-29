# Sketch pad

A canvas that turns rough boxes and arrows into a tidy diagram.

```sh
cargo incular add kokonutui/sketch_pad
```

- Works with incular 0.1.6
- Also adds: bare_input, button, cult/shade, drawing, focus_panel, kokonutui/signature_pad, kokonutui/sketch, marks, motion, theme

## Usage

```rust
use crate::ui::kokonutui::{
    sketch::{Link, Shape, ShapeKind, Sketch},
    sketch_pad::SketchPad,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || (Signal::new(sign_up()), Signal::new(String::new())),
        |(sketch, said), _| {
            let sent = said.clone();
            let pad = SketchPad::new("Diagram", sketch.clone(), move |sketch: Sketch| {
                sent.set(format!("Sent {} shapes", sketch.shapes.len()));
            })
            .caption(said.get());
            SizedBox::new().width(480.0).child(pad).into()
        },
    )
}

/// A drawing to begin with. Cross things out, or add to it.
fn sign_up() -> Sketch {
    let shape = |id, kind, label: &str, x: f32, y: f32, width: f32, height: f32| Shape {
        id,
        kind,
        frame: Rect::from_origin_size(
            Offset::new(x - width / 2.0, y - height / 2.0),
            Size::new(width, height),
        ),
        label: label.into(),
    };
    let link = |id, from, to| Link { id, from, to };
    Sketch {
        shapes: vec![
            shape(0, ShapeKind::Box, "Sign up", 74.0, 92.0, 104.0, 64.0),
            shape(1, ShapeKind::Diamond, "Paid?", 214.0, 92.0, 104.0, 104.0),
            shape(2, ShapeKind::Circle, "Welcome", 354.0, 92.0, 88.0, 88.0),
            shape(3, ShapeKind::Box, "Remind", 214.0, 236.0, 104.0, 64.0),
        ],
        links: vec![link(4, 0, 1), link(5, 1, 2), link(6, 1, 3)],
        ink: Vec::new(),
    }
}
```

## ui/kokonutui/sketch_pad.rs

```rust
//! A canvas that turns rough boxes and arrows into a tidy diagram.

use super::{
    super::{
        bare_input::BareInput,
        button::{Button, ButtonSize, ButtonVariant},
        cult::shade::is_dark,
        drawing::{fade, filling, stroke},
        focus_panel::focus_panel,
        marks::{Mark, mark},
        motion::glide,
        theme::{Theme, hex},
    },
    signature_pad::smooth,
    sketch::{Ink, Link, SAMPLES, Shape, ShapeKind, Sketch, aligned, length, outline, resample},
};
use incular::{
    prelude::*,
    rendering::FillRule,
    widgets::{ExcludeSemantics, HitTestBehavior},
};
use std::{cell::RefCell, collections::BTreeMap, rc::Rc, sync::Arc, time::Duration};

/// The drawing is a signal you own.
///
/// Closed strokes become shapes, lines between shapes become arrows, and a
/// scribble over something erases it. A click on a shape names it. Not
/// everyone can draw: offer to describe the diagram in words as well.
#[derive(Clone)]
pub struct SketchPad {
    label: String,
    sketch: Signal<Sketch>,
    caption: String,
    send: String,
    on_send: Rc<dyn Fn(Sketch)>,
    height: f32,
}

struct Local {
    /// The stroke that is being drawn.
    stroke: Signal<Vec<Offset>>,
    history: Signal<Vec<Sketch>>,
    /// The shape that is being named.
    naming: Signal<Option<u32>>,
    text: TextEditingController,
    scope: FocusScopeNode,
    /// How the things were drawn, by their numbers.
    raw: RefCell<BTreeMap<u32, Rc<[Offset]>>>,
}

impl Local {
    fn change(&self, sketch: &Signal<Sketch>, change: impl FnOnce(&mut Sketch)) {
        let before = sketch.get_untracked();
        let mut after = before.clone();
        change(&mut after);
        if after != before {
            self.history.update(|history| history.push(before));
            sketch.set(after);
        }
    }

    /// Keeps the name that was typed.
    fn name(&self, sketch: &Signal<Sketch>) {
        if let Some(id) = self.naming.get_untracked() {
            self.naming.set(None);
            self.change(sketch, |sketch| {
                let mut shapes = sketch.shapes.iter_mut();
                if let Some(shape) = shapes.find(|shape| shape.id == id) {
                    self.text.text().trim().clone_into(&mut shape.label);
                }
            });
        }
    }

    fn begin_naming(&self, shape: &Shape) {
        self.text.set_text(shape.label.clone());
        self.naming.set(Some(shape.id));
    }

    /// Ends the stroke: it becomes something, or was a click on a shape.
    fn finish(&self, sketch: &Signal<Sketch>) {
        let points = self.stroke.get_untracked();
        self.stroke.set(Vec::new());
        if length(&points) > 10.0 {
            self.change(sketch, |sketch| {
                if let Some(id) = sketch.add(&points) {
                    self.raw.borrow_mut().insert(id, points.into());
                }
            });
        } else if let Some(at) = points.first()
            && let Some(shape) = sketch.get_untracked().shape_at(*at)
        {
            self.begin_naming(shape);
        }
    }
}

impl SketchPad {
    /// `label` is the accessible name. `on_send` is given the drawing.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        sketch: Signal<Sketch>,
        on_send: impl Fn(Sketch) + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            sketch,
            caption: String::new(),
            send: "Build it".into(),
            on_send: Rc::new(on_send),
            height: 300.0,
        }
    }

    /// What a model read in the drawing. Defaults to the flow in words.
    #[must_use]
    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.caption = caption.into();
        self
    }

    /// Defaults to "Build it".
    #[must_use]
    pub fn send_label(mut self, label: impl Into<String>) -> Self {
        self.send = label.into();
        self
    }

    /// The height of the canvas. Defaults to 300.
    #[must_use]
    pub const fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// The drawn things, which bend from how they were drawn to what they
    /// became.
    fn marks(&self, local: &Local, theme: &Theme) -> Vec<Widget> {
        let sketch = self.sketch.get();
        let raw = |id: u32| local.raw.borrow().get(&id).cloned();
        let ink = sketch.ink.iter().map(|Ink { id, points }| Drawn {
            id: *id,
            from: raw(*id).filter(|_| points.len() == 2),
            to: points.clone().into(),
            color: theme.foreground,
            what: What::Ink,
        });
        let links = sketch.links.iter().filter_map(|link: &Link| {
            Some(Drawn {
                id: link.id,
                from: raw(link.id),
                to: sketch.ends(*link)?.into(),
                color: theme.muted_foreground,
                what: What::Link,
            })
        });
        let shapes = sketch.shapes.iter().map(|shape| Drawn {
            id: shape.id,
            from: raw(shape.id),
            to: outline(shape.kind, shape.frame).into(),
            color: color_of(shape.kind, theme),
            what: What::Shape(shape.frame),
        });
        let all = ink.chain(links).chain(shapes);
        all.map(|drawn| {
            let id = drawn.id;
            Positioned::fill(KeyedSubtree::new(ValueKey::new(id), bend(drawn))).into()
        })
        .collect()
    }

    fn name(&self, shape: &Shape, local: &Rc<Local>, theme: &Theme) -> Option<Widget> {
        let style = Theme::label(theme.foreground);
        let content: Widget = if local.naming.get() == Some(shape.id) {
            let (enter, own) = (local.clone(), self.sketch.clone());
            let (escape, left) = (local.clone(), self.sketch.clone());
            let field = BareInput::new("Name", local.text.clone(), |_, field, _| field)
                .style(style)
                .placeholder("Name")
                .on_submit(move |_| enter.name(&own));
            Center::new(focus_panel(local.scope.clone(), field, move || {
                escape.name(&left);
                true
            }))
            .into()
        } else if shape.label.is_empty() {
            return None;
        } else {
            let text = Text::new(shape.label.clone())
                .style(style)
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis);
            let label = Container::new()
                .padding(EdgeInsets::symmetric(5.0, 1.0))
                .decoration(
                    BoxDecoration::new()
                        .color(fade(theme.card, 0.88))
                        .border_radius(BorderRadius::circular(6.0)),
                )
                .child(text);
            IgnorePointer::new(Center::new(label)).into()
        };
        let Rect { origin, size } = shape.frame;
        let placed = Positioned::new(content)
            .left(origin.x)
            .top(origin.y)
            .width(size.width)
            .height(size.height);
        Some(placed.into())
    }

    fn canvas(&self, local: &Rc<Local>, theme: &Theme) -> Widget {
        let sketch = self.sketch.get();
        let live = local.stroke.get();
        let empty = sketch.is_empty() && live.is_empty();
        let hint = Text::new("Draw a box, a circle, a line between them")
            .style(Theme::text(theme.muted_foreground))
            .align(TextAlign::Center);
        let hint = Opacity::new(if empty { 1.0 } else { 0.0 }, Center::new(hint));
        let mut layers = vec![Widget::from(Positioned::fill(hint))];
        layers.extend(self.marks(local, theme));
        let pen = Line {
            points: live.into(),
            color: theme.foreground,
            width: 4.0,
        };
        layers.push(Positioned::fill(filling(pen, draw_line)).into());
        let (down, own) = (local.clone(), self.sketch.clone());
        let (go, up) = (local.stroke.clone(), local.clone());
        let (drawn, stop, sketched) = (self.sketch.clone(), local.clone(), self.sketch.clone());
        let surface = GestureDetector::new(Stack::new(layers))
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true)
            .on_pan_down(move |event| {
                down.name(&own);
                down.stroke.set(vec![event.local_position]);
            })
            .on_pan_update(move |event| {
                go.update(|points| points.push(event.local_position));
            })
            .on_pan_end(move |_| up.finish(&drawn))
            .on_pan_cancel(move || stop.finish(&sketched));
        let surface = MouseRegion::new(surface).cursor(MouseCursor::Crosshair);
        let words = sketch.describe();
        let surface = Semantics::new(ExcludeSemantics::new(surface))
            .role(SemanticRole::Image)
            .label(self.label.clone())
            .value(if words.is_empty() {
                "Empty canvas".into()
            } else {
                words
            })
            .container(true);
        let names = sketch.shapes.iter();
        let names = names.filter_map(|shape| self.name(shape, local, theme));
        let all = std::iter::once(Positioned::fill(surface).into()).chain(names);
        SizedBox::new()
            .height(self.height)
            .child(Stack::new(all))
            .into()
    }

    fn bar(&self, local: &Rc<Local>, theme: &Theme) -> Widget {
        let sketch = self.sketch.get();
        let words = if self.caption.is_empty() {
            sketch.describe()
        } else {
            self.caption.clone()
        };
        let words = Text::new(words)
            .style(Theme::small(theme.muted_foreground))
            .max_lines(Some(2))
            .overflow(TextOverflow::Ellipsis);
        let tool = |label: &str, glyph| {
            Button::icon(label, move |color| mark(glyph, 16.0, color)).variant(ButtonVariant::Ghost)
        };
        let (undone, own) = (local.clone(), self.sketch.clone());
        let undo = tool("Undo", Mark::Retry)
            .enabled(!local.history.get().is_empty())
            .on_press(move || {
                undone.naming.set(None);
                let mut history = undone.history.get_untracked();
                if let Some(before) = history.pop() {
                    undone.history.set(history);
                    own.set(before);
                }
            });
        let (cleared, own) = (local.clone(), self.sketch.clone());
        let clear = tool("Clear", Mark::Trash)
            .enabled(!sketch.is_empty())
            .on_press(move || {
                cleared.naming.set(None);
                cleared.change(&own, |sketch| *sketch = Sketch::default());
            });
        let (on_send, sent) = (self.on_send.clone(), self.sketch.clone());
        let send = Button::new(self.send.clone())
            .size(ButtonSize::Small)
            .enabled(!sketch.shapes.is_empty())
            .on_press(move || on_send(sent.get_untracked()));
        let row = Row::new([
            Widget::from(Expanded::new(words)),
            undo.into(),
            clear.into(),
            SizedBox::new().width(4.0).into(),
            send.into(),
        ]);
        Container::new()
            .height(56.0)
            .padding(EdgeInsets::only(16.0, 0.0, 12.0, 0.0))
            .child(row)
            .into()
    }

    fn build(&self, local: &Rc<Local>, theme: &Theme) -> Widget {
        let line = Container::new().height(1.0).color(theme.border);
        let all = Column::new([
            self.canvas(local, theme),
            line.into(),
            self.bar(local, theme),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch);
        Container::new()
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(22.0)),
            )
            .child(ClipRRect::new(22.0, all))
            .into()
    }
}

const fn color_of(kind: ShapeKind, theme: &Theme) -> Color {
    match (kind, is_dark(theme)) {
        (ShapeKind::Box, false) => hex(0x0002_84c7),
        (ShapeKind::Box, true) => hex(0x0038_bdf8),
        (ShapeKind::Circle, false) => hex(0x0004_7857),
        (ShapeKind::Circle, true) => hex(0x0034_d399),
        (ShapeKind::Diamond, false) => hex(0x00ea_580c),
        (ShapeKind::Diamond, true) => hex(0x00fb_923c),
        (ShapeKind::Triangle, false) => hex(0x007c_3aed),
        (ShapeKind::Triangle, true) => hex(0x00a7_8bfa),
    }
}

#[derive(Clone, Copy, PartialEq)]
enum What {
    Ink,
    Link,
    Shape(Rect),
}

/// One thing on the canvas.
struct Drawn {
    id: u32,
    /// The stroke that it was drawn with, if it is to bend from that.
    from: Option<Rc<[Offset]>>,
    to: Rc<[Offset]>,
    color: Color,
    what: What,
}

fn bend(drawn: Drawn) -> Widget {
    let Drawn {
        from,
        to,
        color,
        what,
        ..
    } = drawn;
    let Some(from) = from else {
        return figure(to, color, what, 1.0);
    };
    let from = resample(&from, SAMPLES);
    let even = resample(&to, SAMPLES);
    let even = match what {
        What::Shape(_) => aligned(&even, &from),
        What::Ink | What::Link => even,
    };
    glide(0.0, 1.0, Duration::from_millis(450), move |part: f32| {
        if part >= 1.0 {
            return figure(to.clone(), color, what, 1.0);
        }
        let pairs = from.iter().zip(&even);
        let points = pairs.map(|(from, to)| from.lerp(to, part)).collect();
        figure(points, color, what, part)
    })
}

/// `part` of the way to the finished thing.
fn figure(points: Rc<[Offset]>, color: Color, what: What, part: f32) -> Widget {
    let done = match what {
        What::Ink => 3.0,
        What::Link | What::Shape(_) => 2.0,
    };
    let line = filling(
        Line {
            points: points.clone(),
            color,
            width: 4.0f32.mul_add(1.0 - part, done * part),
        },
        draw_line,
    );
    let more = match what {
        What::Ink => return line,
        What::Link => filling(
            Tip {
                points,
                color,
                part,
            },
            draw_tip,
        ),
        What::Shape(frame) => filling(
            Dots {
                points,
                frame,
                color: fade(color, 0.45 * part),
            },
            draw_dots,
        ),
    };
    Stack::new([Positioned::fill(more), Positioned::fill(line)]).into()
}

#[derive(PartialEq)]
struct Line {
    points: Rc<[Offset]>,
    color: Color,
    width: f32,
}

fn draw_line(line: &Line, canvas: &mut Canvas, _: Size) {
    if !line.points.is_empty() {
        let path = Arc::new(smooth(&line.points));
        canvas.draw_path(path, &stroke(line.color, line.width), FillRule::NonZero);
    }
}

#[derive(PartialEq)]
struct Tip {
    points: Rc<[Offset]>,
    color: Color,
    part: f32,
}

/// The head of an arrow, which comes when its line is nearly straight.
fn draw_tip(tip: &Tip, canvas: &mut Canvas, _: Size) {
    if let (Some(from), Some(to)) = (tip.points.first(), tip.points.last()) {
        let angle = (to.y - from.y).atan2(to.x - from.x);
        let size = 9.0 * tip.part;
        let ink = stroke(fade(tip.color, tip.part), 2.0);
        for turn in [0.55, -0.55] {
            let (sin, cos) = (angle + turn).sin_cos();
            let wing = Offset::new(size.mul_add(-cos, to.x), size.mul_add(-sin, to.y));
            canvas.draw_line(wing, *to, &ink);
        }
    }
}

#[derive(PartialEq)]
struct Dots {
    points: Rc<[Offset]>,
    frame: Rect,
    color: Color,
}

/// Which pixels of a square of 4 by 4 are on: the first of a Bayer matrix.
const ON: [(f32, f32); 6] = [
    (0.0, 0.0),
    (2.0, 0.0),
    (1.0, 1.0),
    (2.0, 2.0),
    (0.0, 2.0),
    (3.0, 3.0),
];
const PIXEL: f32 = 2.0;

/// Fills a shape with a pattern of pixels.
fn draw_dots(dots: &Dots, canvas: &mut Canvas, _: Size) {
    let mut shape = Path::builder();
    if let Some((first, others)) = dots.points.split_first() {
        shape.move_to(*first);
        for point in others {
            shape.line_to(*point);
        }
        shape.close();
    }
    canvas.save();
    canvas.clip_path(Arc::new(shape.build()), true);
    let Rect { origin, size } = dots.frame;
    let steps = |length: f32| {
        let all = (0_u16..).map(|step| f32::from(step) * PIXEL * 4.0);
        all.take_while(move |at| *at < length)
    };
    let mut pixels = Path::builder();
    for y in steps(size.height) {
        for x in steps(size.width) {
            for (right, down) in ON {
                let left = right.mul_add(PIXEL, origin.x + x);
                let top = down.mul_add(PIXEL, origin.y + y);
                pixels.move_to(Offset::new(left, top));
                pixels.line_to(Offset::new(left + PIXEL, top));
                pixels.line_to(Offset::new(left + PIXEL, top + PIXEL));
                pixels.line_to(Offset::new(left, top + PIXEL));
                pixels.close();
            }
        }
    }
    let paint = Paint::new().color(dots.color);
    canvas.draw_path(Arc::new(pixels.build()), &paint, FillRule::NonZero);
    canvas.restore();
}

impl From<SketchPad> for Widget {
    fn from(value: SketchPad) -> Self {
        Self::with_mounted_value(
            || {
                Rc::new(Local {
                    stroke: Signal::new(Vec::new()),
                    history: Signal::new(Vec::new()),
                    naming: Signal::new(None),
                    text: TextEditingController::new(),
                    scope: FocusScopeNode::new(),
                    raw: RefCell::default(),
                })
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
