//! Content that scrolls inside a fixed box, with a scrollbar in the theme's
//! colours.

use super::theme::Theme;
use incular::{
    controls::{ControlTheme, Scrollbar},
    prelude::*,
    widgets::BuildContext,
};

/// A box whose content scrolls when it does not fit.
///
/// The scrollbar shows while the content moves or the pointer is on it. Give
/// it a bounded height, or width when horizontal.
#[derive(Clone)]
pub struct ScrollArea {
    child: Widget,
    controller: Option<ScrollController>,
    axis: Axis,
    always_visible: bool,
}

impl ScrollArea {
    #[must_use]
    pub fn new(child: impl Into<Widget>) -> Self {
        Self {
            child: child.into(),
            controller: None,
            axis: Axis::Vertical,
            always_visible: false,
        }
    }

    /// Uses `controller`, to read or change how far the content is scrolled.
    #[must_use]
    pub fn controller(mut self, controller: ScrollController) -> Self {
        self.controller = Some(controller);
        self
    }

    /// Scrolls sideways instead of up and down.
    #[must_use]
    pub fn horizontal(mut self) -> Self {
        self.axis = Axis::Horizontal;
        self
    }

    /// Keeps the scrollbar in view.
    #[must_use]
    pub fn always_visible(mut self) -> Self {
        self.always_visible = true;
        self
    }

    fn build(&self, own: &ScrollController, context: &BuildContext<'_>) -> Widget {
        let theme = Theme::of(context);
        let controller = self.controller.clone().unwrap_or_else(|| own.clone());
        let mut style = Scrollbar::style_from_theme(&ControlTheme::default());
        style.width = 8.0;
        style.thumb_color = theme.muted_foreground;
        controller.set_scrollbar_style(style);
        controller.set_scrollbar_thumb_visibility(self.always_visible);
        SingleChildScrollView::new(self.child.clone())
            .scroll_direction(self.axis)
            .controller(controller)
            .into()
    }
}

impl From<ScrollArea> for Widget {
    fn from(value: ScrollArea) -> Self {
        Self::with_mounted_value_and_deactivate(
            ScrollController::new,
            move |own, context| value.build(own, context),
            |_| {},
        )
    }
}
