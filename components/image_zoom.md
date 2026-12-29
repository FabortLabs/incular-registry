# Image zoom

A picture that opens large over the page.

```sh
cargo incular add image_zoom
```

- Works with incular 0.1.6
- Also adds: button, icon, modal, pressable

## Usage

```rust
use crate::ui::{image_zoom::ImageZoom, theme::hex};
use incular::prelude::*;

/// Stands in for a photo: the app uses `Image::asset` or `Image::network`.
fn hills() -> Widget {
    let band = |color, flex| Expanded::new(Container::new().color(hex(color))).flex(flex);
    Column::new([
        band(0x7d_d3_fc, 4),
        band(0x4a_de_80, 2),
        band(0x16_65_34, 1),
    ])
    .cross_axis_alignment(CrossAxisAlignment::Stretch)
    .into()
}

pub fn preview() -> Widget {
    let thumbnail = Container::new().width(240.0).height(160.0).child(hills());
    ImageZoom::new("green hills", 1.5, thumbnail, |_| hills()).into()
}
```

## ui/image_zoom.rs

```rust
//! A picture that opens large over the page.

use super::{
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    modal::Modal,
    pressable::Pressable,
};
use incular::{
    prelude::*,
    widgets::{BuildContext, ClipRRect},
};
use std::rc::Rc;

/// A thumbnail that shows its picture in the whole window when pressed.
/// Escape, a click outside and its close button close it.
#[derive(Clone)]
pub struct ImageZoom {
    label: String,
    thumbnail: Widget,
    full: Rc<dyn Fn(&BuildContext<'_>) -> Widget>,
    aspect_ratio: f32,
}

impl ImageZoom {
    /// `label` describes the picture. `full` builds the large picture when it
    /// opens, in the largest box of `aspect_ratio` (width over height) that
    /// fits the window.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        aspect_ratio: f32,
        thumbnail: impl Into<Widget>,
        full: impl Fn(&BuildContext<'_>) -> Widget + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            thumbnail: thumbnail.into(),
            full: Rc::new(full),
            aspect_ratio,
        }
    }

    fn picture(&self, open: &Signal<bool>, context: &BuildContext<'_>, window: Size) -> Widget {
        const MARGIN: f32 = 32.0;
        let room = Size::new(
            2.0f32.mul_add(-MARGIN, window.width).max(0.0),
            2.0f32.mul_add(-MARGIN, window.height).max(0.0),
        );
        let width = room.width.min(room.height * self.aspect_ratio);
        let picture = Semantics::new(
            Container::new()
                .width(width)
                .height(width / self.aspect_ratio)
                .child((self.full)(context)),
        )
        .role(SemanticRole::Image)
        .label(self.label.clone())
        .container(true);
        let open = open.clone();
        let close = Button::icon("Close", |color| icon(Glyph::Close, 16.0, color))
            .variant(ButtonVariant::Secondary)
            .on_press(move || {
                open.set(false);
            });
        Stack::new([
            Widget::from(picture),
            Positioned::new(close).top(8.0).right(8.0).into(),
        ])
        .into()
    }

    fn build(&self, open: &Signal<bool>) -> Widget {
        let (zoom, shown, show) = (self.clone(), open.clone(), open.clone());
        let thumbnail = self.thumbnail.clone();
        let button = Pressable::new(format!("Enlarge {}", self.label), move |theme, _| {
            ClipRRect::new(BorderRadius::circular(theme.radius), thumbnail.clone()).into()
        })
        .on_press(move || {
            show.set(true);
        });
        let modal = Modal::new(self.label.clone(), open.clone(), move |context, window| {
            zoom.picture(&shown, context, window)
        });
        Stack::new([Widget::from(button), modal.into()]).into()
    }
}

impl From<ImageZoom> for Widget {
    fn from(value: ImageZoom) -> Self {
        Self::with_mounted_value_and_deactivate(
            || Signal::new(false),
            move |open, _| value.build(open),
            |_| {},
        )
    }
}
```
