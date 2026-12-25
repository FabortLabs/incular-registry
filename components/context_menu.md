# Context menu

A menu of actions for what is under the pointer.

```sh
cargo incular add context_menu
```

- Works with incular 0.1.6
- Also adds: list_popup, menu, pressable, theme

## Usage

```rust
use crate::ui::{
    context_menu::ContextMenu, menu::{MenuEntry, MenuItem},
    theme::Theme,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let area = Builder::new(|context| {
        let theme = Theme::of(context);
        Container::new()
            .width(280.0)
            .height(140.0)
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(Text::new("Right-click here").style(Theme::text(theme.muted_foreground)))
            .into()
    });
    ContextMenu::new(
        "Photo",
        area,
        [
            MenuItem::new("Open", || {}).into(),
            MenuItem::new("Copy", || {}).shortcut("Ctrl+C").into(),
            MenuEntry::Separator,
            MenuItem::new("Delete", || {}).destructive().into(),
        ],
    )
    .into()
}
```

## ui/context_menu.rs

```rust
//! A menu of actions for what is under the pointer.

use super::{
    list_popup::{List, ListRow, ListState},
    menu::MenuEntry,
    pressable::focus_ring,
    theme::Theme,
};
use incular::{
    gestures::KeyEventResult,
    prelude::*,
    widgets::{BuildContext, HitTestBehavior},
};

/// An area with a menu that a right click or a long press opens at the
/// pointer.
///
/// The area is a Tab stop, where Shift+F10 and the menu key open the menu
/// too.
#[derive(Clone)]
pub struct ContextMenu {
    label: String,
    child: Widget,
    list: List,
}

impl ContextMenu {
    /// `label` is the accessible name of the area.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        child: impl Into<Widget>,
        entries: impl IntoIterator<Item = impl Into<MenuEntry>>,
    ) -> Self {
        Self {
            label: label.into(),
            child: child.into(),
            list: List::new(entries.into_iter().map(|entry| ListRow::from(entry.into()))),
        }
    }

    fn build(
        &self,
        state: &ListState,
        focused: &Signal<bool>,
        context: &BuildContext<'_>,
    ) -> Widget {
        let theme = Theme::of(context);
        let focused_now = focused.get();
        let ring = focused_now && !state.open.get();
        let (click, click_state) = (self.list.clone(), state.clone());
        let (press, press_state) = (self.list.clone(), state.clone());
        let area = GestureDetector::new(focus_ring(&theme, theme.radius, ring, self.child.clone()))
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true)
            .on_secondary_tap_down(move |details| {
                click.open(&click_state, None, Some(details.local_position));
            })
            .on_long_press_start(move |details| {
                press.open(&press_state, None, Some(details.local_position));
            });

        let (key, key_state) = (self.list.clone(), state.clone());
        let focused = focused.clone();
        let own = state.focus.clone();
        let area = Focus::new(area)
            .node(state.focus.clone())
            .include_semantics(false)
            .on_focus_change(move |_| {
                focused.set(own.has_primary_focus());
            })
            .on_key_event(move |_, event| {
                if !event.state.is_down() || event.is_composing {
                    return KeyEventResult::Ignored;
                }
                let opens = event.code == Code::ContextMenu
                    || (event.code == Code::F10 && event.modifiers.contains(Modifiers::SHIFT));
                let used = if key_state.controller.is_open() {
                    key.on_open_key(&key_state, &event)
                } else {
                    if opens {
                        key.open(&key_state, key.first(), Some(Offset::new(0.0, 0.0)));
                    }
                    opens
                };
                if used {
                    KeyEventResult::Handled
                } else {
                    KeyEventResult::Ignored
                }
            });
        let (reader, reader_state) = (self.list.clone(), state.clone());
        let area = Semantics::new(area)
            .role(SemanticRole::Group)
            .label(self.label.clone())
            .container(true)
            .explicit_child_nodes(true)
            .focusable(true)
            .focused(focused_now)
            .expanded(state.open.get())
            .on_long_press(move || {
                reader.open(&reader_state, reader.first(), Some(Offset::new(0.0, 0.0)));
            });
        self.list.attach(state, area, context)
    }
}

impl From<ContextMenu> for Widget {
    fn from(value: ContextMenu) -> Self {
        Self::with_mounted_value_and_deactivate(
            || (ListState::default(), Signal::new(false)),
            move |(state, focused), context| value.build(state, focused, context),
            |(state, _)| state.controller.close(),
        )
    }
}
```
