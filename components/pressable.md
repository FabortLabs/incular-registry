# Pressable

The behaviour shared by everything that can be pressed: hover, press and focus tracking, Enter and Space, the pointer cursor, the focus ring and the accessible name, role and state.

```sh
cargo incular add pressable
```

- Works with incular 0.1.6
- Also adds: theme

## ui/pressable.rs

```rust
//! The behaviour shared by everything that can be pressed: hover, press and
//! focus tracking, Enter and Space, the pointer cursor, the focus ring and
//! the accessible name, role and state.
//!
//! Build your own controls on it by drawing the [`Interaction`] it reports.

use super::theme::Theme;
use incular::{
    config::{Clip, StackFit},
    gestures::KeyEventResult,
    prelude::*,
    widgets::{BuildContext, ExcludeSemantics, HitTestBehavior, MouseRegion},
};
use std::rc::Rc;

/// What is happening to a [`Pressable`] right now.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Interaction {
    pub hovered: bool,
    pub pressed: bool,
    /// Focused by keyboard. A click focuses without showing the ring.
    pub focus_visible: bool,
    pub enabled: bool,
}

type Draw = Rc<dyn Fn(&Theme, Interaction) -> Widget>;
type KeyHandler = Rc<dyn Fn(&KeyboardEvent) -> bool>;

/// An unstyled, accessible button.
#[derive(Clone)]
pub struct Pressable {
    label: String,
    enabled: bool,
    radius: Option<f32>,
    focus: Option<FocusNode>,
    skip_traversal: bool,
    on_press: Option<Rc<dyn Fn()>>,
    on_key: Option<KeyHandler>,
    describe: Rc<dyn Fn(Semantics) -> Semantics>,
    draw: Draw,
}

/// The state one mounted pressable keeps between builds.
struct Local {
    focus: FocusNode,
    hovered: Signal<bool>,
    pressed: Signal<bool>,
    focused: Signal<bool>,
    /// Whether the last input here was a pointer, which hides the ring.
    by_pointer: Signal<bool>,
}

impl Local {
    fn new() -> Self {
        Self {
            focus: FocusNode::new(),
            hovered: Signal::new(false),
            pressed: Signal::new(false),
            focused: Signal::new(false),
            by_pointer: Signal::new(false),
        }
    }
}

impl Pressable {
    /// `label` is the accessible name; `draw` returns what is shown.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        draw: impl Fn(&Theme, Interaction) -> Widget + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            enabled: true,
            radius: None,
            focus: None,
            skip_traversal: false,
            on_press: None,
            on_key: None,
            describe: Rc::new(|semantics| semantics.role(SemanticRole::Button)),
            draw: Rc::new(draw),
        }
    }

    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// The corner radius of the focus ring. Defaults to the theme's.
    #[must_use]
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }

    /// Uses `node`, so the caller can move focus here.
    #[must_use]
    pub fn focus_node(mut self, node: FocusNode) -> Self {
        self.focus = Some(node);
        self
    }

    /// Leaves this control out of Tab order; it can still be focused.
    #[must_use]
    pub fn skip_traversal(mut self, skip: bool) -> Self {
        self.skip_traversal = skip;
        self
    }

    /// Called on a click or tap, and on Enter or Space while focused.
    #[must_use]
    pub fn on_press(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_press = Some(Rc::new(callback));
        self
    }

    /// Sees key presses before Enter and Space do; returns whether it used
    /// the key.
    #[must_use]
    pub fn on_key(mut self, handler: impl Fn(&KeyboardEvent) -> bool + 'static) -> Self {
        self.on_key = Some(Rc::new(handler));
        self
    }

    /// Adjusts what assistive technology reports, on top of earlier calls.
    /// The role starts as a button.
    #[must_use]
    pub fn semantics(mut self, describe: impl Fn(Semantics) -> Semantics + 'static) -> Self {
        let earlier = self.describe;
        self.describe = Rc::new(move |semantics| describe(earlier(semantics)));
        self
    }

    fn build(&self, local: &Local, context: &BuildContext<'_>) -> Widget {
        let theme = Theme::of(context);
        let interaction = Interaction {
            hovered: self.enabled && local.hovered.get(),
            pressed: self.enabled && local.pressed.get(),
            focus_visible: self.enabled && local.focused.get() && !local.by_pointer.get(),
            enabled: self.enabled,
        };
        let visual = focus_ring(
            &theme,
            self.radius.unwrap_or(theme.radius),
            interaction.focus_visible,
            ExcludeSemantics::new((self.draw)(&theme, interaction)),
        );
        let node = self.focus.clone().unwrap_or_else(|| local.focus.clone());

        let mut gesture = GestureDetector::new(visual)
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true);
        if self.enabled {
            let (down, up, cancel) = (
                local.pressed.clone(),
                local.pressed.clone(),
                local.pressed.clone(),
            );
            let (by_pointer, focus) = (local.by_pointer.clone(), node.clone());
            gesture = gesture
                .on_tap_down(move |_| {
                    down.set(true);
                    by_pointer.set(true);
                    focus.request_focus();
                })
                .on_tap_up(move |_| {
                    up.set(false);
                })
                .on_tap_cancel(move || {
                    cancel.set(false);
                });
            if let Some(on_press) = self.on_press.clone() {
                gesture = gesture.on_tap(move || on_press());
            }
        }

        let (enter, exit) = (local.hovered.clone(), local.hovered.clone());
        let region = MouseRegion::new(gesture)
            .cursor(if self.enabled {
                MouseCursor::Click
            } else {
                MouseCursor::Basic
            })
            .on_enter(move |_| {
                enter.set(true);
            })
            .on_exit(move |_| {
                exit.set(false);
            });

        let (focused, by_pointer) = (local.focused.clone(), local.by_pointer.clone());
        let key_by_pointer = local.by_pointer.clone();
        let (on_key, on_press) = (self.on_key.clone(), self.on_press.clone());
        let enabled = self.enabled;
        let focus = Focus::new(region)
            .node(node)
            .can_request_focus(self.enabled)
            .skip_traversal(self.skip_traversal)
            .include_semantics(false)
            .on_focus_change(move |has_focus| {
                focused.set(has_focus);
                if !has_focus {
                    by_pointer.set(false);
                }
            })
            .on_key_event(move |_, event| {
                if !enabled || !event.state.is_down() || event.is_composing {
                    return KeyEventResult::Ignored;
                }
                key_by_pointer.set(false);
                if on_key.as_ref().is_some_and(|on_key| on_key(&event)) {
                    return KeyEventResult::Handled;
                }
                let activates = matches!(event.code, Code::Enter | Code::NumpadEnter | Code::Space);
                match &on_press {
                    Some(on_press) if activates => {
                        // Holding the key must not press again and again.
                        if !event.repeat {
                            on_press();
                        }
                        KeyEventResult::Handled
                    }
                    _ => KeyEventResult::Ignored,
                }
            });

        let mut semantics = (self.describe)(Semantics::new(focus))
            .label(self.label.clone())
            .enabled(self.enabled)
            .focusable(self.enabled)
            .focused(local.focused.get());
        if self.enabled
            && let Some(on_press) = self.on_press.clone()
        {
            semantics = semantics.on_tap(move || on_press());
        }
        semantics.into()
    }
}

impl From<Pressable> for Widget {
    fn from(value: Pressable) -> Self {
        Self::with_mounted_value_and_deactivate(
            Local::new,
            move |local, context| value.build(local, context),
            |local| {
                local.hovered.set(false);
                local.pressed.set(false);
            },
        )
    }
}

/// Draws the keyboard focus ring around `child`, without moving anything.
#[must_use]
pub fn focus_ring(theme: &Theme, radius: f32, visible: bool, child: impl Into<Widget>) -> Widget {
    const GAP: f32 = 2.0;
    const WIDTH: f32 = 2.0;
    let mut children = vec![child.into()];
    if visible {
        let ring = Container::new().decoration(
            BoxDecoration::new()
                .border(Border::new(WIDTH, theme.ring))
                .border_radius(BorderRadius::circular(radius + GAP + WIDTH)),
        );
        let outset = -(GAP + WIDTH);
        children.push(
            Positioned::new(IgnorePointer::new(ring))
                .left(outset)
                .top(outset)
                .right(outset)
                .bottom(outset)
                .into(),
        );
    }
    Stack::new(children)
        .fit(StackFit::Passthrough)
        .clip_behavior(Clip::None)
        .into()
}
```
