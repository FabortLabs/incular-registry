//! A short hint shown while a control is hovered or focused.

use super::{
    popup::{PopupAlign, place},
    theme::Theme,
};
use incular::{
    prelude::*,
    widgets::{BuildContext, RawTooltip, RawTooltipController, TooltipPositionContext},
};
use std::{cell::Cell, rc::Rc, time::Duration};

/// Wraps a control in a hint.
///
/// The hint shows after the pointer rests on the control, when the control
/// gets keyboard focus, or on a long press. It repeats or adds to what is on
/// screen, so never put something there that is needed to use the app.
#[derive(Clone)]
pub struct Tooltip {
    message: String,
    child: Widget,
    delay: Duration,
}

/// The state one mounted tooltip keeps between builds.
struct Local {
    controller: RawTooltipController,
    /// Whether focus is about to arrive from a pointer press, which should
    /// not show the hint.
    pressed: Rc<Cell<bool>>,
}

impl Tooltip {
    #[must_use]
    pub fn new(message: impl Into<String>, child: impl Into<Widget>) -> Self {
        Self {
            message: message.into(),
            child: child.into(),
            delay: Duration::from_millis(400),
        }
    }

    /// How long the pointer rests before the hint shows.
    #[must_use]
    pub fn delay(mut self, delay: Duration) -> Self {
        self.delay = delay;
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

        let message = self.message.clone();
        RawTooltip::with_builder(anchor, move || {
            Container::new()
                .constraints(Constraints::new(0.0, 280.0, 0.0, f32::INFINITY))
                .padding(EdgeInsets::symmetric(10.0, 6.0))
                .decoration(
                    BoxDecoration::new()
                        .color(theme.primary)
                        .border_radius(BorderRadius::circular(theme.radius - 2.0)),
                )
                .child(Text::new(message.clone()).style(Theme::small(theme.primary_foreground)))
                .into()
        })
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

impl From<Tooltip> for Widget {
    fn from(value: Tooltip) -> Self {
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
