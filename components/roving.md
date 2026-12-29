# Roving

Arrow-key movement through a list of items, some of them disabled.

```sh
cargo incular add roving
```

- Works with incular 0.1.6

## ui/roving.rs

```rust
//! Arrow-key movement through a list of items, some of them disabled.

use incular::prelude::*;

/// Which arrow keys move through the items.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Direction {
    /// Up and Down.
    Vertical,
    /// Left and Right, mirrored in right-to-left text.
    Horizontal,
}

/// The item `code` moves to from `current`, or `None` when the key does not
/// move or no item is enabled.
///
/// `enabled` has one entry per item. Movement wraps and skips disabled items;
/// Home and End go to the first and last enabled item. Without a current
/// item, the first press goes to the near end of the list.
#[must_use]
pub fn step(
    code: Code,
    current: Option<usize>,
    enabled: &[bool],
    direction: Direction,
    text: TextDirection,
) -> Option<usize> {
    let first = || enabled.iter().position(|enabled| *enabled);
    let last = || enabled.iter().rposition(|enabled| *enabled);
    let (next, previous) = match (direction, text) {
        (Direction::Vertical, _) => (Code::ArrowDown, Code::ArrowUp),
        (Direction::Horizontal, TextDirection::Ltr) => (Code::ArrowRight, Code::ArrowLeft),
        (Direction::Horizontal, TextDirection::Rtl) => (Code::ArrowLeft, Code::ArrowRight),
    };
    if code == Code::Home {
        return first();
    }
    if code == Code::End {
        return last();
    }
    let current = current.filter(|current| *current < enabled.len());
    if code == next {
        let after =
            current.and_then(|current| (current + 1..enabled.len()).find(|index| enabled[*index]));
        after.or_else(first)
    } else if code == previous {
        let before = current.and_then(|current| (0..current).rfind(|index| enabled[*index]));
        before.or_else(last)
    } else {
        None
    }
}
```
