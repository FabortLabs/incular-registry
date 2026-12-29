# Tool dock

The tools of a canvas, in a bar that can be thrown to any of its edges.

```sh
cargo incular add kokonutui/tool_dock
```

- Works with incular 0.1.6
- Also adds: drawing, focus_panel, icon, kbd, motion, popup, pressable, roving, theme, tooltip

## Usage

```rust
use crate::ui::{
    icon::{Glyph, icon},
    kokonutui::tool_dock::{DockEdge, DockTool, ToolDock},
    marks::{Mark, mark},
    theme::Theme,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || {
            (
                Signal::new("Draw".to_owned()),
                Signal::new(DockEdge::Bottom),
            )
        },
        |(picked, edge), context| {
            let theme = Theme::of(context);
            let hint = Text::new(format!("{} is picked", picked.get()))
                .style(Theme::text(theme.muted_foreground));
            let canvas = Container::new()
                .alignment(Alignment::CENTER)
                .decoration(
                    BoxDecoration::new()
                        .color(theme.muted)
                        .border(Border::new(1.0, theme.border))
                        .border_radius(BorderRadius::circular(16.0)),
                )
                .child(hint);
            let drawn = |glyph| move |color| mark(glyph, 18.0, color);
            let arrow = |name: &str, glyph| DockTool::new(name, drawn(glyph));
            let dock = ToolDock::new("Tools", picked.clone(), edge.clone(), canvas)
                .tool(DockTool::new("Draw", drawn(Mark::Pencil)).key(Code::KeyP, "P"))
                .group([
                    arrow("Arrow right", Mark::ArrowRight).key(Code::KeyA, "A"),
                    arrow("Arrow up", Mark::ArrowUp).key(Code::KeyU, "U"),
                    arrow("Arrow down", Mark::ArrowDown),
                ])
                .tool(
                    DockTool::new("Star", |color| icon(Glyph::Star, 18.0, color))
                        .key(Code::KeyS, "S"),
                )
                .tool(DockTool::new("Pin", drawn(Mark::Pin)).key(Code::KeyC, "C"))
                .tool(DockTool::new("Erase", drawn(Mark::Trash)).key(Code::KeyE, "E"));
            SizedBox::new().height(340.0).child(dock).into()
        },
    )
}
```

## ui/kokonutui/tool_dock.rs

