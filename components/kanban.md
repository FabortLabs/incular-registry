# Kanban

Columns of cards that the user moves between them.

```sh
cargo incular add kanban
```

- Works with incular 0.1.6
- Also adds: sortable, theme

## Usage

```rust
use crate::ui::{kanban::Kanban, theme::Theme};
use incular::prelude::*;

pub fn preview() -> Widget {
    let cards = [
        vec!["Dark mode", "Export"],
        vec!["Search"],
        vec!["Sign in", "Profiles"],
    ];
    Kanban::new(
        ["To do", "Doing", "Done"],
        Signal::new(cards.to_vec()),
        ToString::to_string,
        |card| {
            let card = *card;
            Builder::new(move |context| {
                let color = Theme::of(context).foreground;
                Text::new(card).style(Theme::text(color)).into()
            })
            .into()
        },
    )
    .into()
}
```

## ui/kanban.rs

```rust
//! Columns of cards that the user moves between them.

use super::{
    sortable::{Edge, GAP, card, grip, landing},
    theme::Theme,
};
use incular::{
    prelude::*,
    widgets::{BuildContext, DragDropContext, DragTarget, Draggable},
};
use std::{cell::RefCell, collections::BTreeMap, rc::Rc};

/// A column and a place in it, both counted from 0.
type Place = (usize, usize);
type Describe<T> = Rc<dyn Fn(&T) -> String>;
type Draw<T> = Rc<dyn Fn(&T) -> Widget>;
type Callback<T> = Rc<dyn Fn(Vec<Vec<T>>)>;

/// A board bound to a signal you own, which has the cards of each column.
///
/// Its parent must bound its width.
#[derive(Clone)]
pub struct Kanban<T: 'static> {
    columns: Rc<[String]>,
    cards: Signal<Vec<Vec<T>>>,
    name: Describe<T>,
    draw: Draw<T>,
    on_change: Option<Callback<T>>,
}

/// The state one mounted board keeps between builds.
#[derive(Clone)]
struct Local {
    drag: DragDropContext<Place>,
    /// One for the grip in each place, whatever card is there.
    grips: Rc<RefCell<BTreeMap<Place, FocusNode>>>,
}

impl Local {
    fn grip(&self, place: Place) -> FocusNode {
        let mut grips = self.grips.borrow_mut();
        grips.entry(place).or_default().clone()
    }
}

/// Takes the card at `from` and puts it in column `to.0`, before the card
/// that is at `to.1` or at the end. Returns where it is now.
pub fn relocate<T>(cards: &mut [Vec<T>], from: Place, to: Place) -> Option<Place> {
    if to.0 >= cards.len() {
        return None;
    }
    let source = cards.get_mut(from.0)?;
    if from.1 >= source.len() {
        return None;
    }
    let card = source.remove(from.1);
    let target = &mut cards[to.0];
    let row = to.1.min(target.len());
    target.insert(row, card);
    Some((to.0, row))
}

impl<T: Clone + PartialEq + 'static> Kanban<T> {
    /// `columns` are the titles, `name` returns the accessible name of a
    /// card, and `draw` what it shows.
    #[must_use]
    pub fn new(
        columns: impl IntoIterator<Item = impl Into<String>>,
        cards: Signal<Vec<Vec<T>>>,
        name: impl Fn(&T) -> String + 'static,
        draw: impl Fn(&T) -> Widget + 'static,
    ) -> Self {
        Self {
            columns: columns.into_iter().map(Into::into).collect(),
            cards,
            name: Rc::new(name),
            draw: Rc::new(draw),
            on_change: None,
        }
    }

    /// Called with the cards of each column after the user moves one.
    #[must_use]
    pub fn on_change(mut self, callback: impl Fn(Vec<Vec<T>>) + 'static) -> Self {
        self.on_change = Some(Rc::new(callback));
        self
    }

    fn relocate(&self, from: Place, to: Place) -> Option<Place> {
        let mut cards = self.cards.get_untracked();
        cards.resize_with(self.columns.len().max(cards.len()), Vec::new);
        let place = relocate(&mut cards, from, to).filter(|place| *place != from)?;
        self.cards.set(cards.clone());
        if let Some(on_change) = &self.on_change {
            on_change(cards);
        }
        Some(place)
    }

    /// Where a key moves the card at `from`.
    fn target(code: Code, from: Place, rtl: bool) -> Option<Place> {
        let (next, previous) = if rtl {
            (Code::ArrowLeft, Code::ArrowRight)
        } else {
            (Code::ArrowRight, Code::ArrowLeft)
        };
        let (column, row) = from;
        match code {
            Code::ArrowUp => Some((column, row.checked_sub(1)?)),
            Code::ArrowDown => Some((column, row + 1)),
            code if code == next => Some((column + 1, row)),
            code if code == previous => Some((column.checked_sub(1)?, row)),
            _ => None,
        }
    }

    fn card(
        &self,
        theme: &Theme,
        local: &Local,
        place: Place,
        count: usize,
        item: &T,
        rtl: bool,
    ) -> Widget {
        let (column, row) = place;
        let spoken = format!("{}, {} of {count}", self.columns[column], row + 1);
        let (board, nodes) = (self.clone(), local.clone());
        let handle = grip(&(self.name)(item), spoken, move |event| {
            let arrow = matches!(
                event.code,
                Code::ArrowUp | Code::ArrowDown | Code::ArrowLeft | Code::ArrowRight
            );
            let target = Self::target(event.code, place, rtl);
            if let Some(now) = target.and_then(|target| board.relocate(place, target)) {
                // Focus goes along with the card.
                nodes.grip(now).request_focus();
            }
            arrow
        })
        .focus_node(local.grip(place));
        let shown = card(theme, handle, (self.draw)(item));
        let (board, context, theme) = (self.clone(), local.drag.clone(), *theme);
        LayoutBuilder::new(move |_, constraints| {
            let lifted = Container::new()
                .width(constraints.max_width())
                .decoration(theme.popover_decoration())
                .child(shown.clone());
            let source = Widget::from(
                Draggable::new(context.clone(), place, shown.clone())
                    .feedback_widget(lifted)
                    .child_when_dragging(Opacity::new(0.4, shown.clone())),
            );
            let board = board.clone();
            DragTarget::builder(context.clone(), move |coming, _| {
                let edge = coming.first().map(|from| {
                    if from.0 == column && from.1 < row {
                        Edge::After
                    } else {
                        Edge::Before
                    }
                });
                landing(&theme, source.clone(), edge)
            })
            .on_will_accept(move |from| from != place)
            .on_drop(move |from| {
                board.relocate(from, place);
            })
            .into()
        })
        .into()
    }

    fn column(
        &self,
        theme: &Theme,
        local: &Local,
        column: usize,
        cards: &[T],
        rtl: bool,
    ) -> Widget {
        let count = cards.len();
        let title = Row::new([
            Text::new(self.columns[column].clone())
                .style(Theme::label(theme.foreground))
                .into(),
            Widget::from(Text::new(count.to_string()).style(Theme::small(theme.muted_foreground))),
        ])
        .spacing(8.0);
        let mut children: Vec<Widget> = vec![title.into()];
        children.extend(
            cards
                .iter()
                .enumerate()
                .map(|(row, item)| self.card(theme, local, (column, row), count, item, rtl)),
        );
        let content = Column::new(children)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(GAP);
        let content = Widget::from(content);
        let theme = *theme;
        // The cards take what is dropped on them; the rest of the column
        // puts it at the end.
        let end = (column, usize::MAX);
        let board = self.clone();
        let target = DragTarget::builder(local.drag.clone(), move |coming, _| {
            let border = if coming.is_empty() {
                theme.border
            } else {
                theme.ring
            };
            Container::new()
                .constraints(Constraints::new(0.0, f32::INFINITY, 120.0, f32::INFINITY))
                .padding(EdgeInsets::all(12.0))
                .decoration(
                    BoxDecoration::new()
                        .color(theme.muted)
                        .border(Border::new(1.0, border))
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(content.clone())
                .into()
        })
        .on_drop(move |from| {
            board.relocate(from, end);
        });
        Semantics::new(target)
            .role(SemanticRole::Group)
            .label(self.columns[column].clone())
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }

    fn build(&self, local: &Local, context: &BuildContext<'_>) -> Widget {
        let theme = Theme::of(context);
        let rtl = Directionality::maybe_of(context) == Some(TextDirection::Rtl);
        let cards = self.cards.get();
        let columns = (0..self.columns.len()).map(|column| {
            let cards = cards.get(column).map_or(&[][..], Vec::as_slice);
            Expanded::new(self.column(&theme, local, column, cards, rtl))
        });
        Row::new(columns)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(12.0)
            .into()
    }
}

impl<T: Clone + PartialEq + 'static> From<Kanban<T>> for Widget {
    fn from(value: Kanban<T>) -> Self {
        Self::with_mounted_value(
            || Local {
                drag: DragDropContext::new(),
                grips: Rc::default(),
            },
            move |local, context| value.build(local, context),
        )
    }
}
```
