//! Slides to look through and to change.

use super::{
    super::{
        button::{Button, ButtonSize, ButtonVariant},
        drawing::{filling, stroke},
        icon::{Glyph, icon},
        input::Input,
        pressable::Pressable,
        roving::Direction,
        roving_group::{Choice, RovingGroup},
        theme::Theme,
    },
    slides::{Item, Look, PAGE, Slide, snap},
};
use incular::{
    prelude::*,
    widgets::{ExcludeSemantics, HitTestBehavior},
};
use std::rc::Rc;

/// The slides are yours. Choose something on a slide to drag it, to move it
/// with the arrow keys, or to take it away with Delete.
#[derive(Clone)]
pub struct Presentation {
    slides: Signal<Vec<Slide>>,
    fixed: bool,
}

struct Local {
    page: Signal<usize>,
    chosen: Signal<Option<usize>>,
    /// Where the thing that is dragged would be without any lines.
    pulled: Signal<Option<Offset>>,
    lines: Signal<Vec<(bool, f32)>>,
    /// What the slides were before each change, and after those taken back.
    past: Signal<Vec<Vec<Slide>>>,
    future: Signal<Vec<Vec<Slide>>>,
    text: TextEditingController,
}

/// Across a handle, and the least that can be taken hold of.
const HANDLE: f32 = 24.0;

impl Presentation {
    #[must_use]
    pub const fn new(slides: Signal<Vec<Slide>>) -> Self {
        Self {
            slides,
            fixed: false,
        }
    }

    /// Slides that can only be looked at.
    #[must_use]
    pub const fn fixed(mut self) -> Self {
        self.fixed = true;
        self
    }

    /// Notes how it is now, to come back to.
    fn remember(&self, local: &Local) {
        /// Enough for a while.
        const MOST: usize = 100;
        let now = self.slides.get_untracked();
        local.past.update(|past| {
            if past.len() == MOST {
                past.remove(0);
            }
            past.push(now);
        });
        local.future.set(Vec::new());
    }

    /// Goes one change back, or forward again.
    fn step(&self, local: &Local, from: &Signal<Vec<Vec<Slide>>>, to: &Signal<Vec<Vec<Slide>>>) {
        let mut left = from.get_untracked();
        if let Some(slides) = left.pop() {
            let now = self.slides.get_untracked();
            to.update(|to| to.push(now));
            from.set(left);
            local.chosen.set(None);
            self.slides.set(slides);
        }
    }

    fn change(&self, local: &Local, change: impl FnOnce(&mut Slide, usize)) {
        let page = local.page.get_untracked();
        if let Some(chosen) = local.chosen.get_untracked() {
            self.slides.update(|slides| {
                if let Some(slide) = slides.get_mut(page)
                    && chosen < slide.items.len()
                {
                    change(slide, chosen);
                }
            });
        }
    }

    fn choose(&self, local: &Local, chosen: Option<usize>) {
        local.chosen.set(chosen);
        let slides = self.slides.get_untracked();
        let slide = slides.get(local.page.get_untracked());
        let item = slide.and_then(|slide| slide.items.get(chosen?));
        if let Some(Item {
            look: Look::Text { text, .. },
            ..
        }) = item
        {
            local.text.set_text(text.clone());
        }
    }

    fn go(&self, local: &Local, page: usize) {
        if page < self.slides.get_untracked().len() {
            local.chosen.set(None);
            local.page.set(page);
        }
    }

    fn drag(&self, local: &Local, by: Offset) {
        let Some(at) = local.pulled.get_untracked() else {
            return;
        };
        let at = Offset::new(at.x + by.x, at.y + by.y);
        local.pulled.set(Some(at));
        let mut lines = Vec::new();
        self.change(local, |slide, chosen| {
            let size = slide.items[chosen].size;
            let others = slide.items.iter().enumerate();
            let others = others.filter(|(index, _)| *index != chosen);
            let (at, found) = snap(at, size, others.map(|(_, item)| item));
            slide.items[chosen].at = at;
            lines = found;
        });
        local.lines.set(lines);
    }

