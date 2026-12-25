# Hint

Something that floats by a control while it is hovered or focused: what tooltips and hover cards share.

```sh
cargo incular add hint
```

- Works with incular 0.1.6
- Also adds: popup, theme

## ui/hint.rs

```rust
//! Something that floats by a control while it is hovered or focused: what
//! tooltips and hover cards share.

use super::{
    popup::{PopupAlign, place},
    theme::Theme,
};
use incular::{
    prelude::*,
    widgets::{BuildContext, RawTooltip, RawTooltipController, TooltipPositionContext},
};
use std::{cell::Cell, rc::Rc, time::Duration};

type Draw = Rc<dyn Fn(&BuildContext<'_>) -> Widget>;

/// Shows what `draw` returns by `child`: after the pointer rests on it, when
/// it gets keyboard focus, or on a long press.
#[derive(Clone)]
pub struct Hint {
    message: String,
    child: Widget,
    draw: Draw,
    delay: Duration,
    interactive: bool,
}

/// The state one mounted hint keeps between builds.
struct Local {
    controller: RawTooltipController,
    /// Whether focus is about to arrive from a pointer press, which should
    /// not show the hint.
    pressed: Rc<Cell<bool>>,
}

impl Hint {
    /// `message` is what assistive technology reads with the control.
    #[must_use]
    pub fn new(
        message: impl Into<String>,
        child: impl Into<Widget>,
        draw: impl Fn(&BuildContext<'_>) -> Widget + 'static,
    ) -> Self {
        Self {
            message: message.into(),
            child: child.into(),
            draw: Rc::new(draw),
            delay: Duration::from_millis(400),
            interactive: false,
        }
    }

    /// How long the pointer rests before the hint shows.
    #[must_use]
    pub fn delay(mut self, delay: Duration) -> Self {
        self.delay = delay;
        self
    }

    /// Lets the pointer move onto the hint, which then stays.
    #[must_use]
    pub fn interactive(mut self, interactive: bool) -> Self {
        self.interactive = interactive;
        self
    }

    fn build(&self, local: &Local, context: &BuildContext<'_>) -> Widget {
        let theme = Theme::of(context);
        let pressed = local.pressed.clone();
        let anchor = Listener::new(self.child.clone()).on_pointer_down(move |_| pressed.set(true));

        let (controller, pressed) = (local.controller.clone(), local.pressed.clone());
        let anchor = Focus::new(anchor)
            .can_request_focus(false)
            .skip_traversal(true)
            .include_semantics(false)
            .on_focus_change(move |focused| {
                if !focused {
                    pressed.set(false);
                    controller.hide();
                } else if !pressed.get() {
                    controller.show();
                }
            });

        let draw = self.draw.clone();
        RawTooltip::with_builder(anchor, move || {
            let draw = draw.clone();
            theme.provide(Builder::new(move |context| draw(context)))
        })
        .ignore_pointer(!self.interactive)
        .exit_duration(Duration::from_millis(if self.interactive {
            200
        } else {
            100
        }))
        .controller(local.controller.clone())
        .semantics_tooltip(self.message.clone())
        .wait_duration(self.delay)
        .position_delegate(|context: TooltipPositionContext| {
            place(
                Rect::from_origin_size(context.target, context.target_size),
                context.tooltip_size,
                context.overlay_size,
                PopupAlign::Center,
            )
        })
        .into()
    }
}

impl From<Hint> for Widget {
    fn from(value: Hint) -> Self {
        Self::with_mounted_value_and_deactivate(
            || Local {
                controller: RawTooltipController::new(),
                pressed: Rc::default(),
            },
            move |local, context| value.build(local, context),
            |local| local.controller.hide(),
        )
    }
}
```
