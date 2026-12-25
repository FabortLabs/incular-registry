# Message scroller

A conversation that keeps to its newest message, until someone scrolls back to read.

```sh
cargo incular add message_scroller
```

- Works with incular 0.1.6
- Also adds: marks, pressable, scroll_area, theme

## Usage

```rust
use crate::ui::{
    bubble::{Bubble, BubbleSide, BubbleVariant},
    button::{Button, ButtonSize},
    marker::{Marker, MarkerVariant},
    message_scroller::MessageScroller,
};
use incular::prelude::*;

fn conversation() -> Vec<Widget> {
    let theirs = |text: &str| Bubble::new(text).variant(BubbleVariant::Secondary).into();
    let own = |text: &str| Bubble::new(text).side(BubbleSide::End).into();
    vec![
        Marker::new("Yesterday")
            .variant(MarkerVariant::Separator)
            .into(),
        theirs("The boat is ready. We only need a name for it."),
        own("How about Tuesday?"),
        theirs("As the name, or as the day we go?"),
        Marker::new("Today")
            .variant(MarkerVariant::Separator)
            .into(),
        own("Both."),
        theirs("Tuesday on Tuesday it is. Bring a jacket, the wind picks up after four."),
    ]
}

pub fn preview() -> Widget {
    let messages = Signal::new(0_u32);
    let sent = messages.clone();
    let scroller = Builder::new(move |_| {
        let more = (1..=messages.get()).map(|count| {
            Bubble::new(format!("One more thing, number {count}."))
                .side(BubbleSide::End)
                .into()
        });
        MessageScroller::new("Chat with Ada", conversation().into_iter().chain(more))
            .spacing(12.0)
            .into()
    });
    let send = Button::new("Send another")
        .size(ButtonSize::Small)
        .on_press(move || {
            sent.update(|count| *count += 1);
        });
    Column::new([
        SizedBox::new().height(280.0).child(scroller).into(),
        Widget::from(send),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(12.0)
    .into()
}
```

## Examples

### Going to a message

A handle scrolls it from anywhere in the app.

```rust
use crate::ui::{
    bubble::{Bubble, BubbleSide, BubbleVariant},
    button::{Button, ButtonSize, ButtonVariant},
    marker::{Marker, MarkerVariant},
    message_scroller::{MessageScroller, MessageScrollerHandle},
};
use incular::prelude::*;

fn conversation() -> Vec<Widget> {
    let theirs = |text: &str| Bubble::new(text).variant(BubbleVariant::Secondary).into();
    let own = |text: &str| Bubble::new(text).side(BubbleSide::End).into();
    vec![
        Marker::new("Yesterday")
            .variant(MarkerVariant::Separator)
            .into(),
        theirs("The boat is ready. We only need a name for it."),
        own("How about Tuesday?"),
        theirs("As the name, or as the day we go?"),
        Marker::new("Today")
            .variant(MarkerVariant::Separator)
            .into(),
        own("Both."),
        theirs("Tuesday on Tuesday it is. Bring a jacket, the wind picks up after four."),
    ]
}

pub fn handle() -> Widget {
    let handle = MessageScrollerHandle::new();
    let button = |label: &str, go: fn(&MessageScrollerHandle)| {
        let handle = handle.clone();
        Button::new(label)
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Small)
            .on_press(move || go(&handle))
    };
    let buttons = Row::new([
        button("First", MessageScrollerHandle::to_start),
        button("Today", |handle| handle.to_item(4)),
        button("Newest", MessageScrollerHandle::to_end),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(8.0);
    let scroller = MessageScroller::new("Chat with Ada", conversation())
        .spacing(12.0)
        .handle(handle.clone());
    Column::new([
        buttons.into(),
        Widget::from(SizedBox::new().height(240.0).child(scroller)),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(12.0)
    .into()
}
```

## ui/message_scroller.rs