```rust
//! The tools of a canvas, in a bar that can be thrown to any of its edges.

use super::super::{
    drawing::drawing,
    focus_panel::focus_panel,
    icon::{Glyph, icon},
    kbd::Kbd,
    motion::glide,
    popup::Popup,
    pressable::Pressable,
    roving::{Direction, step},
    theme::Theme,
    tooltip::Tooltip,
};
use incular::{
    config::StackFit,
    prelude::*,
    rendering::FillRule,
    widgets::{BuildContext, HitTestBehavior},
};
use std::{cell::RefCell, f32::consts::FRAC_PI_2, rc::Rc, sync::Arc, time::Duration};

/// A tool, with the key that picks it.
#[derive(Clone)]
pub struct DockTool {
    name: String,
    key: Option<(Code, String)>,
    icon: Rc<dyn Fn(Color) -> Widget>,
}

impl DockTool {
    #[must_use]
    pub fn new(name: impl Into<String>, icon: impl Fn(Color) -> Widget + 'static) -> Self {
        Self {
            name: name.into(),
            key: None,
            icon: Rc::new(icon),
        }
    }

    /// `name` is what is written on the key.
    #[must_use]
    pub fn key(mut self, key: Code, name: impl Into<String>) -> Self {
        self.key = Some((key, name.into()));
        self
    }
}

/// The edge that the bar is at.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum DockEdge {
    Top,
    Right,
    #[default]
    Bottom,
    Left,
}

impl DockEdge {
    const fn is_upright(self) -> bool {
        matches!(self, Self::Left | Self::Right)
    }

    const fn next(self) -> Self {
        match self {
            Self::Bottom => Self::Left,
            Self::Left => Self::Top,
            Self::Top => Self::Right,
            Self::Right => Self::Bottom,
        }
    }

    /// The one that is nearest to `at`.
    #[must_use]
    pub fn nearest(at: Offset, canvas: Size) -> Self {
        let edges = [
            (Self::Bottom, canvas.height - at.y),
            (Self::Top, at.y),
            (Self::Left, at.x),
            (Self::Right, canvas.width - at.x),
        ];
        let nearest = edges.into_iter().min_by(|one, two| one.1.total_cmp(&two.1));
        nearest.map_or_else(Self::default, |edge| edge.0)
    }

    /// Where the middle of a bar of `size` rests.
    fn rest(self, canvas: Size, size: Size) -> Offset {
        let (across, down) = (canvas.width / 2.0, canvas.height / 2.0);
        match self {
            Self::Top => Offset::new(across, GAP + size.height / 2.0),
            Self::Bottom => Offset::new(across, canvas.height - GAP - size.height / 2.0),
            Self::Left => Offset::new(GAP + size.width / 2.0, down),
            Self::Right => Offset::new(canvas.width - GAP - size.width / 2.0, down),
        }
    }
}

const GAP: f32 = 12.0;
const BUTTON: f32 = 36.0;
const GRIP: f32 = 24.0;
const LINE: f32 = 9.0;
const PADDING: f32 = 4.0;

/// The name of the picked tool and the edge are signals you own.
///
/// The bar can be dragged by its grip; Enter on the grip takes it to the next
/// edge. While focus is in the canvas, the keys of the tools pick them.
#[derive(Clone)]
pub struct ToolDock {
    label: String,
    slots: Rc<[Vec<DockTool>]>,
    picked: Signal<String>,
    edge: Signal<DockEdge>,
    canvas: Widget,
}

struct Local {
    /// Where the middle of the bar is while it is dragged.
    dragged: Signal<Option<Offset>>,
    /// The tool picked last in each slot.
    last: RefCell<Vec<usize>>,
    /// One for the grip, one for each slot.
    nodes: Vec<FocusNode>,
    menus: Vec<MenuController>,
    /// The place in the bar that Tab goes to.
    stop: Signal<usize>,
    canvas: FocusNode,
}

impl ToolDock {
    /// `canvas` is what the tools work on. It fills the space it is given,
    /// with the bar over it.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        picked: Signal<String>,
        edge: Signal<DockEdge>,
        canvas: impl Into<Widget>,
    ) -> Self {
        Self {
            label: label.into(),
            slots: Rc::new([]),
            picked,
            edge,
            canvas: canvas.into(),
        }
    }

    #[must_use]
    pub fn tool(self, tool: DockTool) -> Self {
        self.group([tool])
    }

    /// Several tools in one place, which shows the one picked last. A click
    /// on it again or the arrow key away from the bar opens the others.
    #[must_use]
    pub fn group(mut self, tools: impl IntoIterator<Item = DockTool>) -> Self {
        let tools: Vec<DockTool> = tools.into_iter().collect();
        if !tools.is_empty() {
            let slots = self.slots.iter().cloned().chain([tools]);
            self.slots = slots.collect();
        }
        self
    }

    fn size(&self, edge: DockEdge) -> Size {
        let count = u16::try_from(self.slots.len()).map_or(65_535.0, f32::from);
        let long = count.mul_add(BUTTON, 2.0f32.mul_add(PADDING, GRIP + LINE));
        let short = 2.0f32.mul_add(PADDING, BUTTON);
        if edge.is_upright() {
            Size::new(short, long)
        } else {
            Size::new(long, short)
        }
    }

    /// The tool that the slot shows.
    fn shown(&self, slot: usize, local: &Local) -> Option<&DockTool> {
        let tools = self.slots.get(slot)?;
        let picked = self.picked.get();
        if let Some(at) = tools.iter().position(|tool| tool.name == picked)
            && let Some(last) = local.last.borrow_mut().get_mut(slot)
        {
            *last = at;
        }
        let last = local.last.borrow().get(slot).copied().unwrap_or(0);
        tools.get(last)
    }

    /// Picks the tool whose key was pressed.
    fn press(&self, event: &KeyboardEvent) -> bool {
        let held = Modifiers::CONTROL | Modifiers::ALT | Modifiers::META;
        if !event.state.is_down() || event.repeat || event.modifiers.intersects(held) {
            return false;
        }
        let mut tools = self.slots.iter().flatten();
        let pressed = |tool: &&DockTool| tool.key.as_ref().is_some_and(|key| key.0 == event.code);
        let tool = tools.find(pressed);
        if let Some(tool) = tool {
            self.picked.set(tool.name.clone());
        }
        tool.is_some()
    }

    /// Moves along the bar, or opens the tools behind the focused one.
    fn move_along(&self, local: &Local, code: Code, text: TextDirection) -> bool {
        let upright = self.edge.get_untracked().is_upright();
        let direction = if upright {
            Direction::Vertical
        } else {
            Direction::Horizontal
        };
        let stop = local.stop.get_untracked();
        let enabled = vec![true; self.slots.len() + 1];
        if let Some(next) = step(code, Some(stop), &enabled, direction, text) {
            local.stop.set(next);
            if let Some(node) = local.nodes.get(next) {
                node.request_focus();
            }
            return true;
        }
        let away = if upright {
            matches!(code, Code::ArrowLeft | Code::ArrowRight)
        } else {
            matches!(code, Code::ArrowUp | Code::ArrowDown)
        };
        let Some(slot) = stop.checked_sub(1).filter(|_| away) else {
            return false;
        };
        let many = self.slots.get(slot).is_some_and(|tools| tools.len() > 1);
        if let Some(menu) = local.menus.get(slot).filter(|_| many) {
            menu.open(None);
        }
        many
    }

    fn slot(&self, slot: usize, local: &Rc<Local>, context: &BuildContext<'_>) -> Widget {
        let (Some(tool), Some(menu)) = (self.shown(slot, local), local.menus.get(slot)) else {
            return SizedBox::shrink().into();
        };
        let on = self.picked.get() == tool.name;
        let many = self.slots.get(slot).is_some_and(|tools| tools.len() > 1);
        let (icon, picked) = (tool.icon.clone(), self.picked.clone());
        let (name, stop) = (tool.name.clone(), local.stop.clone());
        let opened = menu.clone();
        let mut button = Pressable::new(tool.name.clone(), move |theme, state| {
            let (fill, color) = match (on, state.hovered) {
                (true, _) => (theme.primary, theme.primary_foreground),
                (false, true) => (theme.accent, theme.foreground),
                (false, false) => (Color::TRANSPARENT, theme.muted_foreground),
            };
            let mut layers = vec![Widget::from(Center::new(icon(color)))];
            if many {
                layers.push(Positioned::new(more(color)).right(5.0).bottom(5.0).into());
            }
            Container::new()
                .width(BUTTON)
                .height(BUTTON)
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border_radius(BorderRadius::circular(RADIUS)),
                )
                .child(Stack::new(layers).fit(StackFit::Expand))
                .into()
        })
        .radius(RADIUS)
        .skip_traversal(local.stop.get() != slot + 1)
        .semantics(move |own| own.toggled(on))
        .on_press(move || {
            stop.set(slot + 1);
            if on && many {
                opened.open(None);
            } else {
                picked.set(name.clone());
            }
        });
        if let Some(node) = local.nodes.get(slot + 1) {
            button = button.focus_node(node.clone());
        }
        let hint = tool.key.as_ref().map_or_else(
            || tool.name.clone(),
            |(_, key)| format!("{} ({key})", tool.name),
        );
        let button = Tooltip::new(hint, button);
        if !many {
            return button.into();
        }
        let (value, state) = (self.clone(), local.clone());
        Popup::new(menu.clone(), button, move |context| {
            value.others(slot, &state, &Theme::of(context))
        })
        .build(context)
    }

    /// The tools of one slot, by name.
    fn others(&self, slot: usize, local: &Rc<Local>, theme: &Theme) -> Widget {
        let picked = self.picked.get();
        let tools = self.slots.get(slot).into_iter().flatten().map(|tool| {
            let on = tool.name == picked;
            let (shown, own, state) = (tool.clone(), self.picked.clone(), local.clone());
            Pressable::new(tool.name.clone(), move |theme, state| {
                let color = theme.popover_foreground;
                let name = Text::new(shown.name.clone()).style(Theme::text(color));
                let mut row = vec![(shown.icon)(color), Expanded::new(name).into()];
                row.extend(
                    shown
                        .key
                        .as_ref()
                        .map(|(_, key)| Kbd::new([key.as_str()]).into()),
                );
                let fill = if on || state.hovered {
                    theme.accent
                } else {
                    Color::TRANSPARENT
                };
                Container::new()
                    .padding(EdgeInsets::symmetric(8.0, 6.0))
                    .decoration(
                        BoxDecoration::new()
                            .color(fill)
                            .border_radius(BorderRadius::circular(8.0)),
                    )
                    .child(Row::new(row).spacing(10.0))
                    .into()
            })
            .radius(8.0)
            .semantics(move |own| own.role(SemanticRole::Radio).checked(on))
            .on_press({
                let name = tool.name.clone();
                move || {
                    own.set(name.clone());
                    close(&state, slot);
                }
            })
        });
        let list = Column::new(tools)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        let list = Container::new()
            .width(176.0)
            .padding(EdgeInsets::all(4.0))
            .decoration(theme.popover_decoration())
            .child(list);
        let state = local.clone();
        focus_panel(FocusScopeNode::new(), list, move || {
            close(&state, slot);
            true
        })
    }

    fn grip(&self, local: &Rc<Local>, canvas: Size) -> Widget {
        let edge = self.edge.get();
        let (own, stop) = (self.edge.clone(), local.stop.clone());
        let mut grip = Pressable::new("Move the toolbar", move |theme, state| {
            let color = if state.hovered {
                theme.foreground
            } else {
                theme.muted_foreground
            };
            let (width, height, turn) = if edge.is_upright() {
                (BUTTON, GRIP, FRAC_PI_2)
            } else {
                (GRIP, BUTTON, 0.0)
            };
            SizedBox::new()
                .width(width)
                .height(height)
                .child(Center::new(Transform::rotation(
                    turn,
                    icon(Glyph::Grip, 16.0, color),
                )))
                .into()
        })
        .radius(6.0)
        .skip_traversal(local.stop.get() != 0)
        .on_press(move || {
            stop.set(0);
            own.update(|edge| *edge = edge.next());
        });
        if let Some(node) = local.nodes.first() {
            grip = grip.focus_node(node.clone());
        }
        let (moved, end, cancel) = (
            local.dragged.clone(),
            local.dragged.clone(),
            local.dragged.clone(),
        );
        let (own, rest) = (self.edge.clone(), edge.rest(canvas, self.size(edge)));
        GestureDetector::new(grip)
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true)
            .on_pan_update(move |event| {
                let at = moved.get_untracked().unwrap_or(rest);
                let at = Offset::new(at.x + event.delta.x, at.y + event.delta.y);
                moved.set(Some(at));
            })
            .on_pan_end(move |event| {
                // A throw goes on for a moment.
                const ON: f32 = 0.2;
                let speed = event.velocity.pixels_per_second;
                if let Some(at) = end.get_untracked() {
                    let at = Offset::new(speed.x.mul_add(ON, at.x), speed.y.mul_add(ON, at.y));
                    own.set(DockEdge::nearest(at, canvas));
                }
                end.set(None);
            })
            .on_pan_cancel(move || {
                cancel.set(None);
            })
            .into()
    }

    fn bar(&self, local: &Rc<Local>, canvas: Size, context: &BuildContext<'_>) -> Widget {
        let theme = Theme::of(context);
        let upright = self.edge.get().is_upright();
        let line = if upright {
            Container::new().width(20.0).height(1.0)
        } else {
            Container::new().width(1.0).height(20.0)
        };
        let line = SizedBox::new()
            .width(if upright { BUTTON } else { LINE })
            .height(if upright { LINE } else { BUTTON })
            .child(Center::new(line.color(theme.border)));
        let mut parts = vec![self.grip(local, canvas), line.into()];
        parts.extend((0..self.slots.len()).map(|slot| self.slot(slot, local, context)));
        let parts: Widget = if upright {
            Column::new(parts).main_axis_size(MainAxisSize::Min).into()
        } else {
            Row::new(parts).main_axis_size(MainAxisSize::Min).into()
        };
        let size = self.size(self.edge.get());
        let bar = Container::new()
            .width(size.width)
            .height(size.height)
            .alignment(Alignment::CENTER)
            .decoration(
                theme
                    .popover_decoration()
                    .border_radius(BorderRadius::circular(RADIUS + PADDING)),
            )
            .child(parts);
        let text = Directionality::maybe_of(context).unwrap_or(TextDirection::Ltr);
        let (value, state) = (self.clone(), local.clone());
        let bar = Focus::new(bar)
            .can_request_focus(false)
            .skip_traversal(true)
            .include_semantics(false)
            .on_key_event(move |_, event| {
                if event.state.is_down() && value.move_along(&state, event.code, text) {
                    KeyEventResult::Handled
                } else {
                    KeyEventResult::Ignored
                }
            });
        Semantics::new(bar)
            .role(SemanticRole::Group)
            .label(self.label.clone())
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }

    fn stage(&self, local: &Rc<Local>, canvas: Size, context: &BuildContext<'_>) -> Widget {
        let edge = self.edge.get();
        let size = self.size(edge);
        let dragged = local.dragged.get();
        let goal = dragged.unwrap_or_else(|| edge.rest(canvas, size));
        // It never leaves the canvas.
        let inside = |at: f32, half: f32, all: f32| at.min(all - half).max(half);
        let left = inside(goal.x, size.width / 2.0, canvas.width) - size.width / 2.0;
        let top = inside(goal.y, size.height / 2.0, canvas.height) - size.height / 2.0;
        let time = Duration::from_millis(if dragged.is_some() { 0 } else { 260 });
        let bar = self.bar(local, canvas, context);
        let own = self.canvas.clone();
        glide(left, left, time, move |left: f32| {
            let (bar, own) = (bar.clone(), own.clone());
            glide(top, top, time, move |top: f32| {
                let bar = Positioned::new(bar.clone()).left(left).top(top);
                Stack::new([Positioned::fill(own.clone()), bar]).into()
            })
        })
    }

    fn build(&self, local: &Rc<Local>) -> Widget {
        let (value, state) = (self.clone(), local.clone());
        let stage = LayoutBuilder::new(move |context, constraints| {
            let canvas = Size::new(constraints.max_width(), constraints.max_height());
            value.stage(&state, canvas, context)
        });
        let (value, node) = (self.clone(), local.canvas.clone());
        let stage = Focus::new(stage)
            .node(local.canvas.clone())
            .on_key_event(move |_, event| {
                if value.press(&event) {
                    KeyEventResult::Handled
                } else {
                    KeyEventResult::Ignored
                }
            });
        // A press on the canvas makes the keys work.
        Listener::new(stage)
            .on_pointer_down(move |_| {
                if !node.has_focus() {
                    node.request_focus();
                }
            })
            .into()
    }
}

const RADIUS: f32 = 10.0;

fn close(local: &Local, slot: usize) {
    if let Some(menu) = local.menus.get(slot) {
        menu.close();
    }
    if let Some(node) = local.nodes.get(slot + 1) {
        node.request_focus();
    }
}

/// A corner that says there is more behind it.
fn more(color: Color) -> Widget {
    drawing(Size::new(5.0, 5.0), color, |color, canvas, size| {
        let mut path = Path::builder();
        path.move_to(Offset::new(size.width, 0.0))
            .line_to(Offset::new(size.width, size.height))
            .line_to(Offset::new(0.0, size.height))
            .close();
        let path = Arc::new(path.build());
        canvas.draw_path(path, &Paint::new().color(*color), FillRule::NonZero);
    })
}

impl From<ToolDock> for Widget {
    fn from(value: ToolDock) -> Self {
        let slots = value.slots.len();
        let picked = value.picked.get_untracked();
        let at = value
            .slots
            .iter()
            .position(|tools| tools.iter().any(|tool| tool.name == picked));
        Self::with_mounted_value(
            move || {
                Rc::new(Local {
                    dragged: Signal::new(None),
                    last: RefCell::new(vec![0; slots]),
                    nodes: (0..=slots).map(|_| FocusNode::new()).collect(),
                    menus: (0..slots).map(|_| MenuController::new()).collect(),
                    stop: Signal::new(at.map_or(0, |at| at + 1)),
                    canvas: FocusNode::new(),
                })
            },
            move |local, _| value.build(local),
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
