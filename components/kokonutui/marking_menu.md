# Marking menu

A round menu that opens where you press and takes the way you move.

```sh
cargo incular add kokonutui/marking_menu
```

- Works with incular 0.1.6
- Also adds: drawing, focus_panel, letters, motion, pressable, theme

## Usage

```rust
use crate::ui::{
    icons::lucide, kokonutui::marking_menu::{MarkingItem, MarkingMenu},
    theme::Theme, vector::vector,
};
use incular::{prelude::*, widgets::BuildContext};

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new("Press here, and move to a side"),
        |said, context: &BuildContext<'_>| {
            let theme = Theme::of(context);
            let area = Container::new()
                .width(400.0)
                .height(260.0)
                .alignment(Alignment::CENTER)
                .decoration(
                    BoxDecoration::new()
                        .color(theme.muted)
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(Text::new(said.get()).style(Theme::text(theme.muted_foreground)));
            let items = [
                ("Home", "Going home", lucide::HOUSE),
                ("Send", "Sent", lucide::SEND),
                ("Archive", "Archived", lucide::ARCHIVE),
                ("Delete", "Deleted", lucide::TRASH),
                ("Settings", "Here are the settings", lucide::SETTINGS),
            ];
            let items = items.map(|(name, done, icon)| {
                let said = said.clone();
                MarkingItem::new(
                    name,
                    move |color| vector(icon, 18.0, color),
                    move || {
                        said.set(done);
                    },
                )
            });
            MarkingMenu::new("Letter", area, items).into()
        },
    )
}
```

Its icons: `cargo incular add icons/lucide/archive icons/lucide/house icons/lucide/send icons/lucide/settings icons/lucide/trash`

## ui/kokonutui/marking_menu.rs

