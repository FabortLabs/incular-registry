# List popup

A list that drops down from a trigger: the behaviour menus and selects share.

```sh
cargo incular add list_popup
```

- Works with incular 0.1.6
- Also adds: popup, pressable, roving, theme

## ui/list_popup.rs

```rust
//! A list that drops down from a trigger: the behaviour menus and selects
//! share.
//!
//! Focus stays on the trigger while the list is open. Up, Down, Home, End
//! and typing a letter move the highlight, Enter and Space choose, Escape
//! and Tab close.

use super::{
    popup::{Popup, PopupAlign, PopupWidth},
    pressable::Pressable,
    roving::{Direction, step},
    theme::Theme,
};
use incular::{
    prelude::*,
    widgets::{BuildContext, ExcludeSemantics, HitTestBehavior, IntrinsicWidth, MouseRegion},
};
use std::{cell::RefCell, rc::Rc};

/// The space around the rows, inside the list's border.
const PADDING: f32 = 4.0;

/// One line of a [`ListPopup`].
#[derive(Clone)]
pub enum ListRow {
    Item(ListItem),
    /// Something that cannot be chosen, such as a separator or heading.
    Fixed {
        height: f32,
        draw: Rc<dyn Fn(&Theme) -> Widget>,
    },
}

type DrawItem = Rc<dyn Fn(&Theme, bool) -> Widget>;

/// A row that can be chosen.
#[derive(Clone)]
pub struct ListItem {
    pub label: String,
    pub enabled: bool,
    /// Draws the row's content; the flag is whether it is highlighted.
    pub draw: DrawItem,
    /// Sets the row's role and state for assistive technology.
    pub describe: Rc<dyn Fn(Semantics) -> Semantics>,
    pub on_choose: Rc<dyn Fn()>,
}

impl ListItem {
    pub const HEIGHT: f32 = 32.0;
}

impl ListRow {
    const fn height(&self) -> f32 {
        match self {
            Self::Item(_) => ListItem::HEIGHT,
            Self::Fixed { height, .. } => *height,
        }
    }

    const fn choosable(&self) -> Option<&ListItem> {
        match self {
            Self::Item(item) if item.enabled => Some(item),
            Self::Item(_) | Self::Fixed { .. } => None,
        }
    }
}

/// Rows that open next to an anchor, and what the keyboard does in them.
///
/// [`ListPopup`] adds a trigger; other controls can call [`Self::open`],
/// [`Self::on_open_key`] and [`Self::attach`] with a [`ListState`].
#[derive(Clone)]
pub struct List {
    rows: Rc<[ListRow]>,
    selected: Option<usize>,
    align: PopupAlign,
    match_width: bool,
    role: SemanticRole,
}

/// The state one mounted list keeps between builds.
#[derive(Clone)]
pub struct ListState {
    pub controller: MenuController,
    /// Has focus while the list is open.
    pub focus: FocusNode,
    /// Follows whether the list is open.
    pub open: Signal<bool>,
    highlighted: Signal<Option<usize>>,
    /// Replaced on each opening, to start at the highlighted row.
    scroll: Rc<RefCell<ScrollController>>,
}

impl Default for ListState {
    fn default() -> Self {
        Self {
            controller: MenuController::new(),
            focus: FocusNode::new(),
            open: Signal::new(false),
            highlighted: Signal::new(None),
            scroll: Rc::default(),
        }
    }
}

impl List {
    #[must_use]
    pub fn new(rows: impl IntoIterator<Item = ListRow>) -> Self {
        Self {
            rows: rows.into_iter().collect(),
            selected: None,
            align: PopupAlign::default(),
            match_width: false,
            role: SemanticRole::Menu,
        }
    }

    fn highlight(&self, local: &ListState, row: Option<usize>) {
        local.highlighted.set(row);
        let Some(row) = row else { return };
        reveal(
            &local.scroll.borrow(),
            self.top(row),
            self.rows[row].height(),
        );
    }

    /// Where `row` starts in the scrolled content.
    fn top(&self, row: usize) -> f32 {
        PADDING + self.rows[..row].iter().map(ListRow::height).sum::<f32>()
    }

    /// Opens under the anchor, or at `position` in it, with a row highlighted.
    pub fn open(&self, local: &ListState, highlight: Option<usize>, position: Option<Offset>) {
        // Two rows above the highlighted one stay visible, for context.
        let start = highlight.map_or(0.0, |row| self.top(row) - PADDING);
        let start = 2.0f32.mul_add(-ListItem::HEIGHT, start).max(0.0);
        *local.scroll.borrow_mut() = ScrollController::new().with_initial_scroll_offset(start);
        local.highlighted.set(highlight);
        local.focus.request_focus();
        local.controller.open(position);
    }

    fn choose(&self, local: &ListState, row: usize) {
        if let Some(item) = self.rows.get(row).and_then(ListRow::choosable) {
            local.controller.close();
            (item.on_choose)();
        }
    }

    fn step(&self, code: Code, current: Option<usize>) -> Option<usize> {
        let enabled: Vec<bool> = self
            .rows
            .iter()
            .map(|row| row.choosable().is_some())
            .collect();
        step(
            code,
            current,
            &enabled,
            Direction::Vertical,
            TextDirection::Ltr,
        )
    }

    /// The first row that can be chosen.
    #[must_use]
    pub fn first(&self) -> Option<usize> {
        self.step(Code::Home, None)
    }

    /// Handles a key on the trigger of a list that opens under it; returns
    /// whether it used the key.
    #[must_use]
    pub fn on_key(&self, local: &ListState, event: &KeyboardEvent) -> bool {
        if !local.controller.is_open() {
            return match event.code {
                Code::ArrowDown | Code::Enter | Code::NumpadEnter | Code::Space => {
                    let first = self.selected.or_else(|| self.first());
                    self.open(local, first, None);
                    true
                }
                Code::ArrowUp => {
                    let last = self.selected.or_else(|| self.step(Code::End, None));
                    self.open(local, last, None);
                    true
                }
                _ => false,
            };
        }
        self.on_open_key(local, event)
    }

    /// Handles a key while the list is open; returns whether it used the key.
    #[must_use]
    pub fn on_open_key(&self, local: &ListState, event: &KeyboardEvent) -> bool {
        let current = local.highlighted.get_untracked();
        match event.code {
            Code::Escape => local.controller.close(),
            Code::Tab => {
                // Close, and let the key move focus on as usual.
                local.controller.close();
                return false;
            }
            Code::Enter | Code::NumpadEnter | Code::Space => {
                if let Some(row) = current.filter(|_| !event.repeat) {
                    self.choose(local, row);
                }
            }
            code => {
                let next = self
                    .step(code, current)
                    .or_else(|| self.typeahead(event, current));
                match next {
                    Some(row) => self.highlight(local, Some(row)),
                    None => return false,
                }
            }
        }
        true
    }

    /// The next enabled item after `current` that starts with the typed
    /// character.
    fn typeahead(&self, event: &KeyboardEvent, current: Option<usize>) -> Option<usize> {
        let shortcut = Modifiers::CONTROL | Modifiers::ALT | Modifiers::META;
        if event.modifiers.intersects(shortcut) {
            return None;
        }
        let KeyboardKey::Character(typed) = &event.key else {
            return None;
        };
        let typed = typed.to_lowercase();
        let count = self.rows.len();
        let start = current.map_or(0, |current| current + 1);
        (0..count)
            .map(|offset| (start + offset) % count)
            .find(|&row| {
                self.rows[row]
                    .choosable()
                    .is_some_and(|item| item.label.to_lowercase().starts_with(&typed))
            })
    }

    /// Adds the trigger behaviour to `control` and attaches the list to it.
    #[must_use]
    pub fn trigger(
        &self,
        local: &ListState,
        control: Pressable,
        context: &BuildContext<'_>,
    ) -> Widget {
        let open = local.open.get();
        let (press, press_local) = (self.clone(), local.clone());
        let trigger = control
            .focus_node(local.focus.clone())
            .semantics(move |semantics| semantics.expanded(open))
            .on_press(move || {
                if press_local.controller.is_open() {
                    press_local.controller.close();
                } else {
                    press.open(&press_local, press.selected, None);
                }
            });
        self.attach(local, trigger, context)
    }

    /// `anchor` with the list, which opens next to it.
    #[must_use]
    pub fn attach(
        &self,
        local: &ListState,
        anchor: impl Into<Widget>,
        context: &BuildContext<'_>,
    ) -> Widget {
        let (list, list_local) = (self.clone(), local.clone());
        let (opened, closed) = (local.open.clone(), local.open.clone());
        Popup::new(local.controller.clone(), anchor, move |context| {
            list.list(&list_local, &Theme::of(context))
        })
        .align(self.align)
        .width(if self.match_width {
            PopupWidth::AtLeastAnchor
        } else {
            PopupWidth::Content
        })
        .on_open(move || {
            opened.set(true);
        })
        .on_close(move || {
            closed.set(false);
        })
        .build(context)
    }

    fn list(&self, local: &ListState, theme: &Theme) -> Widget {
        let highlighted = local.highlighted.get();
        let rows = self.rows.iter().enumerate().map(|(index, row)| match row {
            ListRow::Item(item) => self.item(local, theme, index, item, highlighted == Some(index)),
            ListRow::Fixed { height, draw } => {
                Container::new().height(*height).child(draw(theme)).into()
            }
        });
        let column = Column::new(rows)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        // A scroll view takes all the height it gets, so give it no more than
        // the rows need.
        let height = self.top(self.rows.len()) + PADDING;
        let fit = Constraints::new(0.0, f32::INFINITY, 0.0, height);
        Semantics::new(
            Container::new()
                .decoration(theme.popover_decoration())
                .child(
                    Container::new().constraints(fit).child(IntrinsicWidth::new(
                        SingleChildScrollView::new(column)
                            .controller(local.scroll.borrow().clone())
                            .padding(EdgeInsets::all(PADDING)),
                    )),
                ),
        )
        .role(self.role)
        .container(true)
        .explicit_child_nodes(true)
        .into()
    }

    fn item(
        &self,
        local: &ListState,
        theme: &Theme,
        index: usize,
        item: &ListItem,
        highlighted: bool,
    ) -> Widget {
        let fill = if highlighted {
            theme.accent
        } else {
            Color::TRANSPARENT
        };
        let row = Container::new()
            .height(ListItem::HEIGHT)
            .padding(EdgeInsets::symmetric(8.0, 0.0))
            .decoration(
                BoxDecoration::new()
                    .color(fill)
                    .border_radius(BorderRadius::circular(theme.radius - PADDING)),
            )
            .child((item.draw)(theme, highlighted));
        let mut content: Widget = ExcludeSemantics::new(row).into();
        if item.enabled {
            let hover = local.highlighted.clone();
            let (list, tapped) = (self.clone(), local.clone());
            content = MouseRegion::new(
                GestureDetector::new(content)
                    .behavior(HitTestBehavior::Opaque)
                    .exclude_from_semantics(true)
                    .on_tap(move || list.choose(&tapped, index)),
            )
            .cursor(MouseCursor::Click)
            .on_enter(move |_| {
                hover.set(Some(index));
            })
            .into();
        } else {
            content = Opacity::new(0.5, content).into();
        }
        let mut semantics = (item.describe)(Semantics::new(content))
            .label(item.label.clone())
            .enabled(item.enabled)
            .container(true);
        if item.enabled {
            let (list, chosen) = (self.clone(), local.clone());
            semantics = semantics.on_tap(move || list.choose(&chosen, index));
        }
        semantics.into()
    }
}

/// Scrolls just enough to show the span of `length` at `top`.
fn reveal(scroll: &ScrollController, top: f32, length: f32) {
    if !scroll.has_clients() {
        return;
    }
    let bottom = top + length + PADDING - scroll.viewport_extent();
    let offset = scroll.offset();
    let target = if top - PADDING < offset {
        top - PADDING
    } else if bottom > offset {
        bottom
    } else {
        return;
    };
    scroll.jump_to(target.clamp(scroll.min_offset(), scroll.max_offset()));
}

/// A trigger with a list of rows that opens under it.
#[derive(Clone)]
pub struct ListPopup {
    trigger: Rc<dyn Fn(bool) -> Pressable>,
    list: List,
}

impl ListPopup {
    /// `trigger` builds the control that opens the list, told whether the
    /// list is open.
    #[must_use]
    pub fn new(
        trigger: impl Fn(bool) -> Pressable + 'static,
        rows: impl IntoIterator<Item = ListRow>,
    ) -> Self {
        Self {
            trigger: Rc::new(trigger),
            list: List::new(rows),
        }
    }

    /// The row highlighted when the list opens.
    #[must_use]
    pub fn selected(mut self, row: Option<usize>) -> Self {
        self.list.selected = row;
        self
    }

    #[must_use]
    pub fn align(mut self, align: PopupAlign) -> Self {
        self.list.align = align;
        self
    }

    /// Makes the list at least as wide as the trigger.
    #[must_use]
    pub fn match_width(mut self, match_width: bool) -> Self {
        self.list.match_width = match_width;
        self
    }

    /// The role of the open list. Defaults to a menu.
    #[must_use]
    pub fn role(mut self, role: SemanticRole) -> Self {
        self.list.role = role;
        self
    }
}

impl From<ListPopup> for Widget {
    fn from(value: ListPopup) -> Self {
        Self::with_mounted_value_and_deactivate(
            ListState::default,
            move |local, context| {
                let (list, state) = (value.list.clone(), local.clone());
                let control = (value.trigger)(local.open.get())
                    .on_key(move |event| list.on_key(&state, event));
                value.list.trigger(local, control, context)
            },
            |local| local.controller.close(),
        )
    }
}
```