    /// Returns whether it used the key.
    fn key(&self, local: &Local, event: &KeyboardEvent) -> bool {
        let step = if event.modifiers.contains(Modifiers::SHIFT) {
            10.0
        } else {
            1.0
        };
        let by = match event.code {
            Code::ArrowLeft => Offset::new(-step, 0.0),
            Code::ArrowRight => Offset::new(step, 0.0),
            Code::ArrowUp => Offset::new(0.0, -step),
            Code::ArrowDown => Offset::new(0.0, step),
            Code::Delete | Code::Backspace => {
                self.remember(local);
                self.change(local, |slide, chosen| {
                    slide.items.remove(chosen);
                });
                local.chosen.set(None);
                return true;
            }
            Code::Escape => {
                local.chosen.set(None);
                return true;
            }
            _ => return false,
        };
        if !event.repeat {
            self.remember(local);
        }
        self.change(local, |slide, chosen| {
            let at = slide.items[chosen].at;
            slide.items[chosen].at = Offset::new(at.x + by.x, at.y + by.y);
        });
        true
    }

    /// One thing on the slide that can be chosen and dragged.
    fn item(&self, local: &Rc<Local>, index: usize, item: &Item, scale: f32) -> Widget {
        let here = local.chosen.get() == Some(index);
        let look = item.view(scale);
        let [across, down] = [item.size.width, item.size.height].map(|side| spare(side * scale));
        let press = Pressable::new(item.name(), move |theme, state| {
            let line = if here {
                theme.primary
            } else if state.hovered {
                theme.border
            } else {
                Color::TRANSPARENT
            };
            let line = filling(line, |color, canvas, size| {
                let all = Rect::from_origin_size(Offset::ZERO, size);
                canvas.draw_rect(all, &stroke(*color, 1.5));
            });
            let all = Stack::new([
                Positioned::fill(look.clone()),
                Positioned::fill(IgnorePointer::new(line)),
            ]);
            Padding::new(EdgeInsets::symmetric(across, down), all).into()
        })
        .semantics(move |semantics| semantics.selected(here));
        let (own, at) = (self.clone(), Rc::clone(local));
        let press = press.on_press(move || own.choose(&at, Some(index)));
        let (start, drag, keys) = (self.clone(), self.clone(), self.clone());
        let (first, more, end, typed) = (
            Rc::clone(local),
            Rc::clone(local),
            Rc::clone(local),
            Rc::clone(local),
        );
        let from = item.at;
        let press = GestureDetector::new(press)
            .on_pan_start(move |_| {
                start.choose(&first, Some(index));
                start.remember(&first);
                first.pulled.set(Some(from));
            })
            .on_pan_update(move |event| {
                let by = Offset::new(event.delta.x / scale, event.delta.y / scale);
                drag.drag(&more, by);
            })
            .on_pan_end(move |_| {
                end.pulled.set(None);
                end.lines.set(Vec::new());
            })
            .exclude_from_semantics(true);
        let press = Focus::new(press)
            .can_request_focus(false)
            .skip_traversal(true)
            .include_semantics(false)
            .on_key_event(move |_, event| {
                let used = event.state.is_down()
                    && typed.chosen.get_untracked() == Some(index)
                    && keys.key(&typed, &event);
                if used {
                    KeyEventResult::Handled
                } else {
                    KeyEventResult::Ignored
                }
            });
        KeyedSubtree::new(ValueKey::new(index), place(press, item, scale)).into()
    }

