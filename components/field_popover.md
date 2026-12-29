# Field popover

A field that shows a value and opens a panel to change it: what date pickers, comboboxes and colour pickers share.

```sh
cargo incular add field_popover
```

- Works with incular 0.1.6
- Also adds: focus_panel, icon, popup, pressable, theme

## ui/field_popover.rs

```rust
//! A field that shows a value and opens a panel to change it: what date
//! pickers, comboboxes and colour pickers share.

use super::{
    focus_panel::focus_panel,
    icon::{Glyph, icon},
    popup::{Popup, PopupWidth},
    pressable::{Interaction, Pressable},
    theme::Theme,
};
use incular::{prelude::*, widgets::BuildContext};
use std::rc::Rc;

/// Closes the panel it belongs to.
#[derive(Clone)]
pub struct PanelHandle {
    controller: MenuController,
    trigger: FocusNode,
    panel: FocusScopeNode,
}

impl PanelHandle {
    /// Closes the panel and returns focus to the field.
    pub fn close(&self) {
        self.controller.close();
        self.trigger.request_focus();
    }
}

type Content = Rc<dyn Fn(&BuildContext<'_>, &PanelHandle) -> Widget>;

/// A button that looks like a field and opens a panel.
#[derive(Clone)]
pub struct FieldPopover {
    label: String,
    value: Option<String>,
    placeholder: String,
    enabled: bool,
    leading: Option<Widget>,
    width: PopupWidth,
    padding: f32,
    scrolled: Option<f32>,
    content: Content,
}

/// The state one mounted field keeps between builds.
struct Local {
    handle: PanelHandle,
    open: Signal<bool>,
}

impl FieldPopover {
    /// `label` is the accessible name. `content` builds the panel each time
    /// it opens.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        value: Option<String>,
        content: impl Fn(&BuildContext<'_>, &PanelHandle) -> Widget + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            value,
            placeholder: String::new(),
            enabled: true,
            leading: None,
            width: PopupWidth::default(),
            padding: 12.0,
            scrolled: None,
            content: Rc::new(content),
        }
    }

    /// Shown while there is no value.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// A picture before the value. It is not announced.
    #[must_use]
    pub fn leading(mut self, leading: impl Into<Widget>) -> Self {
        self.leading = Some(leading.into());
        self
    }

    /// How wide the panel is.
    #[must_use]
    pub fn width(mut self, width: PopupWidth) -> Self {
        self.width = width;
        self
    }

    /// The space around the panel's content.
    #[must_use]
    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = padding;
        self
    }

    /// Makes content that is `width` wide scroll when the window is too low
    /// for it.
    #[must_use]
    pub fn scrolled(mut self, width: f32) -> Self {
        self.scrolled = Some(width);
        self
    }

    fn draw(&self, theme: &Theme, state: Interaction) -> Widget {
        let (text, color) = self
            .value
            .as_ref()
            .map_or((&self.placeholder, theme.muted_foreground), |value| {
                (value, theme.foreground)
            });
        let mut children: Vec<Widget> = Vec::new();
        children.extend(self.leading.clone());
        children.push(
            Expanded::new(
                Text::new(text.clone())
                    .style(Theme::text(color))
                    .max_lines(Some(1))
                    .overflow(TextOverflow::Ellipsis),
            )
            .into(),
        );
        children.push(icon(Glyph::ChevronDown, 16.0, theme.muted_foreground));
        let field = Container::new()
            .height(36.0)
            .padding(EdgeInsets::symmetric(12.0, 0.0))
            .decoration(
                BoxDecoration::new()
                    .color(if state.hovered {
                        theme.accent
                    } else {
                        theme.background
                    })
                    .border(Border::new(1.0, theme.input))
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(Row::new(children).spacing(8.0));
        Opacity::new(if state.enabled { 1.0 } else { 0.5 }, field).into()
    }

    fn build(&self, local: &Local, context: &BuildContext<'_>) -> Widget {
        let open = local.open.get();
        let (drawn, controller) = (self.clone(), local.handle.controller.clone());
        let spoken = self
            .value
            .clone()
            .unwrap_or_else(|| self.placeholder.clone());
        let trigger = Pressable::new(self.label.clone(), move |theme, state| {
            drawn.draw(theme, state)
        })
        .enabled(self.enabled)
        .focus_node(local.handle.trigger.clone())
        .semantics(move |semantics| semantics.expanded(open).value(spoken.clone()))
        .on_press(move || {
            if controller.is_open() {
                controller.close();
            } else {
                controller.open(None);
            }
        });
        let (content, handle) = (self.content.clone(), local.handle.clone());
        let (padding, scrolled) = (self.padding, self.scrolled);
        let (opened, closed) = (local.open.clone(), local.open.clone());
        Popup::new(local.handle.controller.clone(), trigger, move |context| {
            let content = content(context, &handle);
            let content = match scrolled {
                Some(width) => SizedBox::new()
                    .width(2.0f32.mul_add(padding, width))
                    .child(
                        ListView::new([content])
                            .padding(EdgeInsets::all(padding))
                            .shrink_wrap(true),
                    )
                    .into(),
                None => Widget::from(Padding::new(EdgeInsets::all(padding), content)),
            };
            let panel = Container::new()
                .decoration(Theme::of(context).popover_decoration())
                .child(content);
            let escape = handle.clone();
            focus_panel(handle.panel.clone(), panel, move || {
                escape.close();
                true
            })
        })
        .width(self.width)
        .on_open(move || {
            opened.set(true);
        })
        .on_close(move || {
            closed.set(false);
        })
        .build(context)
    }
}

impl From<FieldPopover> for Widget {
    fn from(value: FieldPopover) -> Self {
        Self::with_mounted_value_and_deactivate(
            || Local {
                handle: PanelHandle {
                    controller: MenuController::new(),
                    trigger: FocusNode::new(),
                    panel: FocusScopeNode::new(),
                },
                open: Signal::new(false),
            },
            move |local, context| value.build(local, context),
            |local| local.handle.controller.close(),
        )
    }
}
```
