//! Widgets that follow the pointer.

use super::drawing::behind;
use incular::prelude::*;
use std::{cell::Cell, rc::Rc};

/// Rebuilds a widget with the place of the pointer over it, or `None` while
/// the pointer is elsewhere.
#[must_use]
pub fn following(build: impl Fn(Option<Offset>) -> Widget + 'static) -> Widget {
    Widget::with_mounted_value(
        || Signal::new(None),
        move |at, _| {
            let (enter, moved, exit) = (at.clone(), at.clone(), at.clone());
            MouseRegion::new(build(at.get()))
                .on_enter(move |event| {
                    enter.set(Some(event.local_position));
                })
                .on_hover(move |event| {
                    moved.set(Some(event.local_position));
                })
                .on_exit(move |_| {
                    exit.set(None);
                })
                .into()
        },
    )
}

/// Where the pointer is over a widget.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pointed {
    /// From the middle of the widget.
    pub from_middle: Offset,
    pub size: Size,
}

impl Pointed {
    /// From -1 at the left and top edges to 1 at the right and bottom ones.
    #[must_use]
    pub fn share(&self) -> Offset {
        let share = |away: f32, size: f32| (away * 2.0 / size.max(1.0)).clamp(-1.0, 1.0);
        Offset::new(
            share(self.from_middle.x, self.size.width),
            share(self.from_middle.y, self.size.height),
        )
    }
}

/// How large a widget was drawn.
#[derive(Clone)]
struct Measured(Rc<Cell<Size>>);

impl PartialEq for Measured {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

/// Like [`following`], for widgets that must know their middle.
#[must_use]
pub fn leaning(build: impl Fn(Option<Pointed>) -> Widget + 'static) -> Widget {
    let build = Rc::new(build);
    Widget::with_mounted_value(
        || Measured(Rc::new(Cell::new(Size::ZERO))),
        move |measured, _| {
            let (build, measured) = (build.clone(), measured.clone());
            following(move |at| {
                let size = measured.0.get();
                let pointed = at.map(|at| Pointed {
                    from_middle: Offset::new(at.x - size.width / 2.0, at.y - size.height / 2.0),
                    size,
                });
                behind(build(pointed), measured.clone(), |measured, _, size| {
                    measured.0.set(size);
                })
            })
        },
    )
}