```rust
//! A round menu that opens where you press and takes the way you move.

use super::super::{
    drawing::{filling, square, stroke},
    focus_panel::focus_panel,
    letters::position,
    motion::glide,
    pressable::{Pressable, focus_ring},
    theme::Theme,
};
use incular::{
    config::Clip,
    gestures::KeyEventResult,
    prelude::*,
    widgets::{ExcludeSemantics, HitTestBehavior},
};
use std::{f32::consts::TAU, rc::Rc, time::Duration};

/// Something that the menu does.
#[derive(Clone)]
pub struct MarkingItem {
    label: String,
    icon: Rc<dyn Fn(Color) -> Widget>,
    on_select: Rc<dyn Fn()>,
}

impl MarkingItem {
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        icon: impl Fn(Color) -> Widget + 'static,
        on_select: impl Fn() + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            icon: Rc::new(icon),
            on_select: Rc::new(on_select),
        }
    }
}

/// Press, move towards something and let go; with some practice, without
/// looking. A press alone leaves the menu open, to choose with a click or a
/// key. Enter opens it for the keyboard.
#[derive(Clone)]
pub struct MarkingMenu {
    label: String,
    area: Widget,
    items: Rc<[MarkingItem]>,
}

#[derive(Clone)]
struct Local {
    /// Where the menu is open.
    at: Signal<Option<Offset>>,
    /// How far the pointer went from there, while it is down.
    moved: Signal<Option<Offset>>,
    focused: Signal<bool>,
    area: FocusNode,
}

impl Local {
    fn close(&self) {
        self.at.set(None);
        self.moved.set(None);
        self.area.request_focus();
    }
}

/// How far the items are from the middle.
const REACH: f32 = 72.0;
const BUTTON: f32 = 44.0;

impl MarkingMenu {
    /// `label` is the accessible name of `area`. The first item is at the
    /// top, the others follow clockwise.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        area: impl Into<Widget>,
        items: impl IntoIterator<Item = MarkingItem>,
    ) -> Self {
        Self {
            label: label.into(),
            area: area.into(),
            items: items.into_iter().collect(),
        }
    }

    fn angle(&self, index: usize) -> f32 {
        position(index) / position(self.items.len().max(1)) * TAU
    }

    /// The item in the direction of `moved`, if that is far enough.
    fn towards(&self, moved: Offset) -> Option<usize> {
        const FAR: f32 = 24.0;
        if moved.x.hypot(moved.y) < FAR {
            return None;
        }
        let angle = moved.x.atan2(-moved.y);
        let near = |index: &usize| {
            let away = (self.angle(*index) - angle).rem_euclid(TAU);
            away.min(TAU - away)
        };
        (0..self.items.len()).min_by(|one, two| near(one).total_cmp(&near(two)))
    }

    fn select(&self, index: usize, local: &Local) {
        local.close();
        if let Some(item) = self.items.get(index) {
            (item.on_select)();
        }
    }

    fn item(&self, index: usize, item: &MarkingItem, marked: bool, local: &Local) -> Widget {
        let (menu, state) = (self.clone(), local.clone());
        let look = item.clone();
        let button = Pressable::new(item.label.clone(), move |theme, state| {
            let lit = marked || state.hovered;
            let (fill, color) = if lit {
                (theme.primary, theme.primary_foreground)
            } else {
                (theme.popover, theme.popover_foreground)
            };
            Container::new()
                .width(BUTTON)
                .height(BUTTON)
                .alignment(Alignment::CENTER)
                .decoration(
                    theme
                        .popover_decoration()
                        .color(fill)
                        .border_radius(BorderRadius::circular(BUTTON / 2.0)),
                )
                .child((look.icon)(color))
                .into()
        })
        .radius(BUTTON / 2.0)
        .on_press(move || menu.select(index, &state));
        let (sin, cos) = self.angle(index).sin_cos();
        let corner = REACH + BUTTON / 2.0;
        Positioned::new(button)
            .left(sin.mul_add(REACH, corner) - BUTTON / 2.0)
            .top(cos.mul_add(-REACH, corner) - BUTTON / 2.0)
            .into()
    }

    fn menu(&self, local: &Local, scope: &FocusScopeNode, theme: &Theme) -> Widget {
        let marked = local.moved.get().and_then(|moved| self.towards(moved));
        let items = self.items.iter().enumerate();
        let items = items.map(|(at, item)| self.item(at, item, marked == Some(at), local));
        let line = (
            marked.map(|index| self.angle(index)),
            theme.primary,
            theme.border,
        );
        let spokes = filling(line, |(angle, lit, line), canvas, size| {
            let middle = Offset::new(size.width / 2.0, size.height / 2.0);
            canvas.draw_oval(
                square(middle, 5.0),
                &Paint::new().color(if angle.is_some() { *lit } else { *line }),
            );
            if let Some((sin, cos)) = angle.map(f32::sin_cos) {
                let far = REACH - BUTTON / 2.0;
                let end = Offset::new(sin.mul_add(far, middle.x), cos.mul_add(-far, middle.y));
                canvas.draw_line(middle, end, &stroke(*lit, 3.0));
            }
        });
        let name = marked.and_then(|index| self.items.get(index));
        let name = name.map(|item| {
            let name = Text::new(item.label.clone())
                .style(Theme::label(theme.popover_foreground))
                .max_lines(Some(1));
            let name = Container::new()
                .padding(EdgeInsets::symmetric(10.0, 4.0))
                .decoration(theme.popover_decoration())
                .child(name);
            let name = ExcludeSemantics::new(name);
            Positioned::new(Center::new(name))
                .left(0.0)
                .right(0.0)
                .top(-34.0)
        });
        let side = REACH.mul_add(2.0, BUTTON);
        let parts = std::iter::once(Widget::from(Positioned::fill(IgnorePointer::new(spokes))))
            .chain(items)
            .chain(name.map(Into::into));
        let menu = SizedBox::new()
            .width(side)
            .height(side)
            .child(Stack::new(parts).clip_behavior(Clip::None));
        let grown = glide(0.6, 1.0, Duration::from_millis(140), move |size: f32| {
            let light = size.mul_add(2.5, -1.5);
            Transform::scale(size, Opacity::new(light, menu.clone())).into()
        });
        let state = local.clone();
        focus_panel(scope.clone(), grown, move || {
            state.close();
            true
        })
    }

    fn build(&self, local: &Local, scope: &FocusScopeNode, theme: &Theme) -> Widget {
        let ring = local.focused.get() && local.at.get().is_none();
        let area = focus_ring(theme, theme.radius, ring, self.area.clone());
        let (start, go, end, menu) = (local.clone(), local.clone(), local.clone(), self.clone());
        let area = GestureDetector::new(area)
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true)
            .on_pan_down(move |event| {
                let open = start.at.get_untracked().is_some();
                start.at.set((!open).then_some(event.local_position));
                start.moved.set((!open).then_some(Offset::ZERO));
            })
            .on_pan_update(move |event| {
                if let Some(moved) = go.moved.get_untracked() {
                    let (x, y) = (moved.x + event.delta.x, moved.y + event.delta.y);
                    go.moved.set(Some(Offset::new(x, y)));
                }
            })
            .on_pan_end(move |_| {
                let moved = end.moved.get_untracked();
                end.moved.set(None);
                if let Some(index) = moved.and_then(|moved| menu.towards(moved)) {
                    menu.select(index, &end);
                }
            });
        let (focus, keys) = (local.focused.clone(), local.clone());
        let area = Focus::new(area)
            .node(local.area.clone())
            .include_semantics(false)
            .on_focus_change(move |here| {
                focus.set(here);
            })
            .on_key_event(move |_, event| {
                let opens = matches!(event.code, Code::Enter | Code::Space);
                if opens && event.state.is_down() && keys.at.get_untracked().is_none() {
                    let corner = REACH + BUTTON;
                    keys.at.set(Some(Offset::new(corner, corner)));
                    return KeyEventResult::Handled;
                }
                KeyEventResult::Ignored
            });
        let menu = local.at.get().map(|at| {
            let corner = REACH + BUTTON / 2.0;
            Positioned::new(self.menu(local, scope, theme))
                .left(at.x - corner)
                .top(at.y - corner)
        });
        let parts = std::iter::once(Widget::from(area)).chain(menu.map(Into::into));
        Semantics::new(Stack::new(parts).clip_behavior(Clip::None))
            .role(SemanticRole::Group)
            .label(self.label.clone())
            .expanded(local.at.get().is_some())
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }
}

impl From<MarkingMenu> for Widget {
    fn from(value: MarkingMenu) -> Self {
        let local = || {
            let local = Local {
                at: Signal::new(None),
                moved: Signal::new(None),
                focused: Signal::new(false),
                area: FocusNode::new(),
            };
            (local, FocusScopeNode::new())
        };
        Self::with_mounted_value(local, move |(local, scope), context| {
            value.build(local, scope, &Theme::of(context))
        })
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
