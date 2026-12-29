use crate::ui::{promptkit::markdown::Markdown, theme::Theme};
use incular::{prelude::*, widgets::BuildContext};

pub fn preview() -> Widget {
    show(
        "\
## Sourdough for beginners

You need **three things**: flour, water and *time*. Keep it all in a \
`glass jar` and read [the long guide](https://example.com/guide) first.

1. Mix 500 g of flour with 350 g of water.
2. Wait for ~~an hour~~ two hours.
3. Add the starter:
   - 100 g on warm days
   - 150 g on cold ones

> Bread is patient. So should you be.",
    )
}

/// Code
pub fn code() -> Widget {
    show(
        "\
Call `area` with both sides:

```rust
fn area(width: f32, height: f32) -> f32 {
    width * height
}
```

It returns the size in **square meters**.",
    )
}

/// Table and tasks
pub fn table() -> Widget {
    show(
        "\
### What is left

| Room | Color | Hours |
|:-----|:------|------:|
| Kitchen | *Sage* | 6 |
| Hall | **White** | 3 |

- [x] Buy brushes
- [ ] Cover the floor

---

Ask again [tomorrow](https://example.com/plan).",
    )
}

fn show(text: &str) -> Widget {
    let text = Markdown::new(text).on_link(|_| {});
    let text = SizedBox::new().width(420.0).child(text);
    Builder::new(move |context: &BuildContext<'_>| {
        Container::new()
            .padding(EdgeInsets::all(20.0))
            .color(Theme::of(context).background)
            .child(text.clone())
            .into()
    })
    .into()
}