```rust
//! A conversation that keeps to its newest message, until someone scrolls
//! back to read.

use super::{
    marks::{Mark, mark},
    pressable::Pressable,
    scroll_area::ScrollArea,
    theme::Theme,
};
use incular::{
    animation::add_post_frame_callback,
    prelude::*,
    widgets::{BuildContext, GlobalKey, KeyedSubtree},
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Goal {
    Start,
    End,
    /// The top of an item.
    Item(usize),
}

/// Scrolls a [`MessageScroller`] from elsewhere in the app.
///
/// Create it outside the build closure and give clones of it to the scroller
/// and to whatever moves it.
#[derive(Clone)]
pub struct MessageScrollerHandle(Signal<Request>);

/// Where to go, and how many times someone asked, to do each only once.
type Request = (u64, Goal);

impl Default for MessageScrollerHandle {
    fn default() -> Self {
        Self(Signal::new((0, Goal::End)))
    }
}

impl MessageScrollerHandle {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    fn ask(&self, goal: Goal) {
        let (count, _) = self.0.get_untracked();
        self.0.set((count + 1, goal));
    }

    /// Goes to the oldest message.
    pub fn to_start(&self) {
        self.ask(Goal::Start);
    }

    /// Goes to the newest message, and keeps to it.
    pub fn to_end(&self) {
        self.ask(Goal::End);
    }

    /// Puts the item at `index` at the top, such as a search result.
    pub fn to_item(&self, index: usize) {
        self.ask(Goal::Item(index));
    }
}

/// Give it a bounded height.
#[derive(Clone)]
pub struct MessageScroller {
    label: String,
    items: Vec<Widget>,
    spacing: f32,
    handle: Option<MessageScrollerHandle>,
}

struct Local {
    scroll: ScrollController,
    handle: MessageScrollerHandle,
    /// How many requests of the handle are done.
    done: Cell<u64>,
    /// One key for each item, to know how high they are.
    keys: RefCell<Vec<GlobalKey>>,
    /// Whether the newest message is in view, to which it keeps.
    at_end: Rc<Cell<bool>>,
    /// The opposite, for what is drawn.
    away: Signal<bool>,
}

impl Local {
    fn new(handle: MessageScrollerHandle) -> Self {
        Self {
            scroll: ScrollController::new(),
            done: Cell::new(handle.0.get_untracked().0),
            handle,
            keys: RefCell::default(),
            at_end: Rc::new(Cell::new(true)),
            away: Signal::new(false),
        }
    }
}

const PADDING: f32 = 16.0;

impl MessageScroller {
    /// `label` is the accessible name of the conversation, and `items` are the
    /// messages, markers and whatever else is in it, oldest first.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        items: impl IntoIterator<Item = impl Into<Widget>>,
    ) -> Self {
        Self {
            label: label.into(),
            items: items.into_iter().map(Into::into).collect(),
            spacing: 24.0,
            handle: None,
        }
    }

    /// The space between items.
    #[must_use]
    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing;
        self
    }

    #[must_use]
    pub fn handle(mut self, handle: MessageScrollerHandle) -> Self {
        self.handle = Some(handle);
        self
    }

    /// Goes where the handle was asked to.
    fn follow(&self, handle: &MessageScrollerHandle, local: &Local, context: &BuildContext<'_>) {
        let (count, goal) = handle.0.get();
        if local.done.replace(count) == count {
            return;
        }
        let above = match goal {
            Goal::Start => 0.0,
            Goal::End => f32::INFINITY,
            Goal::Item(index) => {
                let keys = local.keys.borrow();
                let above = keys.iter().take(index.min(keys.len()));
                above
                    .filter_map(|key| context.previous_layout_size(*key))
                    .map(|size| size.height + self.spacing)
                    .sum()
            }
        };
        local.at_end.set(goal == Goal::End);
        let (scroll, still) = (local.scroll.clone(), context.disable_animations());
        // Nothing may move while it is built.
        add_post_frame_callback(move |_| {
            let offset = above.min(scroll.max_offset());
            if still {
                scroll.jump_to(offset);
            } else {
                scroll.animate_to(offset, Duration::from_millis(300), Curve::EaseOut);
            }
        });
    }

    fn build(&self, local: &Local, context: &BuildContext<'_>) -> Widget {
        /// How far from the end still counts as being there.
        const NEAR: f32 = 24.0;
        let keys: Vec<GlobalKey> = {
            let mut keys = local.keys.borrow_mut();
            keys.resize_with(self.items.len(), GlobalKey::new);
            keys.clone()
        };
        let handle = self.handle.as_ref().unwrap_or(&local.handle);
        self.follow(handle, local, context);

        let items = self.items.iter().zip(keys);
        let column = Column::new(items.map(|(item, key)| KeyedSubtree::new(key, item.clone())))
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(self.spacing);
        let messages = ScrollArea::new(Padding::new(EdgeInsets::all(PADDING), column))
            .controller(local.scroll.clone());
        let (scroll, at_end, away) = (
            local.scroll.clone(),
            local.at_end.clone(),
            local.away.clone(),
        );
        let watched = NotificationListener::new(messages).on_notification(move |event| {
            let end = scroll.max_offset();
            if event.kind == ScrollNotificationType::Metrics {
                // There is more to show, or less room for it.
                if at_end.get() {
                    scroll.jump_to(end);
                }
            } else {
                at_end.set(end - scroll.offset() <= NEAR);
            }
            away.set(!at_end.get());
            false
        });
        let mut layers: Vec<Widget> = vec![watched.into()];
        if local.away.get() {
            let handle = handle.clone();
            let button = to_end().on_press(move || handle.to_end());
            layers.push(
                Positioned::new(Align::new(Alignment::BOTTOM_CENTER, button))
                    .left(0.0)
                    .right(0.0)
                    .bottom(12.0)
                    .into(),
            );
        }
        Semantics::new(Stack::new(layers))
            .role(SemanticRole::Region)
            .label(self.label.clone())
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }
}

/// The round button that goes back to the newest message.
fn to_end() -> Pressable {
    const SIZE: f32 = 32.0;
    Pressable::new("Scroll to the newest", move |theme, state| {
        let fill = if state.hovered {
            theme.accent
        } else {
            theme.background
        };
        Container::new()
            .width(SIZE)
            .height(SIZE)
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(fill)
                    .border(Border::new(1.0, theme.input))
                    .border_radius(BorderRadius::circular(SIZE / 2.0))
                    .box_shadow(Theme::elevation()),
            )
            .child(mark(Mark::ArrowDown, 16.0, theme.foreground))
            .into()
    })
    .radius(SIZE / 2.0)
}

impl From<MessageScroller> for Widget {
    fn from(value: MessageScroller) -> Self {
        let given = value.handle.clone();
        Self::with_mounted_value(
            move || Rc::new(Local::new(given.clone().unwrap_or_default())),
            move |local, _| {
                let (value, local) = (value.clone(), local.clone());
                // Only this knows how high the items are.
                LayoutBuilder::new(move |context, _| value.build(&local, context)).into()
            },
        )
    }
}
```
