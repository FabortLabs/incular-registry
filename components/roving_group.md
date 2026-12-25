# Roving group

A group with one Tab stop whose arrow keys move focus and select: what tabs and radio groups share.

```sh
cargo incular add roving_group
```

- Works with incular 0.1.6
- Also adds: pressable, roving

## ui/roving_group.rs

```rust
//! A group with one Tab stop whose arrow keys move focus and select: what
//! tabs and radio groups share.

use super::{
    pressable::Pressable,
    roving::{Direction, step},
};
use incular::{prelude::*, widgets::BuildContext};
use std::{cell::RefCell, rc::Rc};

/// One choice in a [`RovingGroup`].
#[derive(Clone)]
pub struct Choice {
    pub enabled: bool,
    /// Builds the control, told whether it is selected.
    pub control: Rc<dyn Fn(bool) -> Pressable>,
    pub on_select: Rc<dyn Fn()>,
}

/// Lays out the built controls.
type Arrange = Rc<dyn Fn(Vec<Widget>) -> Widget>;

/// Mutually exclusive choices.
#[derive(Clone)]
pub struct RovingGroup {
    choices: Rc<[Choice]>,
    selected: Option<usize>,
    direction: Direction,
    arrange: Arrange,
}

/// The focus nodes of the choices, kept between builds.
#[derive(Default)]
struct Local(RefCell<Vec<FocusNode>>);

impl RovingGroup {
    #[must_use]
    pub fn new(
        direction: Direction,
        choices: impl IntoIterator<Item = Choice>,
        selected: Option<usize>,
        arrange: impl Fn(Vec<Widget>) -> Widget + 'static,
    ) -> Self {
        Self {
            choices: choices.into_iter().collect(),
            selected,
            direction,
            arrange: Rc::new(arrange),
        }
    }

    fn build(&self, local: &Local, context: &BuildContext<'_>) -> Widget {
        let text = Directionality::maybe_of(context).unwrap_or_default();
        let nodes: Rc<[FocusNode]> = {
            let mut nodes = local.0.borrow_mut();
            nodes.resize_with(self.choices.len(), FocusNode::new);
            nodes.iter().cloned().collect()
        };
        // Tab goes to the selected choice, or the first that can be chosen.
        let stop = self
            .selected
            .filter(|&index| self.choices[index].enabled)
            .or_else(|| self.choices.iter().position(|choice| choice.enabled));
        let controls = self.choices.iter().enumerate().map(|(index, choice)| {
            let selected = self.selected == Some(index);
            let on_select = choice.on_select.clone();
            let (group, nodes) = (self.clone(), nodes.clone());
            (choice.control)(selected)
                .enabled(choice.enabled)
                .focus_node(nodes[index].clone())
                .skip_traversal(stop != Some(index))
                .on_press(move || {
                    if !selected {
                        on_select();
                    }
                })
                .on_key(move |event| group.on_key(&nodes, index, text, event))
                .into()
        });
        (self.arrange)(controls.collect())
    }

    fn on_key(
        &self,
        nodes: &[FocusNode],
        index: usize,
        text: TextDirection,
        event: &KeyboardEvent,
    ) -> bool {
        let enabled: Vec<bool> = self.choices.iter().map(|choice| choice.enabled).collect();
        let Some(next) = step(event.code, Some(index), &enabled, self.direction, text) else {
            return false;
        };
        nodes[next].request_focus();
        if next != index {
            (self.choices[next].on_select)();
        }
        true
    }
}

impl From<RovingGroup> for Widget {
    fn from(value: RovingGroup) -> Self {
        Self::with_mounted_value_and_deactivate(
            Local::default,
            move |local, context| value.build(local, context),
            |_| {},
        )
    }
}
```
