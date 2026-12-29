# List

A bulleted, numbered or custom-marked list of text.

```sh
cargo incular add list
```

- Works with incular 0.1.6
- Also adds: theme

## Usage

```rust
use crate::ui::list::List;
use incular::prelude::*;

pub fn preview() -> Widget {
    List::bulleted(["Unlimited projects", "Email support", "Ten members"]).into()
}
```

## Examples

### Numbered

```rust
use crate::ui::list::List;
use incular::prelude::*;

pub fn numbered() -> Widget {
    List::numbered(["Create an account", "Invite your team", "Start a project"]).into()
}
```

### Your own marks

```rust
use crate::ui::{
    icon::{Glyph, icon},
    list::List,
};
use incular::prelude::*;

pub fn marked() -> Widget {
    List::marked(["Backed up daily", "Encrypted", "Yours"], |_, theme| {
        icon(Glyph::Check, 16.0, theme.foreground)
    })
    .into()
}
```

## ui/list.rs

```rust
//! A bulleted, numbered or custom-marked list of text.

use super::theme::Theme;
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::rc::Rc;

/// Draws the marker of the item at an index.
type Marker = Rc<dyn Fn(usize, &Theme) -> Widget>;

/// Lines of text with a marker before each. It fills the width it is given.
#[derive(Clone)]
pub struct List {
    items: Vec<String>,
    marker: Marker,
    spoken: bool,
}

impl List {
    #[must_use]
    pub fn bulleted<S: Into<String>>(items: impl IntoIterator<Item = S>) -> Self {
        Self::marked(items, |_, theme| {
            Text::new("•")
                .style(Theme::text(theme.muted_foreground))
                .into()
        })
    }

    /// Counts from 1.
    #[must_use]
    pub fn numbered<S: Into<String>>(items: impl IntoIterator<Item = S>) -> Self {
        let mut list = Self::marked(items, |index, theme| {
            Text::new(format!("{}.", index + 1))
                .style(Theme::text(theme.muted_foreground))
                .into()
        });
        list.spoken = true;
        list
    }

    /// Draws `marker` before each item, such as an icon. Assistive
    /// technology skips it.
    #[must_use]
    pub fn marked<S: Into<String>>(
        items: impl IntoIterator<Item = S>,
        marker: impl Fn(usize, &Theme) -> Widget + 'static,
    ) -> Self {
        Self {
            items: items.into_iter().map(Into::into).collect(),
            marker: Rc::new(marker),
            spoken: false,
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        let rows = self.items.iter().enumerate().map(|(index, text)| {
            let marker = Container::new()
                .constraints(Constraints::new(20.0, f32::INFINITY, 20.0, f32::INFINITY))
                .child((self.marker)(index, theme));
            let row = Row::new([
                Widget::from(marker),
                Expanded::new(Text::new(text.clone()).style(Theme::text(theme.foreground))).into(),
            ])
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(4.0);
            let label = if self.spoken {
                format!("{}. {text}", index + 1)
            } else {
                text.clone()
            };
            Semantics::new(ExcludeSemantics::new(row))
                .role(SemanticRole::ListItem)
                .label(label)
        });
        let list = Column::new(rows)
            .main_axis_size(MainAxisSize::Min)
            .spacing(8.0);
        Semantics::new(list)
            .role(SemanticRole::List)
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }
}

impl From<List> for Widget {
    fn from(value: List) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}
```
