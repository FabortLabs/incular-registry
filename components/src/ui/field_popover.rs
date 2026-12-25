//! A field that shows a value and opens a panel to change it: what date
//! pickers, comboboxes and colour pickers share.

use super::{
    focus_panel::focus_panel,
    icon::{Glyph, icon},
    popup::Popup,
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
    match_width: bool,
    padding: f32,
    scrolls: bool,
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
            match_width: false,
            padding: 12.0,
            scrolls: true,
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

    /// Makes the panel at least as wide as the field.
    #[must_use]
    pub fn match_width(mut self, match_width: bool) -> Self {
        self.match_width = match_width;
        self
    }

    /// The space around the panel's content.
    #[must_use]
    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = padding;
        self
    }

    /// Whether the panel scrolls when the window has no room for all of it,
    /// which is the default. Turn it off for content that scrolls itself.
    #[must_use]
    pub fn scrolls(mut self, scrolls: bool) -> Self {
        self.scrolls = scrolls;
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
        let (padding, scrolls) = (self.padding, self.scrolls);
        let (opened, closed) = (local.open.clone(), local.open.clone());
        Popup::new(local.handle.controller.clone(), trigger, move |context| {
            let content = Padding::new(EdgeInsets::all(padding), content(context, &handle));
            let content: Widget = if scrolls {
                SingleChildScrollView::new(content).into()
            } else {
                content.into()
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
        .match_width(self.match_width)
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
