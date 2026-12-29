# Save button

Saves something in the collection used last, and offers another.

```sh
cargo incular add kokonutui/save_button
```

- Works with incular 0.1.6
- Also adds: button, countdown, drawing, icon, input, motion, pressable, theme

## Usage

```rust
use crate::ui::{
    kokonutui::save_button::{Collection, SaveButton},
    theme::hex,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || {
            let collections = vec![
                Collection::new("Weekend trips", hex(0x00f9_7316), 12),
                Collection::new("Tokyo 2027", hex(0x000e_a5e9), 31),
                Collection::new("Places to eat", hex(0x0010_b981), 48),
            ];
            (Signal::new(collections), Signal::new(None))
        },
        |(collections, saved), _| {
            let button = SaveButton::new(collections.clone(), saved.clone());
            SizedBox::new()
                .height(330.0)
                .child(Align::new(Alignment::TOP_CENTER, button))
                .into()
        },
    )
}
```

## ui/kokonutui/save_button.rs

```rust
//! Saves something in the collection used last, and offers another.

use super::super::{
    button::{Button, ButtonSize, ButtonVariant},
    countdown::pause,
    drawing::{drawing, stroke},
    icon::{Glyph, icon},
    input::Input,
    motion::glide,
    pressable::Pressable,
    theme::{Theme, hex},
};
use incular::{
    prelude::*,
    rendering::FillRule,
    widgets::{AnimatedSize, ClipRect, KeyedSubtree, MouseRegion, ValueKey},
};
use std::{sync::Arc, time::Duration};

const WIDTH: f32 = 304.0;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Collection {
    pub name: String,
    pub color: Color,
    /// What is in it, without what is saved here.
    pub count: usize,
}

impl Collection {
    #[must_use]
    pub fn new(name: impl Into<String>, color: Color, count: usize) -> Self {
        Self {
            name: name.into(),
            color,
            count,
        }
    }
}

/// The colors of the collections that are made here.
const COLORS: [Color; 4] = [
    hex(0x00fb_7185),
    hex(0x00fc_d34d),
    hex(0x002d_d4bf),
    hex(0x0081_8cf8),
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum View {
    Closed,
    Saved,
    Moved,
    Removed,
    Picking,
}

struct Local {
    view: Signal<View>,
    last: Signal<usize>,
    hovered: Signal<bool>,
    name: TextEditingController,
}

/// Says where it saved in a panel under it, which takes room only while it is
/// open.
#[derive(Clone)]
pub struct SaveButton {
    collections: Signal<Vec<Collection>>,
    saved: Signal<Option<usize>>,
}

impl SaveButton {
    /// `saved` is the collection in which it is, by its place in
    /// `collections`. Both are signals you own; the user can add a collection.
    #[must_use]
    pub fn new(collections: Signal<Vec<Collection>>, saved: Signal<Option<usize>>) -> Self {
        Self { collections, saved }
    }

    fn button(&self, local: &Local) -> Widget {
        const RADIUS: f32 = 20.0;
        let on = self.saved.get().is_some();
        let (saved, collections) = (self.saved.clone(), self.collections.clone());
        let (view, last) = (local.view.clone(), local.last.clone());
        Pressable::new("Save", move |theme, state| {
            let (fill, color, line) = match (on, state.hovered) {
                (true, _) => (theme.primary, theme.primary_foreground, theme.primary),
                (false, true) => (theme.accent, theme.foreground, theme.border),
                (false, false) => (theme.background, theme.foreground, theme.border),
            };
            let full = if on { 1.0 } else { 0.0 };
            let ribbon = glide(full, full, Duration::from_millis(260), move |full: f32| {
                drawing(
                    Size::new(16.0, 16.0),
                    (full, color),
                    |(full, color), canvas, size| {
                        ribbon(*full, *color, canvas, size);
                    },
                )
            });
            let text = Text::new(if on { "Saved" } else { "Save" }).style(Theme::label(color));
            Container::new()
                .height(RADIUS * 2.0)
                .padding(EdgeInsets::only(14.0, 0.0, 16.0, 0.0))
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border(Border::new(1.0, line))
                        .border_radius(BorderRadius::circular(RADIUS)),
                )
                .child(
                    Row::new([ribbon, text.into()])
                        .main_axis_size(MainAxisSize::Min)
                        .spacing(8.0),
                )
                .into()
        })
        .radius(RADIUS)
        .semantics(move |own| own.toggled(on))
        .on_press(move || {
            if saved.get_untracked().is_some() {
                saved.set(None);
                view.set(View::Removed);
                return;
            }
            let most = collections.get_untracked().len();
            if most > 0 {
                saved.set(Some(last.get_untracked().min(most - 1)));
                view.set(View::Saved);
            } else {
                view.set(View::Picking);
            }
        })
        .into()
    }

    /// Puts it in another collection, or in one for the first time.
    fn pick(&self, local: &Local) -> impl Fn(usize) + Clone + 'static {
        let (view, last, saved) = (local.view.clone(), local.last.clone(), self.saved.clone());
        move |index| {
            let before = saved.get_untracked();
            saved.set(Some(index));
            last.set(index);
            view.set(if before.is_some_and(|before| before != index) {
                View::Moved
            } else {
                View::Saved
            });
        }
    }

    /// One line about what happened.
    fn strip(&self, local: &Local, view: View, theme: &Theme) -> Widget {
        let place = self.saved.get();
        let collection = place.and_then(|place| self.collections.get().get(place).cloned());
        let muted = Theme::text(theme.muted_foreground);
        let line = match collection.filter(|_| view != View::Removed) {
            None => Row::new([Widget::from(Text::new("Removed from saved").style(muted))]),
            Some(collection) => {
                let verb = if view == View::Moved {
                    "Moved to"
                } else {
                    "Saved to"
                };
                let name = Text::new(collection.name)
                    .style(Theme::label(theme.popover_foreground))
                    .max_lines(Some(1))
                    .overflow(TextOverflow::Ellipsis);
                let own = local.view.clone();
                let change = Button::new("Change")
                    .size(ButtonSize::Small)
                    .variant(ButtonVariant::Ghost)
                    .on_press(move || {
                        own.set(View::Picking);
                    });
                Row::new([
                    swatch(collection.color, 20.0),
                    Text::new(verb).style(muted).into(),
                    Expanded::new(name).into(),
                    change.into(),
                ])
                .spacing(8.0)
            }
        };
        let line = Container::new()
            .height(48.0)
            .padding(EdgeInsets::only(12.0, 0.0, 8.0, 0.0))
            .child(line);
        let line = Semantics::new(line)
            .role(SemanticRole::Status)
            .live_region(true)
            .container(true);
        if local.hovered.get() {
            return line.into();
        }
        // It closes by itself unless the pointer is on it.
        let stay = Duration::from_millis(if view == View::Removed { 1600 } else { 4000 });
        let own = local.view.clone();
        pause(stay, line, move || {
            own.set(View::Closed);
        })
    }

    fn picker(&self, local: &Local, theme: &Theme) -> Widget {
        let saved = self.saved.get();
        let pick = self.pick(local);
        let collections = self.collections.get();
        let title = Text::new("Save to").style(Theme::small(theme.muted_foreground));
        let title = Padding::new(EdgeInsets::only(8.0, 6.0, 8.0, 4.0), title);
        let mut rows = vec![Widget::from(title)];
        rows.extend(collections.iter().enumerate().map(|(index, collection)| {
            let pick = pick.clone();
            row(collection, saved == Some(index), move || pick(index))
        }));
        let (all, name) = (self.collections.clone(), local.name.clone());
        let create = move || {
            let given = name.text().trim().to_owned();
            if given.is_empty() {
                return;
            }
            let place = all.get_untracked().len();
            let color = COLORS[place % COLORS.len()];
            all.update(|all| all.push(Collection::new(given, color, 0)));
            name.clear();
            pick(place);
        };
        let (enter, empty) = (create.clone(), local.name.text().trim().is_empty());
        let field = Input::new("New collection", local.name.clone())
            .placeholder("New collection")
            .on_submit(move |_| enter());
        let create = Button::new("Create")
            .size(ButtonSize::Small)
            .enabled(!empty)
            .on_press(create);
        let new = Row::new([Widget::from(Expanded::new(field)), create.into()]).spacing(8.0);
        rows.push(Padding::new(EdgeInsets::all(6.0), new).into());
        let rows = Column::new(rows)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        Padding::new(EdgeInsets::all(6.0), rows).into()
    }

    fn build(&self, local: &Local, theme: &Theme) -> Widget {
        let view = local.view.get();
        let content = match view {
            View::Closed => SizedBox::new().width(WIDTH).into(),
            View::Picking => self.picker(local, theme),
            View::Saved | View::Moved | View::Removed => self.strip(local, view, theme),
        };
        let key = match view {
            View::Closed => 0,
            View::Picking => 1,
            View::Saved => 2,
            View::Moved => 3,
            View::Removed => 4,
        };
        let content = KeyedSubtree::new(ValueKey::new(key), content);
        let content =
            AnimatedSize::new(Duration::from_millis(200), content).alignment(Alignment::TOP_CENTER);
        let mut panel = Container::new().width(WIDTH).child(ClipRect::new(content));
        if view != View::Closed {
            panel = panel.decoration(theme.popover_decoration());
        }
        let all = Column::new([self.button(local), panel.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(8.0);
        let (enter, exit) = (local.hovered.clone(), local.hovered.clone());
        let all = MouseRegion::new(all)
            .on_enter(move |_| {
                enter.set(true);
            })
            .on_exit(move |_| {
                exit.set(false);
            });
        let own = local.view.clone();
        Focus::new(all)
            .can_request_focus(false)
            .skip_traversal(true)
            .include_semantics(false)
            .on_key_event(move |_, event| {
                let open = own.get_untracked() != View::Closed;
                if open && event.code == Code::Escape && event.state.is_down() {
                    own.set(View::Closed);
                    KeyEventResult::Handled
                } else {
                    KeyEventResult::Ignored
                }
            })
            .into()
    }
}

fn swatch(color: Color, size: f32) -> Widget {
    Container::new()
        .width(size)
        .height(size)
        .decoration(
            BoxDecoration::new()
                .color(color)
                .border_radius(BorderRadius::circular(size / 3.5)),
        )
        .into()
}

fn row(collection: &Collection, here: bool, on_press: impl Fn() + 'static) -> Widget {
    let own = collection.clone();
    let count = own.count + usize::from(here);
    Pressable::new(
        format!("{}, {count} saved", collection.name),
        move |theme, state| {
            let name = Text::new(own.name.clone())
                .style(Theme::text(theme.popover_foreground))
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis);
            let count =
                Text::new(format!("{count} saved")).style(Theme::small(theme.muted_foreground));
            let texts = Column::new([name, count])
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Start);
            let mut parts = vec![swatch(own.color, 28.0), Expanded::new(texts).into()];
            if here {
                parts.push(icon(Glyph::Check, 16.0, theme.popover_foreground));
            }
            let fill = if state.hovered {
                theme.accent
            } else {
                Color::TRANSPARENT
            };
            Container::new()
                .height(46.0)
                .padding(EdgeInsets::symmetric(8.0, 0.0))
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(Row::new(parts).spacing(10.0))
                .into()
        },
    )
    .semantics(move |own| own.selected(here))
    .on_press(on_press)
    .into()
}

/// A bookmark that fills from the top.
fn ribbon(full: f32, color: Color, canvas: &mut Canvas, size: Size) {
    let unit = size.width / 16.0;
    let at = |x: f32, y: f32| Offset::new(x * unit, y * unit);
    let mut path = Path::builder();
    path.move_to(at(3.5, 1.5))
        .line_to(at(12.5, 1.5))
        .line_to(at(12.5, 13.7))
        .line_to(at(8.0, 10.7))
        .line_to(at(3.5, 13.7))
        .close();
    let path = Arc::new(path.build());
    canvas.save();
    let part = Size::new(size.width, size.height * full);
    let part = Rect::from_origin_size(Offset::ZERO, part);
    canvas.clip_rect(part, ClipOp::Intersect, true);
    canvas.draw_path(path.clone(), &Paint::new().color(color), FillRule::NonZero);
    canvas.restore();
    let line = stroke(color, 1.5 * unit);
    canvas.draw_path(path, &line, FillRule::NonZero);
}

impl From<SaveButton> for Widget {
    fn from(value: SaveButton) -> Self {
        let start = value.saved.get_untracked().unwrap_or(0);
        Self::with_mounted_value(
            move || Local {
                view: Signal::new(View::Closed),
                last: Signal::new(start),
                hovered: Signal::new(false),
                name: TextEditingController::new(),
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
