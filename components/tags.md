# Tags

Removable chips, with an optional field that adds more.

```sh
cargo incular add tags
```

- Works with incular 0.1.6
- Also adds: icon, input, pressable, theme

## Usage

```rust
use crate::ui::tags::Tags;
use incular::prelude::*;

pub fn preview() -> Widget {
    let topics = Signal::new(["rust", "gui", "desktop"].map(String::from).to_vec());
    let draft = TextEditingController::new();
    Tags::new("Topics", topics)
        .field(draft, "Add a topic")
        .into()
}
```

## Examples

### Without a field

Tags can be taken away and not added.

```rust
use crate::ui::tags::Tags;
use incular::prelude::*;

pub fn removable() -> Widget {
    let filters = Signal::new(["Unread", "From Ada"].map(String::from).to_vec());
    Tags::new("Filters", filters).into()
}
```

## ui/tags.rs

```rust
//! Removable chips, with an optional field that adds more.

use super::{
    icon::{Glyph, icon},
    input::Input,
    pressable::Pressable,
    theme::Theme,
};
use incular::prelude::*;
use std::{cell::RefCell, rc::Rc};

/// Tags bound to a signal you own.
#[derive(Clone)]
pub struct Tags {
    label: String,
    tags: Signal<Vec<String>>,
    draft: Option<TextEditingController>,
    placeholder: String,
    on_change: Option<Rc<dyn Fn(Vec<String>)>>,
}

impl Tags {
    /// `label` is the accessible name of the tags and of the field.
    #[must_use]
    pub fn new(label: impl Into<String>, tags: Signal<Vec<String>>) -> Self {
        Self {
            label: label.into(),
            tags,
            draft: None,
            placeholder: String::new(),
            on_change: None,
        }
    }

    /// Shows a field under the tags that edits `draft`, a controller you
    /// own. Enter adds its text as a tag.
    #[must_use]
    pub fn field(mut self, draft: TextEditingController, placeholder: impl Into<String>) -> Self {
        self.draft = Some(draft);
        self.placeholder = placeholder.into();
        self
    }

    /// Called with all the tags after the user adds or removes one.
    #[must_use]
    pub fn on_change(mut self, callback: impl Fn(Vec<String>) + 'static) -> Self {
        self.on_change = Some(Rc::new(callback));
        self
    }

    fn change(&self, tags: Vec<String>) {
        self.tags.set(tags.clone());
        if let Some(on_change) = &self.on_change {
            on_change(tags);
        }
    }

    fn chip(&self, theme: &Theme, nodes: &[FocusNode], index: usize, tag: &str) -> Widget {
        let (this, neighbours) = (self.clone(), nodes.to_vec());
        let remove = Pressable::new(format!("Remove {tag}"), |theme, state| {
            let color = if state.hovered {
                theme.secondary_foreground
            } else {
                theme.muted_foreground
            };
            Container::new()
                .width(24.0)
                .height(24.0)
                .alignment(Alignment::CENTER)
                .child(icon(Glyph::Close, 12.0, color))
                .into()
        })
        .radius(4.0)
        .focus_node(nodes[index].clone())
        .on_press(move || {
            let mut tags = this.tags.get();
            if index < tags.len() {
                tags.remove(index);
            }
            // Focus goes to the tag that takes this one's place, or the
            // new last one.
            if let Some(node) = tags.len().checked_sub(1).map(|last| last.min(index)) {
                neighbours[node].request_focus();
            }
            this.change(tags);
        });
        let text = Text::new(tag).style(Theme::label(theme.secondary_foreground));
        Container::new()
            .padding(EdgeInsetsDirectional::only(10.0, 2.0, 2.0, 2.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.secondary)
                    .border_radius(BorderRadius::circular(theme.radius - 2.0)),
            )
            .child(
                Row::new([Widget::from(text), remove.into()])
                    .main_axis_size(MainAxisSize::Min)
                    .spacing(2.0),
            )
            .into()
    }

    fn build(&self, nodes: &RefCell<Vec<FocusNode>>, theme: &Theme) -> Widget {
        let tags = self.tags.get();
        let nodes = {
            let mut nodes = nodes.borrow_mut();
            nodes.resize_with(tags.len(), FocusNode::new);
            nodes.clone()
        };
        let mut children: Vec<Widget> = Vec::new();
        if !tags.is_empty() {
            let chips = tags
                .iter()
                .enumerate()
                .map(|(index, tag)| self.chip(theme, &nodes, index, tag));
            let chips = Wrap::new(chips).spacing(6.0).run_spacing(6.0);
            children.push(
                Semantics::new(chips)
                    .role(SemanticRole::Group)
                    .label(self.label.clone())
                    .container(true)
                    .explicit_child_nodes(true)
                    .into(),
            );
        }
        if let Some(draft) = self.draft.clone() {
            let (this, clear) = (self.clone(), draft.clone());
            children.push(
                Input::new(self.label.clone(), draft)
                    .placeholder(self.placeholder.clone())
                    .on_submit(move |text| {
                        if let Some(tags) = with(&this.tags.get(), &text) {
                            this.change(tags);
                        }
                        clear.clear();
                    })
                    .into(),
            );
        }
        Column::new(children)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(8.0)
            .into()
    }
}

/// `tags` and `text` without the spaces around it, or `None` when that is
/// empty or already there.
#[must_use]
pub fn with(tags: &[String], text: &str) -> Option<Vec<String>> {
    let tag = text.trim();
    if tag.is_empty() || tags.iter().any(|existing| existing == tag) {
        return None;
    }
    Some(tags.iter().cloned().chain([tag.to_owned()]).collect())
}

impl From<Tags> for Widget {
    fn from(value: Tags) -> Self {
        Self::with_mounted_value_and_deactivate(
            RefCell::<Vec<FocusNode>>::default,
            move |nodes, context| value.build(nodes, &Theme::of(context)),
            |_| {},
        )
    }
}
```
