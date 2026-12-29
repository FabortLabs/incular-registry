# Carousel

Slides shown one at a time.

```sh
cargo incular add carousel
```

- Works with incular 0.1.6
- Also adds: button, icon, pressable

## Usage

```rust
use crate::ui::{carousel::Carousel, theme::Theme};
use incular::{prelude::*, widgets::BuildContext};

fn slide(text: &'static str) -> impl Fn(&BuildContext<'_>) -> Widget {
    move |context| {
        let theme = Theme::of(context);
        Container::new()
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(theme.muted)
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(Text::new(text).style(Theme::title(theme.foreground)))
            .into()
    }
}

pub fn preview() -> Widget {
    let carousel = Carousel::new("Tour", Signal::new(0))
        .height(160.0)
        .slide(slide("Create a project"))
        .slide(slide("Invite your team"))
        .slide(slide("Ship it"));
    Container::new().width(320.0).child(carousel).into()
}
```

## Examples

### One big slide

As wide as its parent, and as high as you say.

```rust
use crate::ui::{carousel::Carousel, theme::Theme};
use incular::{prelude::*, widgets::BuildContext};

fn slide(text: &'static str) -> impl Fn(&BuildContext<'_>) -> Widget {
    move |context| {
        let theme = Theme::of(context);
        Container::new()
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(theme.muted)
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(Text::new(text).style(Theme::title(theme.foreground)))
            .into()
    }
}

pub fn high() -> Widget {
    Carousel::new("Highlights", Signal::new(0))
        .height(220.0)
        .slide(slide("Mountains"))
        .slide(slide("Forests"))
        .into()
}
```

## ui/carousel.rs

```rust
//! Slides shown one at a time.

use super::{
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    pressable::Pressable,
};
use incular::{
    gestures::KeyEventResult,
    prelude::*,
    widgets::{BuildContext, ClipRect},
};
use std::rc::Rc;

type Slide = Rc<dyn Fn(&BuildContext<'_>) -> Widget>;

/// Slides with buttons to go back and on, and a dot for each slide. The
/// current slide is a signal you own.
///
/// Left and Right move too while focus is inside. Only the current slide is
/// built, so nothing in the others can be focused or read.
#[derive(Clone)]
pub struct Carousel {
    label: String,
    current: Signal<usize>,
    slides: Rc<[Slide]>,
    height: f32,
    on_change: Option<Rc<dyn Fn(usize)>>,
}

impl Carousel {
    /// `label` is the accessible name.
    #[must_use]
    pub fn new(label: impl Into<String>, current: Signal<usize>) -> Self {
        Self {
            label: label.into(),
            current,
            slides: Rc::default(),
            height: 200.0,
            on_change: None,
        }
    }

    /// Adds a slide after the others.
    #[must_use]
    pub fn slide(mut self, build: impl Fn(&BuildContext<'_>) -> Widget + 'static) -> Self {
        let slide: Slide = Rc::new(build);
        self.slides = self.slides.iter().cloned().chain([slide]).collect();
        self
    }

    /// The height of the slides. Defaults to 200.
    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Called with the new slide after the user changes it.
    #[must_use]
    pub fn on_change(mut self, callback: impl Fn(usize) + 'static) -> Self {
        self.on_change = Some(Rc::new(callback));
        self
    }

    fn position(&self, current: usize) -> usize {
        current.min(self.slides.len().saturating_sub(1))
    }

    /// Goes one slide on or back, and stops at the ends.
    fn go(&self, forward: bool) {
        let current = self.position(self.current.get_untracked());
        let next = if forward {
            self.position(current + 1)
        } else {
            current.saturating_sub(1)
        };
        self.show(next);
    }

    fn show(&self, slide: usize) {
        if self.current.get_untracked() != slide {
            self.current.set(slide);
            if let Some(on_change) = &self.on_change {
                on_change(slide);
            }
        }
    }

    fn arrow(&self, forward: bool, rtl: bool, enabled: bool) -> Widget {
        let carousel = self.clone();
        let label = if forward {
            "Next slide"
        } else {
            "Previous slide"
        };
        Button::icon(label, move |color| {
            let chevron = icon(Glyph::ChevronRight, 16.0, color);
            if forward == rtl {
                Transform::new(AffineTransform::scale_non_uniform(-1.0, 1.0), chevron)
                    .alignment(Alignment::CENTER)
                    .into()
            } else {
                chevron
            }
        })
        .variant(ButtonVariant::Outline)
        .enabled(enabled)
        .on_press(move || carousel.go(forward))
        .into()
    }

    fn dot(&self, index: usize, current: usize) -> Widget {
        let carousel = self.clone();
        let selected = index == current;
        Pressable::new(format!("Slide {}", index + 1), move |theme, state| {
            let color = match (selected, state.hovered) {
                (true, _) => theme.primary,
                (false, true) => theme.muted_foreground,
                (false, false) => theme.input,
            };
            Container::new()
                .width(24.0)
                .height(24.0)
                .alignment(Alignment::CENTER)
                .child(icon(Glyph::Dot, 8.0, color))
                .into()
        })
        .radius(12.0)
        .semantics(move |semantics| semantics.selected(selected))
        .on_press(move || carousel.show(index))
        .into()
    }

    fn build(&self, context: &BuildContext<'_>) -> Widget {
        let rtl = Directionality::maybe_of(context) == Some(TextDirection::Rtl);
        let count = self.slides.len();
        let current = self.position(self.current.get());
        let slide = self.slides.get(current).map(|slide| slide(context));
        let slide = Semantics::new(Container::new().height(self.height).child(ClipRect::new(
            slide.unwrap_or_else(|| SizedBox::shrink().into()),
        )))
        .role(SemanticRole::Group)
        .label(format!("Slide {} of {count}", current + 1))
        .live_region(true)
        .container(true)
        .explicit_child_nodes(true);
        let dots = Row::new((0..count).map(|index| self.dot(index, current)))
            .main_axis_size(MainAxisSize::Min);
        let controls = Row::new([
            self.arrow(false, rtl, current > 0),
            dots.into(),
            self.arrow(true, rtl, current + 1 < count),
        ])
        .main_axis_alignment(MainAxisAlignment::SpaceBetween);
        let column = Column::new([Widget::from(slide), controls.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(12.0);
        let carousel = self.clone();
        let keys = Focus::new(column)
            .can_request_focus(false)
            .skip_traversal(true)
            .include_semantics(false)
            .on_key_event(move |_, event| {
                let forward = match event.code {
                    Code::ArrowRight => !rtl,
                    Code::ArrowLeft => rtl,
                    _ => return KeyEventResult::Ignored,
                };
                if !event.state.is_down() {
                    return KeyEventResult::Ignored;
                }
                carousel.go(forward);
                KeyEventResult::Handled
            });
        Semantics::new(keys)
            .role(SemanticRole::Region)
            .label(self.label.clone())
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }
}

impl From<Carousel> for Widget {
    fn from(value: Carousel) -> Self {
        Builder::new(move |context| value.build(context)).into()
    }
}
```
