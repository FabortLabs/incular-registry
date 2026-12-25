# Path data

Shapes from SVG path data, the text in the `d` of a `<path>`.

```sh
cargo incular add path_data
```

- Works with incular 0.1.6

## ui/path_data.rs

```rust
//! Shapes from SVG path data, the text in the `d` of a `<path>`.

use incular::{
    prelude::*,
    rendering::{ArcToPointOptions, PathBuilder},
};
use std::{iter::Peekable, str::CharIndices};

/// The shape that `data` describes, up to its first mistake if it has one, as
/// SVG has it.
#[must_use]
pub fn path(data: &str) -> Path {
    let mut pen = Pen {
        numbers: Numbers {
            data,
            rest: data.char_indices().peekable(),
        },
        path: Path::builder(),
        at: Offset::ZERO,
        start: Offset::ZERO,
        control: None,
        closed: false,
    };
    // Without a first command there is nothing.
    let mut command = pen.numbers.command().filter(|c| matches!(c, 'M' | 'm'));
    while let Some(letter) = command {
        if pen.draw(letter).is_none() {
            break;
        }
        command = pen.numbers.command().or_else(|| {
            // More numbers repeat the command; after a move they are lines.
            pen.numbers.more().then_some(match letter {
                'M' => 'L',
                'm' => 'l',
                letter => letter,
            })
        });
    }
    pen.path.build()
}

struct Pen<'a> {
    numbers: Numbers<'a>,
    path: PathBuilder,
    at: Offset,
    /// Where the outline began.
    start: Offset,
    /// The last curve's control point, which a smooth curve mirrors.
    control: Option<Control>,
    /// Whether the outline is closed, so that a line begins another.
    closed: bool,
}

#[derive(Clone, Copy)]
enum Control {
    Quadratic(Offset),
    Cubic(Offset),
}

impl Pen<'_> {
    /// Draws one command, or nothing when its numbers are wrong.
    fn draw(&mut self, letter: char) -> Option<()> {
        let from = if letter.is_ascii_lowercase() {
            self.at
        } else {
            Offset::ZERO
        };
        let previous = self.control.take();
        let command = letter.to_ascii_uppercase();
        if self.closed && !matches!(command, 'M' | 'Z') {
            self.path.move_to(self.at);
            self.closed = false;
        }
        match command {
            'M' => {
                self.at = self.numbers.point(from)?;
                self.start = self.at;
                self.closed = false;
                self.path.move_to(self.at);
            }
            'L' => {
                self.at = self.numbers.point(from)?;
                self.path.line_to(self.at);
            }
            'H' => {
                let x = self.numbers.number()? + from.x;
                self.at = Offset::new(x, self.at.y);
                self.path.line_to(self.at);
            }
            'V' => {
                let y = self.numbers.number()? + from.y;
                self.at = Offset::new(self.at.x, y);
                self.path.line_to(self.at);
            }
            'C' | 'S' => {
                let first = match (command, previous) {
                    ('C', _) => self.numbers.point(from)?,
                    (_, Some(Control::Cubic(control))) => self.mirrored(control),
                    _ => self.at,
                };
                let second = self.numbers.point(from)?;
                self.at = self.numbers.point(from)?;
                self.path.cubic_to(first, second, self.at);
                self.control = Some(Control::Cubic(second));
            }
            'Q' | 'T' => {
                let control = match (command, previous) {
                    ('Q', _) => self.numbers.point(from)?,
                    (_, Some(Control::Quadratic(control))) => self.mirrored(control),
                    _ => self.at,
                };
                self.at = self.numbers.point(from)?;
                self.path.quadratic_to(control, self.at);
                self.control = Some(Control::Quadratic(control));
            }
            'A' => {
                let radius = self.numbers.point(Offset::ZERO)?;
                let options = ArcToPointOptions {
                    radius,
                    rotation_degrees: self.numbers.number()?,
                    large_arc: self.numbers.flag()?,
                    clockwise: self.numbers.flag()?,
                };
                self.at = self.numbers.point(from)?;
                self.path.arc_to_point(self.at, options);
            }
            'Z' => {
                self.path.close();
                self.at = self.start;
                self.closed = true;
                // Numbers cannot follow, so this ends the shape if they do.
                if self.numbers.more() {
                    return None;
                }
            }
            _ => return None,
        }
        Some(())
    }

    fn mirrored(&self, control: Offset) -> Offset {
        Offset::new(
            2.0f32.mul_add(self.at.x, -control.x),
            2.0f32.mul_add(self.at.y, -control.y),
        )
    }
}

/// The numbers and letters of path data, which need little between them:
/// `-.5.5-1` is three numbers.
struct Numbers<'a> {
    data: &'a str,
    rest: Peekable<CharIndices<'a>>,
}

impl Numbers<'_> {
    fn separators(&mut self) {
        while self
            .rest
            .next_if(|(_, c)| c.is_ascii_whitespace() || *c == ',')
            .is_some()
        {}
    }

    /// The letter that comes next, if a letter does.
    fn command(&mut self) -> Option<char> {
        self.separators();
        self.rest
            .next_if(|(_, c)| c.is_ascii_alphabetic())
            .map(|(_, letter)| letter)
    }

    /// Whether a number comes next.
    fn more(&mut self) -> bool {
        self.separators();
        self.rest
            .peek()
            .is_some_and(|(_, c)| matches!(c, '0'..='9' | '.' | '-' | '+'))
    }

    fn point(&mut self, from: Offset) -> Option<Offset> {
        let x = self.number()? + from.x;
        let y = self.number()? + from.y;
        Some(Offset::new(x, y))
    }

    /// A 0 or a 1, which need nothing after it.
    fn flag(&mut self) -> Option<bool> {
        self.separators();
        let (_, digit) = self.rest.next_if(|(_, c)| matches!(c, '0' | '1'))?;
        Some(digit == '1')
    }

    fn number(&mut self) -> Option<f32> {
        self.separators();
        let (from, _) = *self.rest.peek()?;
        self.rest.next_if(|(_, c)| matches!(c, '-' | '+'));
        self.digits();
        if self.rest.next_if(|(_, c)| *c == '.').is_some() {
            self.digits();
        }
        if self.rest.next_if(|(_, c)| matches!(c, 'e' | 'E')).is_some() {
            self.rest.next_if(|(_, c)| matches!(c, '-' | '+'));
            self.digits();
        }
        let to = self.rest.peek().map_or(self.data.len(), |(at, _)| *at);
        self.data.get(from..to)?.parse().ok()
    }

    fn digits(&mut self) {
        while self.rest.next_if(|(_, c)| c.is_ascii_digit()).is_some() {}
    }
}
```