    fn handle(&self, local: &Rc<Local>, item: &Item, scale: f32) -> Widget {
        let dot = filling((), |(), canvas, size| {
            let middle = Offset::new(size.width / 2.0, size.height / 2.0);
            canvas.draw_circle(middle, 6.0, &Paint::new().color(Color::WHITE));
            canvas.draw_circle(middle, 6.0, &stroke(Color::BLACK, 1.5));
        });
        let (start, drag) = (self.clone(), self.clone());
        let (first, more) = (Rc::clone(local), Rc::clone(local));
        let dot = GestureDetector::new(dot)
            .on_pan_start(move |_| start.remember(&first))
            .on_pan_update(move |event| {
                let by = Offset::new(event.delta.x / scale, event.delta.y / scale);
                drag.change(&more, |slide, chosen| slide.items[chosen].resize(by));
            })
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true);
        let end = Offset::new(item.at.x + item.size.width, item.at.y + item.size.height);
        Positioned::new(MouseRegion::new(dot).cursor(MouseCursor::ResizeUpLeftDownRight))
            .left(end.x.mul_add(scale, -HANDLE / 2.0))
            .top(end.y.mul_add(scale, -HANDLE / 2.0))
            .width(HANDLE)
            .height(HANDLE)
            .into()
    }

    fn page(&self, local: &Rc<Local>, slide: &Slide, width: f32, color: Color) -> Widget {
        if self.fixed {
            return slide.view(width);
        }
        let scale = width / PAGE.width;
        let (own, away) = (self.clone(), Rc::clone(local));
        let back = GestureDetector::new(Container::new().color(slide.color))
            .on_tap(move || own.choose(&away, None))
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true);
        let back: Widget = Positioned::fill(back).into();
        let items = slide.items.iter().enumerate();
        let items = items.map(|(index, item)| self.item(local, index, item, scale));
        let chosen = local
            .chosen
            .get()
            .and_then(|chosen| slide.items.get(chosen));
        let handle = chosen.map(|item| self.handle(local, item, scale));
        let lines = filling((local.lines.get(), scale, color), draw_lines);
        let lines: Widget = Positioned::fill(IgnorePointer::new(lines)).into();
        let layers = std::iter::once(back)
            .chain(items)
            .chain([lines])
            .chain(handle);
        SizedBox::new()
            .width(width)
            .height(PAGE.height * scale)
            .child(ClipRect::new(Stack::new(layers)))
            .into()
    }

    fn pages(&self, local: &Rc<Local>, slides: &[Slide]) -> Widget {
        const WIDTH: f32 = 96.0;
        let choices = slides.iter().enumerate().map(|(index, slide)| {
            let (own, at) = (self.clone(), Rc::clone(local));
            let small = slide.view(WIDTH);
            Choice {
                enabled: true,
                control: Rc::new(move |chosen| {
                    let small = small.clone();
                    Pressable::new(format!("Slide {}", index + 1), move |theme, state| {
                        let line = if chosen {
                            theme.primary
                        } else if state.hovered {
                            theme.muted_foreground
                        } else {
                            theme.border
                        };
                        let look = BoxDecoration::new()
                            .border(Border::new(2.0, line))
                            .border_radius(BorderRadius::circular(4.0));
                        Container::new()
                            .padding(EdgeInsets::all(2.0))
                            .decoration(look)
                            .child(ExcludeSemantics::new(small.clone()))
                            .into()
                    })
                    .semantics(move |semantics| semantics.role(SemanticRole::Radio).checked(chosen))
                }),
                on_select: Rc::new(move || own.go(&at, index)),
            }
        });
        let now = Some(local.page.get());
        let pages = RovingGroup::new(Direction::Vertical, choices, now, |pages| {
            Column::new(pages)
                .main_axis_size(MainAxisSize::Min)
                .spacing(8.0)
                .into()
        });
        let pages = Semantics::new(pages)
            .role(SemanticRole::RadioGroup)
            .label("Slides")
            .container(true)
            .explicit_child_nodes(true);
        let pages = Padding::new(EdgeInsets::all(10.0), pages);
        SingleChildScrollView::new(pages).into()
    }

    fn bar(&self, local: &Rc<Local>, slides: &[Slide], theme: &Theme) -> Widget {
        let (page, count) = (local.page.get(), slides.len());
        let button = |label: &str, look: fn(Color) -> Widget| {
            Button::icon(label, look).variant(ButtonVariant::Ghost)
        };
        let (back, forth) = (self.clone(), self.clone());
        let (one, two) = (Rc::clone(local), Rc::clone(local));
        let previous = button("Previous slide", |color| {
            icon(Glyph::ChevronLeft, 16.0, color)
        })
        .enabled(page > 0)
        .on_press(move || back.go(&one, page.saturating_sub(1)));
        let next = button("Next slide", |color| icon(Glyph::ChevronRight, 16.0, color))
            .enabled(page + 1 < count)
            .on_press(move || forth.go(&two, page + 1));
        let place = Text::new(format!("{} of {count}", (page + 1).min(count)))
            .style(Theme::small(theme.muted_foreground));
        let mut parts: Vec<Widget> = vec![previous.into(), place.into(), next.into()];
        if self.fixed {
            let parts = Row::new(parts).main_axis_alignment(MainAxisAlignment::Center);
            return parts.spacing(4.0).into();
        }
        let slide = slides.get(page);
        let chosen = local.chosen.get();
        let item = slide.and_then(|slide| slide.items.get(chosen?));
        let middle = if item.is_some_and(|item| matches!(item.look, Look::Text { .. })) {
            let (own, at) = (self.clone(), Rc::clone(local));
            let input = Input::new("Text", local.text.clone()).on_change(move |typed| {
                own.remember(&at);
                own.change(&at, |slide, chosen| {
                    if let Look::Text { text, .. } = &mut slide.items[chosen].look {
                        *text = typed;
                    }
                });
            });
            Padding::new(EdgeInsets::symmetric(8.0, 0.0), input).into()
        } else {
            Widget::from(SizedBox::shrink())
        };
        parts.push(Expanded::new(middle).into());
        let (undo, redo) = (self.clone(), self.clone());
        let (one, two) = (Rc::clone(local), Rc::clone(local));
        let undo = Button::new("Undo")
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Small)
            .enabled(!local.past.get().is_empty())
            .on_press(move || undo.step(&one, &one.past, &one.future));
        let redo = Button::new("Redo")
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Small)
            .enabled(!local.future.get().is_empty())
            .on_press(move || redo.step(&two, &two.future, &two.past));
        parts.extend([undo.into(), redo.into()]);
        Row::new(parts).spacing(4.0).into()
    }

    fn build(&self, local: &Rc<Local>, theme: &Theme) -> Widget {
        let slides = self.slides.get();
        let bar = Padding::new(EdgeInsets::all(6.0), self.bar(local, &slides, theme));
        let color = theme.destructive;
        let (own, at) = (self.clone(), Rc::clone(local));
        let page = slides.get(local.page.get()).cloned();
        let page = LayoutBuilder::new(move |_, room| {
            let fits = room.max_height() * PAGE.width / PAGE.height;
            let width = room.max_width().min(fits);
            let page = page.as_ref();
            let page = page.map(|page| own.page(&at, page, width, color));
            Center::new(page.unwrap_or_else(|| SizedBox::shrink().into())).into()
        });
        let page = Container::new()
            .color(theme.muted)
            .padding(EdgeInsets::all(16.0))
            .child(page);
        let main = Row::new([self.pages(local, &slides), Expanded::new(page).into()])
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        let line = Container::new().height(1.0).color(theme.border);
        let all = Column::new([Widget::from(Expanded::new(main)), line.into(), bar.into()])
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        Container::new()
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(ClipRRect::new(theme.radius, all))
            .into()
    }
}

