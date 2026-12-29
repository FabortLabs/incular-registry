# Pagination

Buttons for moving through numbered pages.

```sh
cargo incular add pagination
```

- Works with incular 0.1.6
- Also adds: icon, pressable, theme

## Usage

```rust
use crate::ui::pagination::Pagination;
use incular::prelude::*;

pub fn preview() -> Widget {
    let page = Signal::new(5);
    Pagination::new("Search results pages", page, 12).into()
}
```

## Examples

### Few pages

They all fit, so none are left out.

```rust
use crate::ui::pagination::Pagination;
use incular::prelude::*;

pub fn few() -> Widget {
    Pagination::new("Pages", Signal::new(0), 3).into()
}
```

## ui/pagination.rs

```rust
//! Buttons for moving through numbered pages.

use super::{
    icon::{Glyph, icon},
    pressable::Pressable,
    theme::Theme,
};
use incular::{prelude::*, widgets::BuildContext};
use std::rc::Rc;

const SIZE: f32 = 36.0;
/// How many places [`window`] fills at most.
const PLACES: usize = 7;

/// Page buttons bound to a signal you own. Pages count from 1.
#[derive(Clone)]
pub struct Pagination {
    label: String,
    page: Signal<usize>,
    count: usize,
    on_change: Option<Rc<dyn Fn(usize)>>,
}

impl Pagination {
    /// `label` is the accessible name, such as "Search results pages".
    #[must_use]
    pub fn new(label: impl Into<String>, page: Signal<usize>, count: usize) -> Self {
        Self {
            label: label.into(),
            page,
            count,
            on_change: None,
        }
    }

    /// Called with the page the user goes to.
    #[must_use]
    pub fn on_change(mut self, callback: impl Fn(usize) + 'static) -> Self {
        self.on_change = Some(Rc::new(callback));
        self
    }

    fn go(&self, page: usize) -> impl Fn() + 'static {
        let (signal, on_change) = (self.page.clone(), self.on_change.clone());
        move || {
            if signal.get() != page {
                signal.set(page);
                if let Some(on_change) = &on_change {
                    on_change(page);
                }
            }
        }
    }

    fn arrow(&self, label: &str, glyph: Glyph, page: Option<usize>) -> Widget {
        let arrow = square(label, false, move |color| icon(glyph, 16.0, color));
        match page {
            Some(page) => arrow.on_press(self.go(page)),
            None => arrow.enabled(false),
        }
        .into()
    }

    fn build(&self, context: &BuildContext<'_>) -> Widget {
        let theme = Theme::of(context);
        let current = self.page.get();
        let (back, forward) = match Directionality::maybe_of(context).unwrap_or_default() {
            TextDirection::Ltr => (Glyph::ChevronLeft, Glyph::ChevronRight),
            TextDirection::Rtl => (Glyph::ChevronRight, Glyph::ChevronLeft),
        };
        let previous = current.checked_sub(1).filter(|page| *page >= 1);
        let next = Some(current + 1).filter(|page| *page <= self.count);

        let mut children = vec![self.arrow("Previous page", back, previous)];
        for place in window(current, self.count) {
            children.push(place.map_or_else(
                || {
                    Container::new()
                        .width(SIZE)
                        .height(SIZE)
                        .alignment(Alignment::CENTER)
                        .child(icon(Glyph::Ellipsis, 16.0, theme.muted_foreground))
                        .into()
                },
                |page| {
                    let button = square(&format!("Page {page}"), page == current, move |color| {
                        Text::new(page.to_string())
                            .style(Theme::label(color))
                            .max_lines(Some(1))
                            .into()
                    })
                    .on_press(self.go(page));
                    // Focus stays on the page when its place moves.
                    KeyedSubtree::new(ValueKey::new(page), button).into()
                },
            ));
        }
        children.push(self.arrow("Next page", forward, next));
        let row = Wrap::new(children).spacing(4.0).run_spacing(4.0);
        Semantics::new(row)
            .role(SemanticRole::Navigation)
            .label(self.label.clone())
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }
}

fn square(label: &str, selected: bool, content: impl Fn(Color) -> Widget + 'static) -> Pressable {
    Pressable::new(label, move |theme, state| {
        let border = if selected {
            theme.input
        } else {
            Color::TRANSPARENT
        };
        let fill = if state.hovered {
            theme.accent
        } else {
            Color::TRANSPARENT
        };
        let square = Container::new()
            .width(SIZE)
            .height(SIZE)
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(fill)
                    .border(Border::new(1.0, border))
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(content(theme.foreground));
        Opacity::new(if state.enabled { 1.0 } else { 0.5 }, square).into()
    })
    .semantics(move |semantics| semantics.selected(selected))
}

/// The pages to show around `current`, with `None` where pages are left out.
///
/// The first and last page always show. With more than seven pages the
/// result always has seven entries, so the buttons do not jump about.
#[must_use]
pub fn window(current: usize, count: usize) -> Vec<Option<usize>> {
    if count <= PLACES {
        return (1..=count).map(Some).collect();
    }
    // Pages in a row at either end: all but the gap and the far page.
    let run = PLACES - 2;
    if current < run {
        (1..=run).map(Some).chain([None, Some(count)]).collect()
    } else if current > count - run + 1 {
        [Some(1), None]
            .into_iter()
            .chain((count - run + 1..=count).map(Some))
            .collect()
    } else {
        [Some(1), None]
            .into_iter()
            .chain((current - 1..=current + 1).map(Some))
            .chain([None, Some(count)])
            .collect()
    }
}

impl From<Pagination> for Widget {
    fn from(value: Pagination) -> Self {
        Builder::new(move |context| value.build(context)).into()
    }
}
```
