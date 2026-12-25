# Input mask

A text field that formats what is typed, such as a date or card number.

```sh
cargo incular add input_mask
```

- Works with incular 0.1.6
- Also adds: input

## Usage

```rust
use crate::ui::{input::Input, input_mask::input_mask};
use incular::prelude::*;

pub fn preview() -> Widget {
    let card = TextEditingController::with_text("4000 1234");
    input_mask(
        "#### #### #### ####",
        Input::new("Card number", card).placeholder("0000 0000 0000 0000"),
    )
    .into()
}
```

## Examples

### Date

```rust
use crate::ui::{input::Input, input_mask::input_mask};
use incular::prelude::*;

pub fn date() -> Widget {
    let expiry = TextEditingController::with_text("09/27");
    input_mask(
        "##/##",
        Input::new("Expiry date", expiry).placeholder("MM/YY"),
    )
    .into()
}
```

### Phone number

```rust
use crate::ui::{input::Input, input_mask::input_mask};
use incular::prelude::*;

pub fn phone() -> Widget {
    let phone = TextEditingController::new();
    input_mask(
        "(###) ###-####",
        Input::new("Phone", phone).placeholder("(555) 010-0123"),
    )
    .into()
}
```

## ui/input_mask.rs

```rust
//! A text field that formats what is typed, such as a date or card number.

use super::input::Input;
use incular::text::{TextEditingValue, TextSelection};

/// Whether `character` fits the mask character `slot`, or `None` when that
/// is a fixed character.
fn fits(slot: char, character: char) -> Option<bool> {
    match slot {
        '#' => Some(character.is_ascii_digit()),
        '@' => Some(character.is_alphabetic()),
        _ => None,
    }
}

/// The characters of `text` that fill slots of `mask`, each with the byte
/// offset where it ends in `text`.
fn typed(mask: &str, text: &str) -> Vec<(char, usize)> {
    let mask: Vec<char> = mask.chars().collect();
    let mut found = Vec::new();
    let mut position = 0;
    for (offset, character) in text.char_indices() {
        // Skip to the next slot, unless this is a fixed character on the way.
        let mut next = position;
        while let Some(&slot) = mask.get(next) {
            match fits(slot, character) {
                None if slot == character => {
                    position = next + 1;
                    break;
                }
                None => next += 1,
                Some(true) => {
                    found.push((character, offset + character.len_utf8()));
                    position = next + 1;
                    break;
                }
                Some(false) => break,
            }
        }
    }
    found
}

/// `value` written in `mask`, with the caret kept after the same typed
/// character.
///
/// In a mask, `#` stands for a digit and `@` for a letter; anything else is
/// fixed and added by itself. What does not fit is dropped.
#[must_use]
pub fn apply_mask(mask: &str, value: &TextEditingValue) -> TextEditingValue {
    let typed = typed(mask, &value.text);
    let move_caret = |caret: usize, ends: &[usize], length: usize| {
        if caret >= value.text.len() {
            return length;
        }
        let before = typed.iter().filter(|(_, end)| *end <= caret).count();
        before.checked_sub(1).map_or(0, |last| ends[last])
    };
    let mut text = String::new();
    let mut ends = Vec::new();
    let mut rest = typed.iter().map(|(character, _)| *character).peekable();
    for slot in mask.chars() {
        if rest.peek().is_none() {
            break;
        }
        if fits(slot, ' ').is_none() {
            text.push(slot);
        } else if let Some(character) = rest.next() {
            text.push(character);
            ends.push(text.len());
        }
    }
    let base = move_caret(value.selection.base, &ends, text.len());
    let extent = move_caret(value.selection.extent, &ends, text.len());
    TextEditingValue::new(text).with_selection(TextSelection::new(base, extent))
}

/// `text` written in `mask`. Use it on text you put in the controller; only
/// what the user types is formatted by itself.
#[must_use]
pub fn format_masked(mask: &str, text: &str) -> String {
    apply_mask(mask, &TextEditingValue::new(text)).text
}

/// What was typed in `text`, without the fixed characters of `mask`.
#[must_use]
pub fn unmask(mask: &str, text: &str) -> String {
    typed(mask, text)
        .into_iter()
        .map(|(character, _)| character)
        .collect()
}

/// Makes `input` write what the user types in `mask`, such as `##/##/####`.
/// See [`apply_mask`] for the characters a mask can have.
#[must_use]
pub fn input_mask(mask: impl Into<String>, input: Input) -> Input {
    let mask = mask.into();
    input.edit_transform(move |_, new| apply_mask(&mask, new))
}
```