/// What has to be added on both sides of `length` to take hold of it easily.
fn spare(length: f32) -> f32 {
    (HANDLE - length).max(0.0) / 2.0
}

fn place(child: impl Into<Widget>, item: &Item, scale: f32) -> Positioned {
    let [width, height] = [item.size.width, item.size.height].map(|side| side * scale);
    Positioned::new(child)
        .left(item.at.x.mul_add(scale, -spare(width)))
        .top(item.at.y.mul_add(scale, -spare(height)))
        .width(width.max(HANDLE))
        .height(height.max(HANDLE))
}

fn draw_lines(
    (lines, scale, color): &(Vec<(bool, f32)>, f32, Color),
    canvas: &mut Canvas,
    size: Size,
) {
    let paint = stroke(*color, 1.0);
    for (upright, at) in lines {
        let at = at * scale;
        let [from, to] = if *upright {
            [Offset::new(at, 0.0), Offset::new(at, size.height)]
        } else {
            [Offset::new(0.0, at), Offset::new(size.width, at)]
        };
        canvas.draw_line(from, to, &paint);
    }
}

impl From<Presentation> for Widget {
    fn from(value: Presentation) -> Self {
        let local = || {
            Rc::new(Local {
                page: Signal::new(0),
                chosen: Signal::new(None),
                pulled: Signal::new(None),
                lines: Signal::new(Vec::new()),
                past: Signal::new(Vec::new()),
                future: Signal::new(Vec::new()),
                text: TextEditingController::new(),
            })
        };
        Self::with_mounted_value(local, move |local, context| {
            value.build(local, &Theme::of(context))
        })
    }
}

// Adapted from Dice UI, <https://github.com/sadmann7/diceui>, under the MIT License:
//
// Copyright (c) 2024 Sadman Sakib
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
