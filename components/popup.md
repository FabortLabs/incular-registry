# Popup

Content that floats next to an anchor: what popovers, menus and selects share.

```sh
cargo incular add popup
```

- Works with incular 0.1.6
- Also adds: theme

## ui/popup.rs

```rust
//! Content that floats next to an anchor: what popovers, menus and selects
//! share.
//!
//! The content is measured, placed on the preferred side, flipped to the
//! other side when it does not fit there, and kept inside the window.

use super::theme::Theme;
use incular::{
    prelude::*,
    widgets::{BuildContext, HitTestBehavior, Listener, RawMenuAnchor},
};
use std::rc::Rc;

/// How floating content lines up with its anchor horizontally.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum PopupAlign {
    #[default]
    Start,
    Center,
    End,
}

/// The gap between the anchor and the content.
const GAP: f32 = 4.0;
/// The least distance between the content and the window's edges.
const MARGIN: f32 = 8.0;

/// Where floating content of `content` size goes in `overlay`.
///
/// It goes below `anchor` when it fits there or there is more room than
/// above.
#[must_use]
pub fn place(anchor: Rect, content: Size, overlay: Size, align: PopupAlign) -> Offset {
    let free = anchor.size.width - content.width;
    let x = anchor.origin.x
        + match align {
            PopupAlign::Start => 0.0,
            PopupAlign::Center => free / 2.0,
            PopupAlign::End => free,
        };
    let bottom = anchor.origin.y + anchor.size.height;
    let below = bottom + GAP;
    let fits_below = below + content.height <= overlay.height - MARGIN;
    let y = if fits_below || overlay.height - bottom >= anchor.origin.y {
        below
    } else {
        anchor.origin.y - GAP - content.height
    };
    Offset::new(
        keep_inside(x, content.width, overlay.width),
        keep_inside(y, content.height, overlay.height),
    )
}

fn keep_inside(start: f32, length: f32, available: f32) -> f32 {
    start.min(available - MARGIN - length).max(MARGIN)
}

/// The most room floating content can have on either side of `anchor`.
fn available(anchor: Rect, overlay: Size) -> Size {
    let above = anchor.origin.y;
    let below = overlay.height - anchor.origin.y - anchor.size.height;
    Size::new(
        2.0f32.mul_add(-MARGIN, overlay.width).max(0.0),
        (above.max(below) - GAP - MARGIN).max(0.0),
    )
}

struct Placement {
    anchor: Rect,
    overlay: Size,
    align: PopupAlign,
    width: PopupWidth,
}

impl SingleChildLayoutDelegate for Placement {
    fn get_size(&self, _: Constraints) -> Size {
        self.overlay
    }

    fn get_constraints_for_child(&self, _: Constraints) -> Constraints {
        let most = available(self.anchor, self.overlay);
        let anchor = self.anchor.size.width.min(most.width);
        let (least, widest) = match self.width {
            PopupWidth::Content => (0.0, most.width),
            PopupWidth::AtLeastAnchor => (anchor, most.width),
            PopupWidth::Anchor => (anchor, anchor),
        };
        Constraints::new(least, widest, 0.0, most.height)
    }

    fn get_position_for_child(&self, _: Size, content: Size) -> Offset {
        place(self.anchor, content, self.overlay, self.align)
    }

    fn should_relayout(&self, old: &Self) -> bool {
        self.anchor != old.anchor
            || self.overlay != old.overlay
            || self.align != old.align
            || self.width != old.width
    }
}

/// How wide floating content is.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum PopupWidth {
    #[default]
    Content,
    /// As wide as its content, but no narrower than the anchor.
    AtLeastAnchor,
    /// As wide as the anchor.
    Anchor,
}

/// An anchor with floating content that `controller` opens and closes. A
/// click elsewhere closes it.
pub struct Popup {
    controller: MenuController,
    anchor: Widget,
    content: Rc<dyn Fn(&BuildContext<'_>) -> Widget>,
    align: PopupAlign,
    width: PopupWidth,
    on_close: Option<Rc<dyn Fn()>>,
    on_open: Option<Rc<dyn Fn()>>,
}

impl Popup {
    #[must_use]
    pub fn new(
        controller: MenuController,
        anchor: impl Into<Widget>,
        content: impl Fn(&BuildContext<'_>) -> Widget + 'static,
    ) -> Self {
        Self {
            controller,
            anchor: anchor.into(),
            content: Rc::new(content),
            align: PopupAlign::default(),
            width: PopupWidth::default(),
            on_close: None,
            on_open: None,
        }
    }

    #[must_use]
    pub fn align(mut self, align: PopupAlign) -> Self {
        self.align = align;
        self
    }

    #[must_use]
    pub fn width(mut self, width: PopupWidth) -> Self {
        self.width = width;
        self
    }

    #[must_use]
    pub fn on_open(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_open = Some(Rc::new(callback));
        self
    }

    /// Called however the content closes, a click outside included.
    #[must_use]
    pub fn on_close(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_close = Some(Rc::new(callback));
        self
    }

    /// Builds the popup; `context` carries the theme into the content.
    #[must_use]
    pub fn build(self, context: &BuildContext<'_>) -> Widget {
        let theme = Theme::of(context);
        let Self {
            controller,
            anchor,
            content,
            align,
            width,
            on_close,
            on_open,
        } = self;
        let close = controller.clone();
        let mut popup = RawMenuAnchor::new(controller, move |_, info| {
            // Opened at a position, the content goes there instead.
            let anchor = info.position.map_or(info.anchor_rect, |position| {
                let origin = Offset::new(
                    info.anchor_rect.origin.x + position.x,
                    info.anchor_rect.origin.y + position.y,
                );
                Rect::from_origin_size(origin, Size::new(0.0, 0.0))
            });
            let content = content.clone();
            let dismiss = close.clone();
            // Covers the window, so a click outside closes the popup and
            // does nothing else.
            let barrier = Listener::new(SizedBox::expand())
                .behavior(HitTestBehavior::Opaque)
                .on_pointer_down(move |_| dismiss.close());
            theme.provide(Stack::new([
                Widget::from(barrier),
                CustomSingleChildLayout::new(
                    Placement {
                        anchor,
                        overlay: info.overlay_size,
                        align,
                        width,
                    },
                    Listener::new(Builder::new(move |context| content(context)))
                        .behavior(HitTestBehavior::Opaque),
                )
                .into(),
            ]))
        })
        .child(anchor);
        if let Some(on_open) = on_open {
            popup = popup.on_open(move || on_open());
        }
        if let Some(on_close) = on_close {
            popup = popup.on_close(move || on_close());
        }
        popup.into()
    }
}
```
