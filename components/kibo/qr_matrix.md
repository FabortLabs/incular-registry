# Qr matrix

Turns text into the squares of a QR code.

```sh
cargo incular add kibo/qr_matrix
```

- Works with incular 0.1.6

## ui/kibo/qr_matrix.rs

```rust
//! Turns text into the squares of a QR code.

/// How much of the code can be dirty or covered while it still reads.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Correction {
    /// About 7%.
    Low,
    /// About 15%.
    #[default]
    Medium,
    /// About 25%.
    Quartile,
    /// About 30%: for a code with something over its middle.
    High,
}

/// The text is longer than a QR code can hold.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TooLong;

impl std::fmt::Display for TooLong {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("the text is too long for a QR code")
    }
}

impl std::error::Error for TooLong {}

/// For each correction, the error bytes of a block in versions 1 to 40.
const ERROR_BYTES: [[u8; 40]; 4] = [
    [
        7, 10, 15, 20, 26, 18, 20, 24, 30, 18, 20, 24, 26, 30, 22, 24, 28, 30, 28, 28, 28, 28, 30,
        30, 26, 28, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30,
    ],
    [
        10, 16, 26, 18, 24, 16, 18, 22, 22, 26, 30, 22, 22, 24, 24, 28, 28, 26, 26, 26, 26, 28, 28,
        28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28,
    ],
    [
        13, 22, 18, 26, 18, 24, 18, 22, 20, 24, 28, 26, 24, 20, 30, 24, 28, 28, 26, 30, 28, 30, 30,
        30, 30, 28, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30,
    ],
    [
        17, 28, 22, 16, 22, 28, 26, 26, 24, 28, 24, 28, 22, 24, 24, 30, 28, 28, 26, 28, 30, 24, 30,
        30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30,
    ],
];

/// For each correction, the number of blocks in versions 1 to 40.
const BLOCKS: [[u8; 40]; 4] = [
    [
        1, 1, 1, 1, 1, 2, 2, 2, 2, 4, 4, 4, 4, 4, 6, 6, 6, 6, 7, 8, 8, 9, 9, 10, 12, 12, 12, 13,
        14, 15, 16, 17, 18, 19, 19, 20, 21, 22, 24, 25,
    ],
    [
        1, 1, 1, 2, 2, 4, 4, 4, 5, 5, 5, 8, 9, 9, 10, 10, 11, 13, 14, 16, 17, 17, 18, 20, 21, 23,
        25, 26, 28, 29, 31, 33, 35, 37, 38, 40, 43, 45, 47, 49,
    ],
    [
        1, 1, 2, 2, 4, 4, 6, 6, 8, 8, 8, 10, 12, 16, 12, 17, 16, 18, 21, 20, 23, 23, 25, 27, 29,
        34, 34, 35, 38, 40, 43, 45, 48, 51, 53, 56, 59, 62, 65, 68,
    ],
    [
        1, 1, 2, 4, 4, 4, 5, 6, 8, 8, 11, 11, 16, 16, 18, 16, 19, 21, 25, 25, 25, 34, 30, 32, 35,
        37, 40, 42, 45, 48, 51, 54, 57, 60, 63, 66, 70, 74, 77, 81,
    ],
];

impl Correction {
    const fn row(self) -> usize {
        match self {
            Self::Low => 0,
            Self::Medium => 1,
            Self::Quartile => 2,
            Self::High => 3,
        }
    }

    /// How the standard numbers it.
    const fn code(self) -> u32 {
        match self {
            Self::Low => 1,
            Self::Medium => 0,
            Self::Quartile => 3,
            Self::High => 2,
        }
    }
}

/// The squares of a QR code.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct QrMatrix {
    size: usize,
    dark: Vec<bool>,
    /// Which squares are not data: what a mask leaves alone.
    fixed: Vec<bool>,
}

impl QrMatrix {
    /// The smallest code that holds `text`.
    ///
    /// # Errors
    ///
    /// [`TooLong`] for more than about 1,200 to 2,900 bytes, by correction.
    pub fn new(text: &str, correction: Correction) -> Result<Self, TooLong> {
        let (version, data) = (1..=40)
            .find_map(|version| Some((version, fill(text.as_bytes(), version, correction)?)))
            .ok_or(TooLong)?;
        let bytes = with_errors(&data, version, correction);
        let size = version * 4 + 17;
        let mut plain = Self {
            size,
            dark: vec![false; size * size],
            fixed: vec![false; size * size],
        };
        plain.draw_patterns(version);
        plain.draw_data(&bytes);
        let masked = (0..8).map(|mask| {
            let mut code = plain.clone();
            code.apply(mask);
            code.draw_format(mask, correction);
            code
        });
        // The mask that is easiest to read.
        masked.min_by_key(Self::penalty).ok_or(TooLong)
    }

    /// How many squares there are in each direction.
    #[must_use]
    pub const fn size(&self) -> usize {
        self.size
    }

    /// Whether the square is dark. Those outside are not.
    #[must_use]
    pub fn is_dark(&self, column: usize, row: usize) -> bool {
        column < self.size && self.dark.get(row * self.size + column) == Some(&true)
    }

    fn fix(&mut self, column: usize, row: usize, dark: bool) {
        if column < self.size && row < self.size {
            self.dark[row * self.size + column] = dark;
            self.fixed[row * self.size + column] = true;
        }
    }

    fn draw_patterns(&mut self, version: usize) {
        let last = self.size - 1;
        for index in 0..self.size {
            self.fix(index, 6, index % 2 == 0);
            self.fix(6, index, index % 2 == 0);
        }
        // The big squares in three corners, each in a light frame.
        for (column, row) in [(3, 3), (last - 3, 3), (3, last - 3)] {
            for y in 0..9 {
                for x in 0..9 {
                    let away = 4_usize.abs_diff(x).max(4_usize.abs_diff(y));
                    let place = ((column + x).checked_sub(4), (row + y).checked_sub(4));
                    if let (Some(column), Some(row)) = place {
                        self.fix(column, row, away != 2 && away != 4);
                    }
                }
            }
        }
        // The small ones all over.
        let places = small_squares(version);
        let end = places.last().copied().unwrap_or_default();
        for &row in &places {
            for &column in &places {
                if [(6, 6), (6, end), (end, 6)].contains(&(column, row)) {
                    continue;
                }
                for y in 0..5 {
                    for x in 0..5 {
                        let away = 2_usize.abs_diff(x).max(2_usize.abs_diff(y));
                        self.fix(column + x - 2, row + y - 2, away != 1);
                    }
                }
            }
        }
        self.draw_format(0, Correction::Low);
        if version >= 7 {
            let number = u32::try_from(version).unwrap_or_default();
            let bits = number << 12 | rest(number, 12, 0x1f25);
            for index in 0..18 {
                let (long, short) = (index / 3, self.size - 11 + index % 3);
                let dark = bits >> index & 1 == 1;
                self.fix(long, short, dark);
                self.fix(short, long, dark);
            }
        }
    }

    /// The correction and the mask, twice, beside the big squares.
    fn draw_format(&mut self, mask: u32, correction: Correction) {
        let number = correction.code() << 3 | mask;
        let bits = (number << 10 | rest(number, 10, 0x537)) ^ 0x5412;
        let dark = |index: usize| bits >> index & 1 == 1;
        let last = self.size - 1;
        for index in 0..15 {
            let beside = match index {
                0..=5 => (8, index),
                6 | 7 => (8, index + 1),
                8 => (7, 8),
                _ => (14 - index, 8),
            };
            self.fix(beside.0, beside.1, dark(index));
            if index < 8 {
                self.fix(last - index, 8, dark(index));
            } else {
                self.fix(8, last + index - 14, dark(index));
            }
        }
        self.fix(8, last - 7, true);
    }

    /// Up and down in columns of two, from the right.
    fn draw_data(&mut self, bytes: &[u8]) {
        let bits = bytes
            .iter()
            .flat_map(|byte| (0..8).rev().map(move |bit| byte >> bit & 1 == 1));
        let mut bits = bits.chain(std::iter::repeat(false));
        let last = self.size - 1;
        // The column of the pattern at 6 is left out.
        let pairs = (0..=last)
            .rev()
            .filter(|column| *column != 6)
            .collect::<Vec<_>>();
        for (turn, pair) in pairs.chunks(2).enumerate() {
            for step in 0..self.size {
                let row = if turn % 2 == 0 { last - step } else { step };
                for column in pair {
                    let at = row * self.size + column;
                    if !self.fixed[at] {
                        self.dark[at] = bits.next().unwrap_or_default();
                    }
                }
            }
        }
    }

    fn apply(&mut self, mask: u32) {
        for row in 0..self.size {
            for column in 0..self.size {
                let at = row * self.size + column;
                let product = row * column;
                let flips = match mask {
                    0 => (row + column).is_multiple_of(2),
                    1 => row.is_multiple_of(2),
                    2 => column.is_multiple_of(3),
                    3 => (row + column).is_multiple_of(3),
                    4 => (row / 2 + column / 3).is_multiple_of(2),
                    5 => product % 2 + product % 3 == 0,
                    6 => (product % 2 + product % 3).is_multiple_of(2),
                    _ => ((row + column) % 2 + product % 3).is_multiple_of(2),
                };
                self.dark[at] ^= flips && !self.fixed[at];
            }
        }
    }

    /// How hard it is to read, by the rules of the standard.
    fn penalty(&self) -> usize {
        /// What looks like the middle of a big square, with light beside it.
        const SQUARE: [bool; 11] = [
            true, false, true, true, true, false, true, false, false, false, false,
        ];
        let mut penalty = 0;
        for across in [true, false] {
            for line in 0..self.size {
                let line: Vec<bool> = (0..self.size)
                    .map(|at| {
                        if across {
                            self.is_dark(at, line)
                        } else {
                            self.is_dark(line, at)
                        }
                    })
                    .collect();
                penalty += line
                    .chunk_by(|a, b| a == b)
                    .map(|run| if run.len() < 5 { 0 } else { run.len() - 2 })
                    .sum::<usize>();
                penalty += line
                    .windows(11)
                    .filter(|part| **part == SQUARE || part.iter().rev().eq(&SQUARE))
                    .count()
                    * 40;
            }
        }
        for row in 1..self.size {
            for column in 1..self.size {
                let dark = self.is_dark(column, row);
                let same = [(1, 0), (0, 1), (1, 1)]
                    .iter()
                    .all(|(x, y)| self.is_dark(column - x, row - y) == dark);
                penalty += usize::from(same) * 3;
            }
        }
        let dark = self.dark.iter().filter(|dark| **dark).count();
        let share = dark * 20 / self.dark.len();
        penalty + share.abs_diff(10).saturating_sub(usize::from(share < 10)) * 10
    }
}

/// The middles of the small squares of a version, in both directions.
fn small_squares(version: usize) -> Vec<usize> {
    if version == 1 {
        return Vec::new();
    }
    let count = version / 7 + 2;
    let last = version * 4 + 10;
    let step = if version == 32 {
        26
    } else {
        (version * 4 + count * 2 + 1) / (count * 2 - 2) * 2
    };
    let mut places: Vec<usize> = (0..count - 1).map(|index| last - index * step).collect();
    places.push(6);
    places.reverse();
    places
}

/// How many bits a version has for data and errors.
fn room(version: usize) -> usize {
    let mut bits = (16 * version + 128) * version + 64;
    if version >= 2 {
        let count = version / 7 + 2;
        bits -= (25 * count - 10) * count - 55;
        if version >= 7 {
            bits -= 36;
        }
    }
    bits
}

/// The bytes for data in a version.
fn capacity(version: usize, correction: Correction) -> usize {
    let errors = usize::from(ERROR_BYTES[correction.row()][version - 1]);
    let blocks = usize::from(BLOCKS[correction.row()][version - 1]);
    room(version) / 8 - errors * blocks
}

/// The bytes with their number before them, filled up to the size of the
/// version, or `None` when they do not fit.
fn fill(bytes: &[u8], version: usize, correction: Correction) -> Option<Vec<u8>> {
    let capacity = capacity(version, correction);
    let long = version >= 10;
    if bytes.len() + if long { 3 } else { 2 } > capacity {
        return None;
    }
    let count = u16::try_from(bytes.len()).ok()?.to_be_bytes();
    // Four bits say that bytes follow, so every byte is split in two.
    let counted = if long { &count[..] } else { &count[1..] };
    let halves = std::iter::once(4).chain(
        counted
            .iter()
            .chain(bytes)
            .flat_map(|byte| [byte >> 4, byte & 15]),
    );
    let halves: Vec<u8> = halves.chain(std::iter::once(0)).collect();
    let data = halves
        .as_chunks::<2>()
        .0
        .iter()
        .map(|[high, low]| high << 4 | low);
    let padding = [0xec, 0x11].into_iter().cycle();
    Some(data.chain(padding).take(capacity).collect())
}

/// The data in blocks with their error bytes, dealt out in turn.
fn with_errors(data: &[u8], version: usize, correction: Correction) -> Vec<u8> {
    let count = usize::from(BLOCKS[correction.row()][version - 1]);
    let errors = usize::from(ERROR_BYTES[correction.row()][version - 1]);
    let divisor = divisor(errors);
    let (short, longer) = (data.len() / count, data.len() % count);
    let mut left = data;
    let blocks: Vec<(&[u8], Vec<u8>)> = (0..count)
        .map(|index| {
            // The last blocks have a byte more.
            let length = short + usize::from(index >= count - longer);
            let (block, rest) = left.split_at(length);
            left = rest;
            (block, remainder(block, &divisor))
        })
        .collect();
    let data = (0..=short).flat_map(|at| blocks.iter().filter_map(move |(data, _)| data.get(at)));
    let errors = (0..errors).flat_map(|at| blocks.iter().filter_map(move |(_, all)| all.get(at)));
    data.chain(errors).copied().collect()
}

/// The remainder of `number`, moved up by `bits`, in the arithmetic of bits.
fn rest(number: u32, bits: u32, divisor: u32) -> u32 {
    let mut rest = number;
    for _ in 0..bits {
        let top = rest >> (bits - 1) & 1;
        rest = (rest << 1) ^ (top * divisor);
    }
    rest & ((1 << bits) - 1)
}

/// Multiplies in the field of 256 numbers that the error bytes use.
fn multiply(a: u8, b: u8) -> u8 {
    (0..8).rev().fold(0, |product, bit| {
        let carry = product >> 7;
        let doubled = (product << 1) ^ (carry * 0x1d);
        doubled ^ ((b >> bit & 1) * a)
    })
}

fn divisor(length: usize) -> Vec<u8> {
    let mut result = vec![0; length];
    if let Some(last) = result.last_mut() {
        *last = 1;
    }
    let mut root = 1;
    for _ in 0..length {
        for at in 0..length {
            let next = result.get(at + 1).copied().unwrap_or_default();
            result[at] = multiply(result[at], root) ^ next;
        }
        root = multiply(root, 2);
    }
    result
}

fn remainder(data: &[u8], divisor: &[u8]) -> Vec<u8> {
    let mut result = vec![0; divisor.len()];
    for byte in data {
        let factor = byte ^ result[0];
        result.rotate_left(1);
        if let Some(last) = result.last_mut() {
            *last = 0;
        }
        for (result, part) in result.iter_mut().zip(divisor) {
            *result ^= multiply(*part, factor);
        }
    }
    result
}

// Adapted from Kibo UI, <https://github.com/shadcnblocks/kibo>, under the MIT License:
//
// Copyright (c) 2023 — Present shadcnblocks
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to
// deal in the Software without restriction, including without limitation the
// rights to use, copy, modify, merge, publish, distribute, sublicense, and/or
// sell copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in
// all copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
// FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS
// IN THE SOFTWARE.
```
