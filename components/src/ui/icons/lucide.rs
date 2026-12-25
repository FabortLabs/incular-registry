//! Lucide.
//!
//! By Lucide Contributors (<https://github.com/lucide-icons/lucide>).
//! Licence: ISC (<https://github.com/lucide-icons/lucide/blob/main/LICENSE>).

// ISC License
//
// Copyright (c) 2026 Lucide Icons and Contributors
//
// Permission to use, copy, modify, and/or distribute this software for any
// purpose with or without fee is hereby granted, provided that the above
// copyright notice and this permission notice appear in all copies.
//
// THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES
// WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF
// MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR
// ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
// WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN AN
// ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT OF
// OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.
//
// ---
//
// The following Lucide icons are derived from the Feather project:
//
// airplay, alert-circle, alert-octagon, alert-triangle, aperture, arrow-down-circle, arrow-down-left, arrow-down-right, arrow-down, arrow-left-circle, arrow-left, arrow-right-circle, arrow-right, arrow-up-circle, arrow-up-left, arrow-up-right, arrow-up, at-sign, calendar, cast, check, chevron-down, chevron-left, chevron-right, chevron-up, chevrons-down, chevrons-left, chevrons-right, chevrons-up, circle, clipboard, clock, code, columns, command, compass, corner-down-left, corner-down-right, corner-left-down, corner-left-up, corner-right-down, corner-right-up, corner-up-left, corner-up-right, crosshair, database, divide-circle, divide-square, dollar-sign, download, external-link, feather, frown, hash, headphones, help-circle, info, italic, key, layout, life-buoy, link-2, link, loader, lock, log-in, log-out, maximize, meh, minimize, minimize-2, minus-circle, minus-square, minus, monitor, moon, more-horizontal, more-vertical, move, music, navigation-2, navigation, octagon, pause-circle, percent, plus-circle, plus-square, plus, power, radio, rss, search, server, share, shopping-bag, sidebar, smartphone, smile, square, table-2, tablet, target, terminal, trash-2, trash, triangle, tv, type, upload, x-circle, x-octagon, x-square, x, zoom-in, zoom-out
//
// The MIT License (MIT) (for the icons listed above)
//
// Copyright (c) 2013-present Cole Bemis
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in all
// copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
// SOFTWARE.

#![allow(
    clippy::approx_constant,
    clippy::doc_markdown,
    clippy::unreadable_literal,
    clippy::wildcard_imports
)]

use super::super::vector::*;

/// `lucide/accessibility`
#[rustfmt::skip]
pub const ACCESSIBILITY: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m17 4c0 .552-.448 1-1 1-.552 0-1-.448-1-1 0-.552.448-1 1-1 .552 0 1 .448 1 1z", 2.0).round()),
    Part::Line(Line::new("m18 19l1-7-6 1m-8-5l3-3 5.5 3-2.36 3.5m-6.9 3c-.576 1.886.009 3.934 1.495 5.23 1.486 1.296 3.595 1.598 5.385.77", 2.0).round()),
    Part::Line(Line::new("m13.76 17.5c.576-1.886-.009-3.934-1.495-5.23-1.486-1.296-3.595-1.598-5.385-.77", 2.0).round()),
]);

/// `lucide/activity`
#[rustfmt::skip]
pub const ACTIVITY: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m22 12h-2.48c-.898-.002-1.687.595-1.93 1.46l-2.35 8.36c-.031.107-.129.18-.24.18-.111 0-.209-.073-.24-.18l-5.52-19.64c-.031-.107-.129-.18-.24-.18-.111 0-.209.073-.24.18l-2.35 8.36c-.242.861-1.026 1.457-1.92 1.46h-2.49", 2.0).round()),
]);

/// `lucide/align-center`
#[rustfmt::skip]
pub const ALIGN_CENTER: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m17 12h-10m12 6h-14m16-12h-18", 2.0).round()),
]);

/// `lucide/align-left`
#[rustfmt::skip]
pub const ALIGN_LEFT: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m15 12h-12m14 6h-14m18-12h-18", 2.0).round()),
]);

/// `lucide/align-right`
#[rustfmt::skip]
pub const ALIGN_RIGHT: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m21 12h-12m12 6h-14m14-12h-18", 2.0).round()),
]);

/// `lucide/archive`
#[rustfmt::skip]
pub const ARCHIVE: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m3 3h18c.552 0 1 .448 1 1v3c0 .552-.448 1-1 1h-18c-.552 0-1-.448-1-1v-3c0-.552.448-1 1-1z", 2.0).round()),
    Part::Line(Line::new("m4 8v11c0 1.105.895 2 2 2h12c1.105 0 2-.895 2-2v-11m-10 4h4", 2.0).round()),
]);

/// `lucide/arrow-down`
#[rustfmt::skip]
pub const ARROW_DOWN: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m12 5v14m7-7l-7 7-7-7", 2.0).round()),
]);

/// `lucide/arrow-left`
#[rustfmt::skip]
pub const ARROW_LEFT: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m12 19l-7-7 7-7m7 7h-14", 2.0).round()),
]);

/// `lucide/arrow-right`
#[rustfmt::skip]
pub const ARROW_RIGHT: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m5 12h14m-7-7l7 7-7 7", 2.0).round()),
]);

/// `lucide/arrow-up`
#[rustfmt::skip]
pub const ARROW_UP: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m5 12l7-7 7 7m-7 7v-14", 2.0).round()),
]);

/// `lucide/at-sign`
#[rustfmt::skip]
pub const AT_SIGN: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m16 12c0 2.209-1.791 4-4 4-2.209 0-4-1.791-4-4 0-2.209 1.791-4 4-4 2.209 0 4 1.791 4 4z", 2.0).round()),
    Part::Line(Line::new("m16 8v5c0 1.657 1.343 3 3 3 1.657 0 3-1.343 3-3v-1c0-4.638-3.189-8.667-7.702-9.732-4.514-1.066-9.168 1.112-11.242 5.26-2.074 4.148-1.024 9.178 2.537 12.15 3.56 2.971 8.697 3.105 12.407.322", 2.0).round()),
]);

/// `lucide/audio-lines`
#[rustfmt::skip]
pub const AUDIO_LINES: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m2 10v3m4-7v11m4-14v18m4-13v7m4-10v13m4-8v3", 2.0).round()),
]);

/// `lucide/audio-waveform`
#[rustfmt::skip]
pub const AUDIO_WAVEFORM: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m2 13c1.105 0 2-.895 2-2v-4c0-1.105.895-2 2-2 1.105 0 2 .895 2 2v13c0 1.105.895 2 2 2 1.105 0 2-.895 2-2v-16c0-1.105.895-2 2-2 1.105 0 2 .895 2 2v13c0 1.105.895 2 2 2 1.105 0 2-.895 2-2v-4c0-1.105.895-2 2-2", 2.0).round()),
]);

/// `lucide/badge-check`
#[rustfmt::skip]
pub const BADGE_CHECK: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m3.85 8.62c-.297-1.336.111-2.731 1.079-3.698.969-.967 2.365-1.371 3.701-1.072.735-1.15 2.005-1.845 3.37-1.845 1.365 0 2.635.695 3.37 1.845 1.338-.301 2.736.105 3.706 1.074.969.97 1.375 2.368 1.074 3.706 1.15.735 1.845 2.005 1.845 3.37 0 1.365-.695 2.635-1.845 3.37.299 1.336-.105 2.732-1.072 3.701-.967.968-2.362 1.376-3.698 1.079-.734 1.154-2.007 1.853-3.375 1.853-1.368 0-2.641-.699-3.375-1.853-1.336.299-2.732-.105-3.701-1.072-.968-.967-1.376-2.362-1.079-3.698-1.159-.733-1.861-2.009-1.861-3.38 0-1.371.702-2.647 1.861-3.38", 2.0).round()),
    Part::Line(Line::new("m16 9l-5.5 5.5-2.5-2.5", 2.0).round()),
]);

/// `lucide/bell`
#[rustfmt::skip]
pub const BELL: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m10.268 21c.357.619 1.018 1 1.732 1 .714 0 1.375-.381 1.732-1m-10.47-5.674c-.267.293-.336.715-.176 1.077.159.363.518.597.914.597h16c.396 0 .755-.233.915-.595.16-.363.091-.785-.175-1.078-1.33-1.371-2.74-2.828-2.74-7.327 0-3.314-2.686-6-6-6-3.314 0-6 2.686-6 6 0 4.499-1.411 5.956-2.738 7.326", 2.0).round()),
]);

/// `lucide/blocks`
#[rustfmt::skip]
pub const BLOCKS: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m10 22v-15c0-.552-.448-1-1-1h-5c-1.105 0-2 .895-2 2v12c0 1.105.895 2 2 2h12c1.105 0 2-.895 2-2v-5c0-.552-.448-1-1-1h-15", 2.0).round()),
    Part::Line(Line::new("m15 2h6c.552 0 1 .448 1 1v6c0 .552-.448 1-1 1h-6c-.552 0-1-.448-1-1v-6c0-.552.448-1 1-1z", 2.0).round()),
]);

/// `lucide/bluetooth`
#[rustfmt::skip]
pub const BLUETOOTH: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m7 7l10 10-5 5v-20l5 5-10 10", 2.0).round()),
]);

/// `lucide/bold`
#[rustfmt::skip]
pub const BOLD: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m6 12h9c2.209 0 4 1.791 4 4 0 2.209-1.791 4-4 4h-8c-.552 0-1-.448-1-1v-14c0-.552.448-1 1-1h7c2.209 0 4 1.791 4 4 0 2.209-1.791 4-4 4", 2.0).round()),
]);

/// `lucide/bookmark`
#[rustfmt::skip]
pub const BOOKMARK: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m17 3c1.105 0 2 .895 2 2v15c0 .356-.19.686-.498.865-.308.178-.689.18-.998.003l-4.512-2.578c-.615-.351-1.369-.351-1.984 0l-4.512 2.578c-.309.177-.69.175-.998-.003-.308-.179-.498-.509-.498-.865v-15c0-1.105.895-2 2-2z", 2.0).round()),
]);

/// `lucide/book-open`
#[rustfmt::skip]
pub const BOOK_OPEN: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m12 5v16m8.001-2c1.104-.001 1.999-.896 1.999-2v-12c0-1.104-.895-1.999-1.999-2l-4.001.002c-1.573 0-3.055.74-4 1.998-.944-1.259-2.426-2-4-2h-4c-1.105 0-2 .895-2 2v12c0 1.104.895 1.999 1.999 2h4.001c1.574 0 3.056.741 4 2 .944-1.259 2.426-2 4-2z", 2.0).round()),
]);

/// `lucide/bot`
#[rustfmt::skip]
pub const BOT: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m12 8v-4h-4", 2.0).round()),
    Part::Line(Line::new("m6 8h12c1.105 0 2 .895 2 2v8c0 1.105-.895 2-2 2h-12c-1.105 0-2-.895-2-2v-8c0-1.105.895-2 2-2z", 2.0).round()),
    Part::Line(Line::new("m2 14h2m16 0h2m-7-1v2m-6-2v2", 2.0).round()),
]);

/// `lucide/box`
#[rustfmt::skip]
pub const BOX: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m21 8c-.001-.714-.382-1.373-1-1.73l-7-4c-.619-.357-1.381-.357-2 0l-7 4c-.618.357-.999 1.016-1 1.73v8c.001.714.382 1.373 1 1.73l7 4c.619.357 1.381.357 2 0l7-4c.618-.357.999-1.016 1-1.73z", 2.0).round()),
    Part::Line(Line::new("m3.3 7l8.7 5 8.7-5m-8.7 15v-10", 2.0).round()),
]);

/// `lucide/brain`
#[rustfmt::skip]
pub const BRAIN: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m12 18v-13m3 8c-1.777-.519-2.999-2.149-3-4-.001 1.851-1.223 3.481-3 4m8.707-6.706c.531-1.112.328-2.436-.512-3.338-.84-.902-2.146-1.198-3.293-.747-1.147.451-1.902 1.558-1.902 2.791 0-1.233-.755-2.34-1.902-2.791-1.147-.451-2.453-.155-3.293.747-.84.902-1.043 2.226-.512 3.338", 2.0).round()),
    Part::Line(Line::new("m17.996 5.125c1.191.306 2.175 1.143 2.668 2.27.493 1.126.441 2.417-.142 3.5", 2.0).round()),
    Part::Line(Line::new("m18 18c1.811.001 3.397-1.215 3.865-2.965.469-1.749-.296-3.595-1.865-4.5", 2.0).round()),
    Part::Line(Line::new("m19.967 17.482c.191 1.478-.455 2.939-1.677 3.792-1.221.853-2.816.957-4.137.269-1.322-.688-2.151-2.054-2.153-3.544-.002 1.49-.831 2.856-2.153 3.544-1.321.688-2.916.584-4.137-.269-1.222-.853-1.868-2.314-1.677-3.792", 2.0).round()),
    Part::Line(Line::new("m6 18c-1.811.001-3.397-1.215-3.865-2.965-.469-1.749.296-3.595 1.865-4.5", 2.0).round()),
    Part::Line(Line::new("m6.004 5.125c-1.191.306-2.175 1.143-2.668 2.27-.493 1.126-.441 2.417.142 3.5", 2.0).round()),
]);

/// `lucide/briefcase`
#[rustfmt::skip]
pub const BRIEFCASE: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m16 20v-16c0-1.105-.895-2-2-2h-4c-1.105 0-2 .895-2 2v16", 2.0).round()),
    Part::Line(Line::new("m4 6h16c1.105 0 2 .895 2 2v10c0 1.105-.895 2-2 2h-16c-1.105 0-2-.895-2-2v-10c0-1.105.895-2 2-2z", 2.0).round()),
]);

/// `lucide/brush`
#[rustfmt::skip]
pub const BRUSH: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m11 10l3 3m-7.5 8c1.933 0 3.5-1.567 3.5-3.5 0-1.933-1.567-3.5-3.5-3.5-1.933 0-3.5 1.567-3.5 3.5 0 .666-.253 1.306-.708 1.792-.287.286-.373.717-.218 1.091.156.374.521.618.926.617z", 2.0).round()),
    Part::Line(Line::new("m9.969 17.031l11.409-11.407c.829-.829.829-2.173 0-3.002-.829-.829-2.173-.829-3.002 0l-11.409 11.409", 2.0).round()),
]);

/// `lucide/bug`
#[rustfmt::skip]
pub const BUG: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m12 20v-9m2-4c2.209 0 4 1.791 4 4v3c0 3.314-2.686 6-6 6-3.314 0-6-2.686-6-6v-3c0-2.209 1.791-4 4-4zm.12-3.12l1.88-1.88", 2.0).round()),
    Part::Line(Line::new("m21 21c.002-2.137-1.675-3.898-3.81-4m3.81-12c-.002 2.033-1.53 3.741-3.55 3.97m4.55 4.03h-4m-15 8c-.002-2.137 1.675-3.898 3.81-4m-3.81-12c.002 2.033 1.53 3.741 3.55 3.97m-.55 4.03h-4m6-11l1.88 1.88m-.88 3.25v-1.13c0-1.657 1.343-3 3-3 1.657 0 3 1.343 3 3v1.13", 2.0).round()),
]);

/// `lucide/building`
#[rustfmt::skip]
pub const BUILDING: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m12 10h.01m-.01 4h.01m-.01-8h.01m3.99 4h.01m-.01 4h.01m-.01-8h.01m-8.01 4h.01m-.01 4h.01m-.01-8h.01m.99 16v-3c0-.552.448-1 1-1h4c.552 0 1 .448 1 1v3", 2.0).round()),
    Part::Line(Line::new("m6 2h12c1.105 0 2 .895 2 2v16c0 1.105-.895 2-2 2h-12c-1.105 0-2-.895-2-2v-16c0-1.105.895-2 2-2z", 2.0).round()),
]);

/// `lucide/calendar`
#[rustfmt::skip]
pub const CALENDAR: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m8 2v3m8-3v3", 2.0).round()),
    Part::Line(Line::new("m5 3h14c1.105 0 2 .895 2 2v14c0 1.105-.895 2-2 2h-14c-1.105 0-2-.895-2-2v-14c0-1.105.895-2 2-2z", 2.0).round()),
    Part::Line(Line::new("m3 9h18", 2.0).round()),
]);

/// `lucide/calendar-days`
#[rustfmt::skip]
pub const CALENDAR_DAYS: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m8 2v3m8-3v3", 2.0).round()),
    Part::Line(Line::new("m5 3h14c1.105 0 2 .895 2 2v14c0 1.105-.895 2-2 2h-14c-1.105 0-2-.895-2-2v-14c0-1.105.895-2 2-2z", 2.0).round()),
    Part::Line(Line::new("m3 9h18m-13 4h.01m3.99 0h.01m3.99 0h.01m-8.01 4h.01m3.99 0h.01m3.99 0h.01", 2.0).round()),
]);

/// `lucide/calendar-plus`
#[rustfmt::skip]
pub const CALENDAR_PLUS: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m16 18h6m-6-16v3m3 10v6m2-9.5v-6.5c0-1.105-.895-2-2-2h-14c-1.105 0-2 .895-2 2v14c0 1.105.895 2 2 2h8.3m-10.3-12h18m-13-7v3", 2.0).round()),
]);

/// `lucide/camera`
#[rustfmt::skip]
pub const CAMERA: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m13.997 4c.735 0 1.411.403 1.76 1.05l.486.9c.349.647 1.025 1.05 1.76 1.05h1.997c1.105 0 2 .895 2 2v9c0 1.105-.895 2-2 2h-16c-1.105 0-2-.895-2-2v-9c0-1.105.895-2 2-2h1.997c.734 0 1.409-.402 1.759-1.048l.489-.904c.35-.646 1.025-1.048 1.759-1.048z", 2.0).round()),
    Part::Line(Line::new("m15 13c0 1.657-1.343 3-3 3-1.657 0-3-1.343-3-3 0-1.657 1.343-3 3-3 1.657 0 3 1.343 3 3z", 2.0).round()),
]);

/// `lucide/car`
#[rustfmt::skip]
pub const CAR: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m19 17h2c.6 0 1-.4 1-1v-3c0-.9-.7-1.7-1.5-1.9-1.8-.5-4.5-1.1-4.5-1.1 0 0-1.3-1.4-2.2-2.3-.5-.4-1.1-.7-1.8-.7h-7c-.6 0-1.1.4-1.4.9l-1.4 2.9c-.132.386-.2.792-.2 1.2v4c0 .6.4 1 1 1h2", 2.0).round()),
    Part::Line(Line::new("m9 17c0 1.105-.895 2-2 2-1.105 0-2-.895-2-2 0-1.105.895-2 2-2 1.105 0 2 .895 2 2z", 2.0).round()),
    Part::Line(Line::new("m9 17h6", 2.0).round()),
    Part::Line(Line::new("m19 17c0 1.105-.895 2-2 2-1.105 0-2-.895-2-2 0-1.105.895-2 2-2 1.105 0 2 .895 2 2z", 2.0).round()),
]);

/// `lucide/chart-bar`
#[rustfmt::skip]
pub const CHART_BAR: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m3 3v16c0 1.105.895 2 2 2h16m-14-5h8m-8-5h12m-12-5h3", 2.0).round()),
]);

/// `lucide/chart-line`
#[rustfmt::skip]
pub const CHART_LINE: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m3 3v16c0 1.105.895 2 2 2h16", 2.0).round()),
    Part::Line(Line::new("m19 9l-5 5-4-4-3 3", 2.0).round()),
]);

/// `lucide/chart-pie`
#[rustfmt::skip]
pub const CHART_PIE: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m21 12c.552 0 1.005-.449.95-.998-.475-4.733-4.219-8.477-8.953-8.951-.55-.055-.998.398-.998.95v8c0 .552.448 1 1 1z", 2.0).round()),
    Part::Line(Line::new("m21.21 15.89c-1.75 4.139-6.046 6.602-10.502 6.022-4.456-.581-7.978-4.063-8.609-8.512-.632-4.449 1.782-8.773 5.901-10.57", 2.0).round()),
]);

/// `lucide/check`
#[rustfmt::skip]
pub const CHECK: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m20 6l-11 11-5-5", 2.0).round()),
]);

/// `lucide/chevrons-up-down`
#[rustfmt::skip]
pub const CHEVRONS_UP_DOWN: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m7 15l5 5 5-5m-10-6l5-5 5 5", 2.0).round()),
]);

/// `lucide/chevron-down`
#[rustfmt::skip]
pub const CHEVRON_DOWN: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m6 9l6 6 6-6", 2.0).round()),
]);

/// `lucide/chevron-right`
#[rustfmt::skip]
pub const CHEVRON_RIGHT: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m9 18l6-6-6-6", 2.0).round()),
]);

/// `lucide/circle`
#[rustfmt::skip]
pub const CIRCLE: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m22 12c0 5.523-4.477 10-10 10-5.523 0-10-4.477-10-10 0-5.523 4.477-10 10-10 5.523 0 10 4.477 10 10z", 2.0).round()),
]);

/// `lucide/circle-check`
#[rustfmt::skip]
pub const CIRCLE_CHECK: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m22 12c0 5.523-4.477 10-10 10-5.523 0-10-4.477-10-10 0-5.523 4.477-10 10-10 5.523 0 10 4.477 10 10z", 2.0).round()),
    Part::Line(Line::new("m16 9l-5.5 5.5-2.5-2.5", 2.0).round()),
]);

/// `lucide/circle-question-mark`
#[rustfmt::skip]
pub const CIRCLE_QUESTION_MARK: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m22 12c0 5.523-4.477 10-10 10-5.523 0-10-4.477-10-10 0-5.523 4.477-10 10-10 5.523 0 10 4.477 10 10z", 2.0).round()),
    Part::Line(Line::new("m9 9.5c0-1.381 1.343-2.5 3-2.5 1.657 0 3 1.119 3 2.5 0 2-2 2-3 3.5m0 4h.01", 2.0).round()),
]);

/// `lucide/circle-user`
#[rustfmt::skip]
pub const CIRCLE_USER: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m22 12c0 5.523-4.477 10-10 10-5.523 0-10-4.477-10-10 0-5.523 4.477-10 10-10 5.523 0 10 4.477 10 10z", 2.0).round()),
    Part::Line(Line::new("m15 10c0 1.657-1.343 3-3 3-1.657 0-3-1.343-3-3 0-1.657 1.343-3 3-3 1.657 0 3 1.343 3 3z", 2.0).round()),
    Part::Line(Line::new("m7 20.662v-1.662c0-1.105.895-2 2-2h6c1.105 0 2 .895 2 2v1.662", 2.0).round()),
]);

/// `lucide/clipboard`
#[rustfmt::skip]
pub const CLIPBOARD: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m9 2h6c.552 0 1 .448 1 1v2c0 .552-.448 1-1 1h-6c-.552 0-1-.448-1-1v-2c0-.552.448-1 1-1z", 2.0).round()),
    Part::Line(Line::new("m16 4h2c1.105 0 2 .895 2 2v14c0 1.105-.895 2-2 2h-12c-1.105 0-2-.895-2-2v-14c0-1.105.895-2 2-2h2", 2.0).round()),
]);

/// `lucide/clipboard-check`
#[rustfmt::skip]
pub const CLIPBOARD_CHECK: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m9 2h6c.552 0 1 .448 1 1v2c0 .552-.448 1-1 1h-6c-.552 0-1-.448-1-1v-2c0-.552.448-1 1-1z", 2.0).round()),
    Part::Line(Line::new("m16 4h2c1.105 0 2 .895 2 2v14c0 1.105-.895 2-2 2h-12c-1.105 0-2-.895-2-2v-14c0-1.105.895-2 2-2h2", 2.0).round()),
    Part::Line(Line::new("m9 14l2 2 4-4", 2.0).round()),
]);

/// `lucide/clock`
#[rustfmt::skip]
pub const CLOCK: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m22 12c0 5.523-4.477 10-10 10-5.523 0-10-4.477-10-10 0-5.523 4.477-10 10-10 5.523 0 10 4.477 10 10z", 2.0).round()),
    Part::Line(Line::new("m12 6v6l4 2", 2.0).round()),
]);

/// `lucide/cloud`
#[rustfmt::skip]
pub const CLOUD: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m17.5 19h-8.5c-3.604-.001-6.619-2.739-6.966-6.326-.347-3.588 2.087-6.852 5.625-7.544 3.537-.692 7.021 1.416 8.051 4.87h1.79c2.485 0 4.5 2.015 4.5 4.5 0 2.485-2.015 4.5-4.5 4.5", 2.0).round()),
]);

/// `lucide/cloud-upload`
#[rustfmt::skip]
pub const CLOUD_UPLOAD: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m12 13v8m-7-4.25c-2.517-1.756-3.597-4.946-2.664-7.87.933-2.924 3.662-4.899 6.731-4.871 3.069.027 5.762 2.051 6.643 4.991h1.79c2.191.001 4.063 1.58 4.433 3.739.371 2.159-.868 4.272-2.933 5.003", 2.0).round()),
    Part::Line(Line::new("m9 16l3-3 3 3", 2.0).round()),
]);

/// `lucide/code`
#[rustfmt::skip]
pub const CODE: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m16 18l6-6-6-6m-8 0l-6 6 6 6", 2.0).round()),
]);

/// `lucide/coffee`
#[rustfmt::skip]
pub const COFFEE: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m10 2v2m4-2v2m2 4c.552 0 1 .448 1 1v8c0 2.209-1.791 4-4 4h-6c-2.209 0-4-1.791-4-4v-8c0-.552.448-1 1-1h14c2.209 0 4 1.791 4 4 0 2.209-1.791 4-4 4h-1m-11-14v2", 2.0).round()),
]);

/// `lucide/command`
#[rustfmt::skip]
pub const COMMAND: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m15 6v12c0 1.657 1.343 3 3 3 1.657 0 3-1.343 3-3 0-1.657-1.343-3-3-3h-12c-1.657 0-3 1.343-3 3 0 1.657 1.343 3 3 3 1.657 0 3-1.343 3-3v-12c0-1.657-1.343-3-3-3-1.657 0-3 1.343-3 3 0 1.657 1.343 3 3 3h12c1.657 0 3-1.343 3-3 0-1.657-1.343-3-3-3-1.657 0-3 1.343-3 3", 2.0).round()),
]);

/// `lucide/compass`
#[rustfmt::skip]
pub const COMPASS: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m22 12c0 5.523-4.477 10-10 10-5.523 0-10-4.477-10-10 0-5.523 4.477-10 10-10 5.523 0 10 4.477 10 10z", 2.0).round()),
    Part::Line(Line::new("m16.24 7.76l-1.804 5.411c-.199.597-.668 1.066-1.265 1.265l-5.411 1.804 1.804-5.411c.199-.597.668-1.066 1.265-1.265z", 2.0).round()),
]);

/// `lucide/copy`
#[rustfmt::skip]
pub const COPY: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m10 8h10c1.105 0 2 .895 2 2v10c0 1.105-.895 2-2 2h-10c-1.105 0-2-.895-2-2v-10c0-1.105.895-2 2-2z", 2.0).round()),
    Part::Line(Line::new("m4 16c-1.1 0-2-.9-2-2v-10c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2", 2.0).round()),
]);

/// `lucide/cpu`
#[rustfmt::skip]
pub const CPU: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m12 20v2m0-20v2m5 16v2m0-20v2m-15 8h2m-2 5h2m-2-10h2m16 5h2m-2 5h2m-2-10h2m-15 13v2m0-20v2", 2.0).round()),
    Part::Line(Line::new("m6 4h12c1.105 0 2 .895 2 2v12c0 1.105-.895 2-2 2h-12c-1.105 0-2-.895-2-2v-12c0-1.105.895-2 2-2z", 2.0).round()),
    Part::Line(Line::new("m9 8h6c.552 0 1 .448 1 1v6c0 .552-.448 1-1 1h-6c-.552 0-1-.448-1-1v-6c0-.552.448-1 1-1z", 2.0).round()),
]);

/// `lucide/credit-card`
#[rustfmt::skip]
pub const CREDIT_CARD: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m4 5h16c1.105 0 2 .895 2 2v10c0 1.105-.895 2-2 2h-16c-1.105 0-2-.895-2-2v-10c0-1.105.895-2 2-2z", 2.0).round()),
    Part::Line(Line::new("m2 10h20m-16 4h2", 2.0).round()),
]);

/// `lucide/crop`
#[rustfmt::skip]
pub const CROP: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m6 2v14c0 1.105.895 2 2 2h14", 2.0).round()),
    Part::Line(Line::new("m18 22v-14c0-1.105-.895-2-2-2h-14", 2.0).round()),
]);

/// `lucide/crown`
#[rustfmt::skip]
pub const CROWN: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m11.562 3.266c.088-.16.256-.259.438-.259.182 0 .35.099.438.259l2.952 5.604c.143.263.395.448.689.505.293.057.597-.021.827-.211l4.277-3.664c.168-.137.406-.15.588-.031.182.118.267.34.21.55l-2.834 10.246c-.119.431-.509.73-.956.734h-12.381c-.447-.003-.838-.303-.957-.734l-2.833-10.245c-.057-.21.028-.432.21-.55.182-.119.42-.106.588.031l4.276 3.664c.23.19.534.268.827.211.294-.057.546-.242.689-.505zm-6.562 17.734h14", 2.0).round()),
]);

/// `lucide/database`
#[rustfmt::skip]
pub const DATABASE: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m21 5c0 1.657-4.029 3-9 3-4.971 0-9-1.343-9-3 0-1.657 4.029-3 9-3 4.971 0 9 1.343 9 3z", 2.0).round()),
    Part::Line(Line::new("m3 5v14c0 1.657 4.029 3 9 3 4.971 0 9-1.343 9-3v-14", 2.0).round()),
    Part::Line(Line::new("m3 12c0 1.657 4.029 3 9 3 4.971 0 9-1.343 9-3", 2.0).round()),
]);

/// `lucide/dices`
#[rustfmt::skip]
pub const DICES: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m4 10h8c1.105 0 2 .895 2 2v8c0 1.105-.895 2-2 2h-8c-1.105 0-2-.895-2-2v-8c0-1.105.895-2 2-2z", 2.0).round()),
    Part::Line(Line::new("m17.92 14l3.5-3.5c.769-.852.769-2.148 0-3l-5-4.92c-.852-.769-2.148-.769-3 0l-3.42 3.42m-4 12h.01m3.99-4h.01m4.99-8h.01m2.99 3h.01", 2.0).round()),
]);

/// `lucide/download`
#[rustfmt::skip]
pub const DOWNLOAD: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m12 15v-12m9 12v4c0 1.105-.895 2-2 2h-14c-1.105 0-2-.895-2-2v-4", 2.0).round()),
    Part::Line(Line::new("m7 10l5 5 5-5", 2.0).round()),
]);

/// `lucide/ellipsis`
#[rustfmt::skip]
pub const ELLIPSIS: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m13 12c0 .552-.448 1-1 1-.552 0-1-.448-1-1 0-.552.448-1 1-1 .552 0 1 .448 1 1z", 2.0).round()),
    Part::Line(Line::new("m20 12c0 .552-.448 1-1 1-.552 0-1-.448-1-1 0-.552.448-1 1-1 .552 0 1 .448 1 1z", 2.0).round()),
    Part::Line(Line::new("m6 12c0 .552-.448 1-1 1-.552 0-1-.448-1-1 0-.552.448-1 1-1 .552 0 1 .448 1 1z", 2.0).round()),
]);

/// `lucide/external-link`
#[rustfmt::skip]
pub const EXTERNAL_LINK: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m15 3h6v6m-11 5l11-11m-3 10v6c0 1.105-.895 2-2 2h-11c-1.105 0-2-.895-2-2v-11c0-1.105.895-2 2-2h6", 2.0).round()),
]);

/// `lucide/eye`
#[rustfmt::skip]
pub const EYE: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m2.062 12.348c-.083-.225-.083-.471 0-.696 1.66-4.025 5.584-6.651 9.938-6.651 4.354 0 8.278 2.626 9.938 6.651.083.225.083.471 0 .696-1.66 4.025-5.584 6.651-9.938 6.651-4.354 0-8.278-2.626-9.938-6.651", 2.0).round()),
    Part::Line(Line::new("m15 12c0 1.657-1.343 3-3 3-1.657 0-3-1.343-3-3 0-1.657 1.343-3 3-3 1.657 0 3 1.343 3 3z", 2.0).round()),
]);

/// `lucide/file`
#[rustfmt::skip]
pub const FILE: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m6 22c-1.105 0-2-.895-2-2v-16c0-1.105.895-2 2-2h8c.639-.001 1.253.253 1.704.706l3.588 3.588c.454.451.709 1.066.708 1.706v12c0 1.105-.895 2-2 2z", 2.0).round()),
    Part::Line(Line::new("m14 2v5c0 .552.448 1 1 1h5", 2.0).round()),
]);

/// `lucide/file-code`
#[rustfmt::skip]
pub const FILE_CODE: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m6 22c-1.105 0-2-.895-2-2v-16c0-1.105.895-2 2-2h8c.639-.001 1.253.253 1.704.706l3.588 3.588c.454.451.709 1.066.708 1.706v12c0 1.105-.895 2-2 2z", 2.0).round()),
    Part::Line(Line::new("m14 2v5c0 .552.448 1 1 1h5m-10 4.5l-2 2.5 2 2.5m4-5l2 2.5-2 2.5", 2.0).round()),
]);

/// `lucide/file-image`
#[rustfmt::skip]
pub const FILE_IMAGE: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m6 22c-1.105 0-2-.895-2-2v-16c0-1.105.895-2 2-2h8c.639-.001 1.253.253 1.704.706l3.588 3.588c.454.451.709 1.066.708 1.706v12c0 1.105-.895 2-2 2z", 2.0).round()),
    Part::Line(Line::new("m14 2v5c0 .552.448 1 1 1h5", 2.0).round()),
    Part::Line(Line::new("m12 12c0 1.105-.895 2-2 2-1.105 0-2-.895-2-2 0-1.105.895-2 2-2 1.105 0 2 .895 2 2z", 2.0).round()),
    Part::Line(Line::new("m20 17l-1.296-1.296c-.941-.941-2.467-.941-3.408 0l-6.296 6.296", 2.0).round()),
]);

/// `lucide/file-text`
#[rustfmt::skip]
pub const FILE_TEXT: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m6 22c-1.105 0-2-.895-2-2v-16c0-1.105.895-2 2-2h8c.639-.001 1.253.253 1.704.706l3.588 3.588c.454.451.709 1.066.708 1.706v12c0 1.105-.895 2-2 2z", 2.0).round()),
    Part::Line(Line::new("m14 2v5c0 .552.448 1 1 1h5m-10 1h-2m8 4h-8m8 4h-8", 2.0).round()),
]);

/// `lucide/filter`
#[rustfmt::skip]
pub const FILTER: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m22 3h-20l8 9.46v6.54l4 2v-8.54z", 2.0).round()),
]);

/// `lucide/fingerprint-pattern`
#[rustfmt::skip]
pub const FINGERPRINT_PATTERN: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m12 10c-1.105 0-2 .895-2 2 0 1.02-.1 2.51-.26 4m4.26-2.88c0 2.38 0 6.38-1 8.88m4.29-.98c.12-.6.43-2.3.5-3.02m-15.79-6c0-4.304 2.754-8.126 6.838-9.487 4.083-1.361 8.579.044 11.162 3.487m-18 10h.01m19.79 0c.2-2 .131-5.354 0-6", 2.0).round()),
    Part::Line(Line::new("m5 19.5c.5-1.5 1-4.5 1-7.5-.001-.681.114-1.357.34-2m2.31 12c.21-.66.45-1.32.57-2m-.22-13.2c1.857-1.072 4.145-1.072 6.002.001 1.856 1.073 2.999 3.055 2.998 5.199v2", 2.0).round()),
]);

/// `lucide/flag`
#[rustfmt::skip]
pub const FLAG: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m4 22v-18c0-.315.148-.611.4-.8 1.039-.779 2.302-1.2 3.6-1.2 3 0 5 2 7.333 2q2 0 3.067-.8c.303-.227.708-.264 1.047-.094.339.169.553.515.553.894v10c0 .315-.148.611-.4.8-1.039.779-2.302 1.2-3.6 1.2-3 0-5-2-8-2-1.476 0-2.9.544-4 1.528", 2.0).round()),
]);

/// `lucide/flame`
#[rustfmt::skip]
pub const FLAME: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m12 3q1 4 4 6.5 3 2.5 3 5.5c0 3.866-3.134 7-7 7-3.866 0-7-3.134-7-7 0-1.082.351-2.135 1-3 0 1.381 1.119 2.5 2.5 2.5 1.381 0 2.5-1.119 2.5-2.5 0-2-1.5-3-1.5-5q0-2 2.5-4", 2.0).round()),
]);

/// `lucide/folder`
#[rustfmt::skip]
pub const FOLDER: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m20 20c1.105 0 2-.895 2-2v-10c0-1.105-.895-2-2-2h-7.9c-.68.007-1.316-.332-1.69-.9l-.81-1.2c-.37-.562-.997-.9-1.67-.9h-3.93c-1.105 0-2 .895-2 2v13c0 1.105.895 2 2 2z", 2.0).round()),
]);

/// `lucide/folder-plus`
#[rustfmt::skip]
pub const FOLDER_PLUS: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m12 10v6m-3-3h6m5 7c1.105 0 2-.895 2-2v-10c0-1.105-.895-2-2-2h-7.9c-.68.007-1.316-.332-1.69-.9l-.81-1.2c-.37-.562-.997-.9-1.67-.9h-3.93c-1.105 0-2 .895-2 2v13c0 1.105.895 2 2 2z", 2.0).round()),
]);

/// `lucide/forward`
#[rustfmt::skip]
pub const FORWARD: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m15 17l5-5-5-5", 2.0).round()),
    Part::Line(Line::new("m4 18v-2c0-2.209 1.791-4 4-4h12", 2.0).round()),
]);

/// `lucide/frown`
#[rustfmt::skip]
pub const FROWN: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m22 12c0 5.523-4.477 10-10 10-5.523 0-10-4.477-10-10 0-5.523 4.477-10 10-10 5.523 0 10 4.477 10 10z", 2.0).round()),
    Part::Line(Line::new("m16 16c0 0-1.5-2-4-2-2.5 0-4 2-4 2m1-7h.01m5.99 0h.01", 2.0).round()),
]);

/// `lucide/gallery-vertical-end`
#[rustfmt::skip]
pub const GALLERY_VERTICAL_END: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m7 2h10m-12 4h14", 2.0).round()),
    Part::Line(Line::new("m5 10h14c1.105 0 2 .895 2 2v8c0 1.105-.895 2-2 2h-14c-1.105 0-2-.895-2-2v-8c0-1.105.895-2 2-2z", 2.0).round()),
]);

/// `lucide/gamepad-2`
#[rustfmt::skip]
pub const GAMEPAD_2: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m6 11h4m-2-2v4m7-1h.01m2.99-2h.01m-.69-5h-10.64c-2.05 0-3.768 1.551-3.978 3.59l-.017.152c-.081.674-.685 5.714-.685 7.258 0 1.657 1.343 3 3 3 1 0 1.5-.5 2-1l1.414-1.414c.375-.375.884-.586 1.414-.586h4.344c.53 0 1.039.211 1.414.586l1.414 1.414c.5.5 1 1 2 1 1.657 0 3-1.343 3-3 0-1.545-.604-6.584-.685-7.258q-.01-.075-.017-.151c-.21-2.04-1.928-3.59-3.978-3.591", 2.0).round()),
]);

/// `lucide/gauge`
#[rustfmt::skip]
pub const GAUGE: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m12 14l4-4m-12.66 9c-2.427-4.203-1.486-9.541 2.232-12.661 3.718-3.119 9.138-3.119 12.856 0 3.718 3.12 4.659 8.458 2.232 12.661", 2.0).round()),
]);

/// `lucide/gift`
#[rustfmt::skip]
pub const GIFT: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m12 7v14m8-10v8c0 1.105-.895 2-2 2h-12c-1.105 0-2-.895-2-2v-8m3.5-4c-1.381 0-2.5-1.119-2.5-2.5 0-1.381 1.119-2.5 2.5-2.5 1.974-.034 3.76 1.949 4.5 5 .74-3.051 2.526-5.034 4.5-5 1.381 0 2.5 1.119 2.5 2.5 0 1.381-1.119 2.5-2.5 2.5", 2.0).round()),
    Part::Line(Line::new("m4 7h16c.552 0 1 .448 1 1v2c0 .552-.448 1-1 1h-16c-.552 0-1-.448-1-1v-2c0-.552.448-1 1-1z", 2.0).round()),
]);

/// `lucide/git-branch`
#[rustfmt::skip]
pub const GIT_BRANCH: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m15 6c-4.971 0-9 4.029-9 9v-12", 2.0).round()),
    Part::Line(Line::new("m21 6c0 1.657-1.343 3-3 3-1.657 0-3-1.343-3-3 0-1.657 1.343-3 3-3 1.657 0 3 1.343 3 3z", 2.0).round()),
    Part::Line(Line::new("m9 18c0 1.657-1.343 3-3 3-1.657 0-3-1.343-3-3 0-1.657 1.343-3 3-3 1.657 0 3 1.343 3 3z", 2.0).round()),
]);

/// `lucide/git-commit-horizontal`
#[rustfmt::skip]
pub const GIT_COMMIT_HORIZONTAL: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m15 12c0 1.657-1.343 3-3 3-1.657 0-3-1.343-3-3 0-1.657 1.343-3 3-3 1.657 0 3 1.343 3 3z", 2.0).round()),
    Part::Line(Line::new("m3 12h6m6 0h6", 2.0).round()),
]);

/// `lucide/globe`
#[rustfmt::skip]
pub const GLOBE: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m22 12c0 5.523-4.477 10-10 10-5.523 0-10-4.477-10-10 0-5.523 4.477-10 10-10 5.523 0 10 4.477 10 10z", 2.0).round()),
    Part::Line(Line::new("m12 2c-5.333 5.6-5.333 14.4 0 20 5.333-5.6 5.333-14.4 0-20m-10 10h20", 2.0).round()),
]);

/// `lucide/graduation-cap`
#[rustfmt::skip]
pub const GRADUATION_CAP: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m21.42 10.922c.366-.161.6-.525.596-.925-.004-.4-.246-.759-.615-.913l-8.571-3.904c-.527-.24-1.133-.24-1.66 0l-8.57 3.9c-.364.159-.599.519-.599.916 0 .397.235.757.599.916l8.57 3.908c.527.24 1.133.24 1.66 0zm.58-.922v6", 2.0).round()),
    Part::Line(Line::new("m6 12.5v3.5c0 1.657 2.686 3 6 3 3.314 0 6-1.343 6-3v-3.5", 2.0).round()),
]);

/// `lucide/grid-2x2`
#[rustfmt::skip]
pub const GRID_2X2: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m12 3v18m-9-9h18", 2.0).round()),
    Part::Line(Line::new("m5 3h14c1.105 0 2 .895 2 2v14c0 1.105-.895 2-2 2h-14c-1.105 0-2-.895-2-2v-14c0-1.105.895-2 2-2z", 2.0).round()),
]);

/// `lucide/grip-vertical`
#[rustfmt::skip]
pub const GRIP_VERTICAL: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m10 12c0 .552-.448 1-1 1-.552 0-1-.448-1-1 0-.552.448-1 1-1 .552 0 1 .448 1 1z", 2.0).round()),
    Part::Line(Line::new("m10 5c0 .552-.448 1-1 1-.552 0-1-.448-1-1 0-.552.448-1 1-1 .552 0 1 .448 1 1z", 2.0).round()),
    Part::Line(Line::new("m10 19c0 .552-.448 1-1 1-.552 0-1-.448-1-1 0-.552.448-1 1-1 .552 0 1 .448 1 1z", 2.0).round()),
    Part::Line(Line::new("m16 12c0 .552-.448 1-1 1-.552 0-1-.448-1-1 0-.552.448-1 1-1 .552 0 1 .448 1 1z", 2.0).round()),
    Part::Line(Line::new("m16 5c0 .552-.448 1-1 1-.552 0-1-.448-1-1 0-.552.448-1 1-1 .552 0 1 .448 1 1z", 2.0).round()),
    Part::Line(Line::new("m16 19c0 .552-.448 1-1 1-.552 0-1-.448-1-1 0-.552.448-1 1-1 .552 0 1 .448 1 1z", 2.0).round()),
]);

/// `lucide/hand`
#[rustfmt::skip]
pub const HAND: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m18 11v-5c0-1.105-.895-2-2-2-1.105 0-2 .895-2 2m0 4v-6c0-1.105-.895-2-2-2-1.105 0-2 .895-2 2v2m0 4.5v-4.5c0-1.105-.895-2-2-2-1.105 0-2 .895-2 2v8", 2.0).round()),
    Part::Line(Line::new("m18 8c0-1.105.895-2 2-2 1.105 0 2 .895 2 2v6c0 4.418-3.582 8-8 8h-2c-2.8 0-4.5-.86-5.99-2.34l-3.6-3.6c-.715-.791-.683-2.004.073-2.757.755-.753 1.968-.78 2.757-.063l1.76 1.76", 2.0).round()),
]);

/// `lucide/hash`
#[rustfmt::skip]
pub const HASH: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m4 9h16m-16 6h16m-10-12l-2 18m8-18l-2 18", 2.0).round()),
]);

/// `lucide/headphones`
#[rustfmt::skip]
pub const HEADPHONES: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m3 14h3c1.105 0 2 .895 2 2v3c0 1.105-.895 2-2 2h-1c-1.105 0-2-.895-2-2v-7c0-4.971 4.029-9 9-9 4.971 0 9 4.029 9 9v7c0 1.105-.895 2-2 2h-1c-1.105 0-2-.895-2-2v-3c0-1.105.895-2 2-2h3", 2.0).round()),
]);

/// `lucide/heart`
#[rustfmt::skip]
pub const HEART: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m2 9.5c0-2.278 1.404-4.32 3.532-5.136 2.127-.815 4.536-.234 6.059 1.46.106.113.254.177.409.177.155 0 .303-.064.409-.177 1.518-1.706 3.934-2.294 6.066-1.477 2.132.818 3.536 2.87 3.525 5.153 0 2.29-1.5 4-3 5.5l-5.492 5.313c-.377.433-.922.683-1.496.687-.574.003-1.122-.24-1.504-.668l-5.508-5.332c-1.5-1.5-3-3.2-3-5.5", 2.0).round()),
]);

/// `lucide/hexagon`
#[rustfmt::skip]
pub const HEXAGON: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m21 16v-8c-.001-.714-.382-1.373-1-1.73l-7-4c-.619-.357-1.381-.357-2 0l-7 4c-.618.357-.999 1.016-1 1.73v8c.001.714.382 1.373 1 1.73l7 4c.619.357 1.381.357 2 0l7-4c.618-.357.999-1.016 1-1.73", 2.0).round()),
]);

/// `lucide/hotel`
#[rustfmt::skip]
pub const HOTEL: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m10 22v-6.57m2-4.43h.01m-.01-4h.01m1.99 8.43v6.57m1-6c-1.778-1.333-4.222-1.333-6 0m7-5h.01m-.01-4h.01m-8.01 4h.01m-.01-4h.01", 2.0).round()),
    Part::Line(Line::new("m6 2h12c1.105 0 2 .895 2 2v16c0 1.105-.895 2-2 2h-12c-1.105 0-2-.895-2-2v-16c0-1.105.895-2 2-2z", 2.0).round()),
]);

/// `lucide/hourglass`
#[rustfmt::skip]
pub const HOURGLASS: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m5 22h14m-14-20h14m-2 20v-4.172c0-.53-.211-1.039-.586-1.414l-4.414-4.414-4.414 4.414c-.375.375-.586.884-.586 1.414v4.172m0-20v4.172c0 .53.211 1.039.586 1.414l4.414 4.414 4.414-4.414c.375-.375.586-.884.586-1.414v-4.172", 2.0).round()),
]);

/// `lucide/house`
#[rustfmt::skip]
pub const HOUSE: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m15 21v-8c0-.552-.448-1-1-1h-4c-.552 0-1 .448-1 1v8", 2.0).round()),
    Part::Line(Line::new("m3 10c0-.589.259-1.148.709-1.528l7-6c.745-.63 1.837-.63 2.582 0l7 6c.45.38.709.939.709 1.528v9c0 1.105-.895 2-2 2h-14c-1.105 0-2-.895-2-2z", 2.0).round()),
]);

/// `lucide/image`
#[rustfmt::skip]
pub const IMAGE: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m5 3h14c1.105 0 2 .895 2 2v14c0 1.105-.895 2-2 2h-14c-1.105 0-2-.895-2-2v-14c0-1.105.895-2 2-2z", 2.0).round()),
    Part::Line(Line::new("m11 9c0 1.105-.895 2-2 2-1.105 0-2-.895-2-2 0-1.105.895-2 2-2 1.105 0 2 .895 2 2z", 2.0).round()),
    Part::Line(Line::new("m21 15l-3.086-3.086c-.781-.781-2.047-.781-2.828 0l-9.086 9.086", 2.0).round()),
]);

/// `lucide/inbox`
#[rustfmt::skip]
pub const INBOX: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m22 12h-6l-2 3h-4l-2-3h-6", 2.0).round()),
    Part::Line(Line::new("m5.45 5.11l-3.45 6.89v6c0 1.105.895 2 2 2h16c1.105 0 2-.895 2-2v-6l-3.45-6.89c-.338-.68-1.031-1.11-1.79-1.11h-9.52c-.759 0-1.452.43-1.79 1.11", 2.0).round()),
]);

/// `lucide/info`
#[rustfmt::skip]
pub const INFO: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m22 12c0 5.523-4.477 10-10 10-5.523 0-10-4.477-10-10 0-5.523 4.477-10 10-10 5.523 0 10 4.477 10 10z", 2.0).round()),
    Part::Line(Line::new("m12 16v-4m0-4h.01", 2.0).round()),
]);

/// `lucide/italic`
#[rustfmt::skip]
pub const ITALIC: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m19 4h-9m4 16h-9m10-16l-6 16", 2.0).round()),
]);

/// `lucide/key`
#[rustfmt::skip]
pub const KEY: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m2 21l9.6-9.6m-4.1 4.1l2.3 2.3c.381.389.381 1.011 0 1.4l-2.1 2.1c-.389.381-1.011.381-1.4 0l-2.3-2.3", 2.0).round()),
    Part::Line(Line::new("m21 7.5c0 3.038-2.462 5.5-5.5 5.5-3.038 0-5.5-2.462-5.5-5.5 0-3.038 2.462-5.5 5.5-5.5 3.038 0 5.5 2.462 5.5 5.5z", 2.0).round()),
]);

/// `lucide/languages`
#[rustfmt::skip]
pub const LANGUAGES: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m5 8l6 6m-7 0l6-6 2-3m-10 0h12m-7-3h1m14 20l-5-10-5 10m2-4h6", 2.0).round()),
]);

/// `lucide/laptop`
#[rustfmt::skip]
pub const LAPTOP: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m18 5c1.105 0 2 .895 2 2v8.526c0 .311.072.619.212.897l1.068 2.127c.157.311.14.681-.043.977-.184.296-.509.475-.857.473h-16.76c-.348.002-.673-.177-.857-.473-.183-.296-.2-.666-.043-.977l1.068-2.127c.14-.278.212-.586.212-.897v-8.526c0-1.105.895-2 2-2zm2.054 10.987h-16.108", 2.0).round()),
]);

/// `lucide/layers`
#[rustfmt::skip]
pub const LAYERS: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m12.83 2.18c-.527-.24-1.133-.24-1.66 0l-8.57 3.9c-.363.16-.597.519-.597.915 0 .396.234.755.597.915l8.58 3.91c.527.24 1.133.24 1.66 0l8.58-3.9c.363-.16.597-.519.597-.915 0-.396-.234-.755-.597-.915z", 2.0).round()),
    Part::Line(Line::new("m2 12c-.001.391.226.746.58.91l8.6 3.91c.524.237 1.126.237 1.65 0l8.58-3.9c.362-.163.593-.523.59-.92", 2.0).round()),
    Part::Line(Line::new("m2 17c-.001.391.226.746.58.91l8.6 3.91c.524.237 1.126.237 1.65 0l8.58-3.9c.362-.163.593-.523.59-.92", 2.0).round()),
]);

/// `lucide/layout-dashboard`
#[rustfmt::skip]
pub const LAYOUT_DASHBOARD: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m4 3h5c.552 0 1 .448 1 1v7c0 .552-.448 1-1 1h-5c-.552 0-1-.448-1-1v-7c0-.552.448-1 1-1z", 2.0).round()),
    Part::Line(Line::new("m15 3h5c.552 0 1 .448 1 1v3c0 .552-.448 1-1 1h-5c-.552 0-1-.448-1-1v-3c0-.552.448-1 1-1z", 2.0).round()),
    Part::Line(Line::new("m15 12h5c.552 0 1 .448 1 1v7c0 .552-.448 1-1 1h-5c-.552 0-1-.448-1-1v-7c0-.552.448-1 1-1z", 2.0).round()),
    Part::Line(Line::new("m4 16h5c.552 0 1 .448 1 1v3c0 .552-.448 1-1 1h-5c-.552 0-1-.448-1-1v-3c0-.552.448-1 1-1z", 2.0).round()),
]);

/// `lucide/leaf`
#[rustfmt::skip]
pub const LEAF: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m11 20c5.523 0 10-4.477 10-10 .001-2.464-.349-4.916-1.04-7.281-.106-.362-.407-.633-.778-.702-.37-.069-.748.077-.977.377-2.372 3.106-5.205 3.106-8.405 3.706-3.589.613-6.108 3.875-5.795 7.502.313 3.627 3.354 6.409 6.995 6.398", 2.0).round()),
    Part::Line(Line::new("m2 21c-.001-1.953 1.136-3.728 2.911-4.544 2.702-1.244 3.44-1.216 6.089-3.456", 2.0).round()),
]);

/// `lucide/life-buoy`
#[rustfmt::skip]
pub const LIFE_BUOY: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m22 12c0 5.523-4.477 10-10 10-5.523 0-10-4.477-10-10 0-5.523 4.477-10 10-10 5.523 0 10 4.477 10 10z", 2.0).round()),
    Part::Line(Line::new("m4.93 4.93l4.24 4.24m5.66 0l4.24-4.24m-4.24 9.9l4.24 4.24m-9.9-4.24l-4.24 4.24", 2.0).round()),
    Part::Line(Line::new("m16 12c0 2.209-1.791 4-4 4-2.209 0-4-1.791-4-4 0-2.209 1.791-4 4-4 2.209 0 4 1.791 4 4z", 2.0).round()),
]);

/// `lucide/link`
#[rustfmt::skip]
pub const LINK: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m11 6l1.5-1.5c1.436-1.344 3.527-1.722 5.342-.964 1.815.757 3.018 2.508 3.073 4.474.001 1.303-.507 2.556-1.415 3.49l-1.5 1.5m-5 5l-1.5 1.5c-1.436 1.344-3.527 1.722-5.342.964-1.815-.757-3.018-2.508-3.073-4.474-.001-1.303.507-2.556 1.415-3.49l1.5-1.5m3 4l6-6", 2.0).round()),
]);

/// `lucide/list`
#[rustfmt::skip]
pub const LIST: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m3 5h.01m-.01 7h.01m-.01 7h.01m4.99-14h13m-13 7h13m-13 7h13", 2.0).round()),
]);

/// `lucide/list-ordered`
#[rustfmt::skip]
pub const LIST_ORDERED: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m11 5h10m-10 7h10m-10 7h10m-17-15h1v5m-1 0h2m.5 11h-3.1c0-1 2.6-1.925 2.6-3.5 0-.617-.378-1.171-.952-1.397-.575-.225-1.228-.076-1.648.377", 2.0).round()),
]);

/// `lucide/list-todo`
#[rustfmt::skip]
pub const LIST_TODO: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m13 5h8m-8 7h8m-8 7h8m-18-2l2 2 4-4", 2.0).round()),
    Part::Line(Line::new("m4 4h4c.552 0 1 .448 1 1v4c0 .552-.448 1-1 1h-4c-.552 0-1-.448-1-1v-4c0-.552.448-1 1-1z", 2.0).round()),
]);

/// `lucide/loader-circle`
#[rustfmt::skip]
pub const LOADER_CIRCLE: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m21 12c0 3.899-2.511 7.354-6.219 8.559-3.708 1.205-7.771-.115-10.062-3.269-2.292-3.155-2.292-7.426 0-10.581 2.292-3.154 6.354-4.474 10.062-3.269", 2.0).round()),
]);

/// `lucide/lock`
#[rustfmt::skip]
pub const LOCK: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m5 11h14c1.105 0 2 .895 2 2v7c0 1.105-.895 2-2 2h-14c-1.105 0-2-.895-2-2v-7c0-1.105.895-2 2-2z", 2.0).round()),
    Part::Line(Line::new("m7 11v-4c0-2.761 2.239-5 5-5 2.761 0 5 2.239 5 5v4", 2.0).round()),
]);

/// `lucide/log-in`
#[rustfmt::skip]
pub const LOG_IN: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m10 17l5-5-5-5m5 5h-12m12-9h4c1.105 0 2 .895 2 2v14c0 1.105-.895 2-2 2h-4", 2.0).round()),
]);

/// `lucide/log-out`
#[rustfmt::skip]
pub const LOG_OUT: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m16 17l5-5-5-5m5 5h-12m0 9h-4c-1.105 0-2-.895-2-2v-14c0-1.105.895-2 2-2h4", 2.0).round()),
]);

/// `lucide/mail`
#[rustfmt::skip]
pub const MAIL: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m22 7l-8.991 5.727c-.621.361-1.388.361-2.009 0l-9-5.727", 2.0).round()),
    Part::Line(Line::new("m4 4h16c1.105 0 2 .895 2 2v12c0 1.105-.895 2-2 2h-16c-1.105 0-2-.895-2-2v-12c0-1.105.895-2 2-2z", 2.0).round()),
]);

/// `lucide/map`
#[rustfmt::skip]
pub const MAP: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m14.106 5.553c.563.281 1.225.281 1.788 0l3.659-1.83c.31-.155.679-.138.973.044.295.183.475.505.474.852v12.764c0 .379-.214.725-.553.894l-4.553 2.277c-.563.281-1.225.281-1.788 0l-4.212-2.106c-.563-.281-1.225-.281-1.788 0l-3.659 1.83c-.31.155-.679.138-.974-.045-.295-.182-.474-.505-.473-.852v-12.763c0-.379.214-.725.553-.894l4.553-2.277c.563-.281 1.225-.281 1.788 0zm.894.211v15m-6-17.528v15", 2.0).round()),
]);

/// `lucide/map-pin`
#[rustfmt::skip]
pub const MAP_PIN: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m20 10c0 4.993-5.539 10.193-7.399 11.799-.356.268-.846.268-1.202 0-1.86-1.606-7.399-6.806-7.399-11.799 0-4.418 3.582-8 8-8 4.418 0 8 3.582 8 8", 2.0).round()),
    Part::Line(Line::new("m15 10c0 1.657-1.343 3-3 3-1.657 0-3-1.343-3-3 0-1.657 1.343-3 3-3 1.657 0 3 1.343 3 3z", 2.0).round()),
]);

/// `lucide/maximize`
#[rustfmt::skip]
pub const MAXIMIZE: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m8 3h-3c-1.105 0-2 .895-2 2v3m18 0v-3c0-1.105-.895-2-2-2h-3m-13 13v3c0 1.105.895 2 2 2h3m8 0h3c1.105 0 2-.895 2-2v-3", 2.0).round()),
]);

/// `lucide/meh`
#[rustfmt::skip]
pub const MEH: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m22 12c0 5.523-4.477 10-10 10-5.523 0-10-4.477-10-10 0-5.523 4.477-10 10-10 5.523 0 10 4.477 10 10z", 2.0).round()),
    Part::Line(Line::new("m8 15h8m-7-6h.01m5.99 0h.01", 2.0).round()),
]);

/// `lucide/message-circle`
#[rustfmt::skip]
pub const MESSAGE_CIRCLE: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m2.992 16.342c.147.371.18.777.094 1.167l-1.065 3.29c-.07.339.041.69.293.928.251.238.608.329.943.24l3.413-.998c.368-.073.749-.041 1.099.092 4.409 2.059 9.659.646 12.439-3.348 2.779-3.993 2.281-9.407-1.18-12.827-3.461-3.419-8.881-3.851-12.841-1.023-3.959 2.829-5.307 8.096-3.195 12.479", 2.0).round()),
]);

/// `lucide/message-circle-question-mark`
#[rustfmt::skip]
pub const MESSAGE_CIRCLE_QUESTION_MARK: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m2.992 16.342c.147.371.18.777.094 1.167l-1.065 3.29c-.07.339.041.69.293.928.251.238.608.329.943.24l3.413-.998c.368-.073.749-.041 1.099.092 4.409 2.059 9.659.646 12.439-3.348 2.779-3.993 2.281-9.407-1.18-12.827-3.461-3.419-8.881-3.851-12.841-1.023-3.959 2.829-5.307 8.096-3.195 12.479", 2.0).round()),
    Part::Line(Line::new("m9 9.5c0-1.381 1.343-2.5 3-2.5 1.657 0 3 1.119 3 2.5 0 2-2 2-3 3.5m0 4h.01", 2.0).round()),
]);

/// `lucide/message-square`
#[rustfmt::skip]
pub const MESSAGE_SQUARE: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m22 17c0 1.105-.895 2-2 2h-13.172c-.53 0-1.039.211-1.414.586l-2.202 2.202c-.203.203-.508.264-.774.154-.265-.11-.438-.369-.438-.656v-16.286c0-1.105.895-2 2-2h16c1.105 0 2 .895 2 2z", 2.0).round()),
]);

/// `lucide/message-square-text`
#[rustfmt::skip]
pub const MESSAGE_SQUARE_TEXT: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m22 17c0 1.105-.895 2-2 2h-13.172c-.53 0-1.039.211-1.414.586l-2.202 2.202c-.203.203-.508.264-.774.154-.265-.11-.438-.369-.438-.656v-16.286c0-1.105.895-2 2-2h16c1.105 0 2 .895 2 2zm-15-6h10m-10 4h6m-6-8h8", 2.0).round()),
]);

/// `lucide/mic`
#[rustfmt::skip]
pub const MIC: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m12 19v3m7-12v2c0 3.866-3.134 7-7 7-3.866 0-7-3.134-7-7v-2", 2.0).round()),
    Part::Line(Line::new("m12 2h0c1.657 0 3 1.343 3 3v7c0 1.657-1.343 3-3 3h0c-1.657 0-3-1.343-3-3v-7c0-1.657 1.343-3 3-3z", 2.0).round()),
]);

/// `lucide/minimize`
#[rustfmt::skip]
pub const MINIMIZE: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m8 3v3c0 1.105-.895 2-2 2h-3m18 0h-3c-1.105 0-2-.895-2-2v-3m-13 13h3c1.105 0 2 .895 2 2v3m8 0v-3c0-1.105.895-2 2-2h3", 2.0).round()),
]);

/// `lucide/monitor`
#[rustfmt::skip]
pub const MONITOR: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m4 3h16c1.105 0 2 .895 2 2v10c0 1.105-.895 2-2 2h-16c-1.105 0-2-.895-2-2v-10c0-1.105.895-2 2-2z", 2.0).round()),
    Part::Line(Line::new("m8 21h8m-4-4v4", 2.0).round()),
]);

/// `lucide/moon`
#[rustfmt::skip]
pub const MOON: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m20.985 12.486c-.261 4.837-4.305 8.6-9.148 8.513-4.844-.086-8.75-3.992-8.837-8.836-.088-4.843 3.675-8.887 8.512-9.149.405-.022.617.46.402.803-1.481 2.369-1.13 5.447.845 7.423 1.976 1.975 5.054 2.326 7.423.845.344-.215.825-.004.803.401", 2.0).round()),
]);

/// `lucide/mouse-pointer-2`
#[rustfmt::skip]
pub const MOUSE_POINTER_2: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m13.97 15.76c.303-.837.963-1.497 1.8-1.8l5.71-2.08c.337-.185.537-.548.516-.931-.021-.384-.261-.722-.616-.869l-17-7c-.371-.149-.796-.062-1.079.221-.283.283-.37.708-.221 1.079l7 17c.159.379.533.622.944.613.41-.009.774-.268.916-.653z", 2.0).round()),
]);

/// `lucide/move`
#[rustfmt::skip]
pub const MOVE: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m12 2v20m3-3l-3 3-3-3m10-10l3 3-3 3m-17-3h20m-17-3l-3 3 3 3m4-10l3-3 3 3", 2.0).round()),
]);

/// `lucide/music`
#[rustfmt::skip]
pub const MUSIC: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m9 18v-13l12-2v13", 2.0).round()),
    Part::Line(Line::new("m9 18c0 1.657-1.343 3-3 3-1.657 0-3-1.343-3-3 0-1.657 1.343-3 3-3 1.657 0 3 1.343 3 3z", 2.0).round()),
    Part::Line(Line::new("m21 16c0 1.657-1.343 3-3 3-1.657 0-3-1.343-3-3 0-1.657 1.343-3 3-3 1.657 0 3 1.343 3 3z", 2.0).round()),
]);

/// `lucide/navigation`
#[rustfmt::skip]
pub const NAVIGATION: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m10.03 15.76c-.303-.837-.963-1.497-1.8-1.8l-5.71-2.08c-.337-.185-.537-.548-.516-.931.021-.384.261-.722.616-.869l17-7c.371-.149.796-.062 1.079.221.283.283.37.708.221 1.079l-7 17c-.159.379-.533.622-.944.613-.41-.009-.774-.268-.916-.653z", 2.0).round()),
]);

/// `lucide/newspaper`
#[rustfmt::skip]
pub const NEWSPAPER: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m15 18h-5m8-4h-8m-6 8h16c1.105 0 2-.895 2-2v-16c0-1.105-.895-2-2-2h-12c-1.105 0-2 .895-2 2v16c0 1.105-.895 2-2 2-1.105 0-2-.895-2-2v-9c0-1.105.895-2 2-2h2", 2.0).round()),
    Part::Line(Line::new("m11 6h6c.552 0 1 .448 1 1v2c0 .552-.448 1-1 1h-6c-.552 0-1-.448-1-1v-2c0-.552.448-1 1-1z", 2.0).round()),
]);

/// `lucide/package`
#[rustfmt::skip]
pub const PACKAGE: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m11 21.73c.619.357 1.381.357 2 0l7-4c.618-.357.999-1.016 1-1.73v-8c-.001-.714-.382-1.373-1-1.73l-7-4c-.619-.357-1.381-.357-2 0l-7 4c-.618.357-.999 1.016-1 1.73v8c.001.714.382 1.373 1 1.73zm1 .27v-10", 2.0).round()),
    Part::Line(Line::new("m3.29 7l8.71 5 8.71-5m-13.21-2.73l9 5.15", 2.0).round()),
]);

/// `lucide/paintbrush`
#[rustfmt::skip]
pub const PAINTBRUSH: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m14.622 17.897l-10.68-2.913m14.434-12.362c.829-.829 2.173-.829 3.002 0 .829.829.829 2.173 0 3.002l-4.018 4.019c-.195.195-.195.512 0 .707l.944.944c.941.941.941 2.467 0 3.408l-.944.944c-.195.195-.512.195-.707 0l-8.299-8.298c-.195-.195-.195-.512 0-.707l.944-.944c.941-.941 2.467-.941 3.408 0l.944.944c.195.195.512.195.707 0zm-9.376 5.378c-1.804 2.71-3.97 3.46-6.583 3.948-.176.032-.323.155-.385.323-.062.169-.03.357.083.496l7.32 8.883c.305.324.789.408 1.185.204 2.115-1.449 5.38-5.062 5.38-6.854", 2.0).round()),
]);

/// `lucide/palette`
#[rustfmt::skip]
pub const PALETTE: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m12 22c-5.523 0-10-4.477-10-10 0-5.523 4.477-10 10-10 5.523 0 10 4.029 10 9 0 2.761-2.239 5-5 5h-2.25c-.663 0-1.269.375-1.565.967-.297.593-.233 1.303.165 1.833l.3.4c.398.53.462 1.24.165 1.833-.296.592-.902.967-1.565.967z", 2.0).round()),
    Part::Fill(Fill::new("m14 6.5c0 .276-.224.5-.5.5-.276 0-.5-.224-.5-.5 0-.276.224-.5.5-.5.276 0 .5.224.5.5z")),
    Part::Line(Line::new("m14 6.5c0 .276-.224.5-.5.5-.276 0-.5-.224-.5-.5 0-.276.224-.5.5-.5.276 0 .5.224.5.5z", 2.0).round()),
    Part::Fill(Fill::new("m18 10.5c0 .276-.224.5-.5.5-.276 0-.5-.224-.5-.5 0-.276.224-.5.5-.5.276 0 .5.224.5.5z")),
    Part::Line(Line::new("m18 10.5c0 .276-.224.5-.5.5-.276 0-.5-.224-.5-.5 0-.276.224-.5.5-.5.276 0 .5.224.5.5z", 2.0).round()),
    Part::Fill(Fill::new("m7 12.5c0 .276-.224.5-.5.5-.276 0-.5-.224-.5-.5 0-.276.224-.5.5-.5.276 0 .5.224.5.5z")),
    Part::Line(Line::new("m7 12.5c0 .276-.224.5-.5.5-.276 0-.5-.224-.5-.5 0-.276.224-.5.5-.5.276 0 .5.224.5.5z", 2.0).round()),
    Part::Fill(Fill::new("m9 7.5c0 .276-.224.5-.5.5-.276 0-.5-.224-.5-.5 0-.276.224-.5.5-.5.276 0 .5.224.5.5z")),
    Part::Line(Line::new("m9 7.5c0 .276-.224.5-.5.5-.276 0-.5-.224-.5-.5 0-.276.224-.5.5-.5.276 0 .5.224.5.5z", 2.0).round()),
]);

/// `lucide/panels-top-left`
#[rustfmt::skip]
pub const PANELS_TOP_LEFT: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m5 3h14c1.105 0 2 .895 2 2v14c0 1.105-.895 2-2 2h-14c-1.105 0-2-.895-2-2v-14c0-1.105.895-2 2-2z", 2.0).round()),
    Part::Line(Line::new("m3 9h18m-12 12v-12", 2.0).round()),
]);

/// `lucide/panel-left`
#[rustfmt::skip]
pub const PANEL_LEFT: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m5 3h14c1.105 0 2 .895 2 2v14c0 1.105-.895 2-2 2h-14c-1.105 0-2-.895-2-2v-14c0-1.105.895-2 2-2z", 2.0).round()),
    Part::Line(Line::new("m9 3v18", 2.0).round()),
]);

/// `lucide/panel-left-close`
#[rustfmt::skip]
pub const PANEL_LEFT_CLOSE: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m5 3h14c1.105 0 2 .895 2 2v14c0 1.105-.895 2-2 2h-14c-1.105 0-2-.895-2-2v-14c0-1.105.895-2 2-2z", 2.0).round()),
    Part::Line(Line::new("m9 3v18m7-6l-3-3 3-3", 2.0).round()),
]);

/// `lucide/panel-right`
#[rustfmt::skip]
pub const PANEL_RIGHT: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m5 3h14c1.105 0 2 .895 2 2v14c0 1.105-.895 2-2 2h-14c-1.105 0-2-.895-2-2v-14c0-1.105.895-2 2-2z", 2.0).round()),
    Part::Line(Line::new("m15 3v18", 2.0).round()),
]);

/// `lucide/paperclip`
#[rustfmt::skip]
pub const PAPERCLIP: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m16 6l-8.414 8.586c-.781.781-.781 2.048 0 2.829.781.781 2.048.781 2.829 0l8.414-8.586c1.562-1.562 1.562-4.095 0-5.657-1.562-1.562-4.095-1.562-5.657 0l-8.379 8.551c-1.536 1.512-2.144 3.731-1.592 5.814.552 2.084 2.179 3.711 4.263 4.263 2.083.552 4.302-.056 5.814-1.592l8.379-8.551", 2.0).round()),
]);

/// `lucide/pause`
#[rustfmt::skip]
pub const PAUSE: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m15 3h3c.552 0 1 .448 1 1v16c0 .552-.448 1-1 1h-3c-.552 0-1-.448-1-1v-16c0-.552.448-1 1-1z", 2.0).round()),
    Part::Line(Line::new("m6 3h3c.552 0 1 .448 1 1v16c0 .552-.448 1-1 1h-3c-.552 0-1-.448-1-1v-16c0-.552.448-1 1-1z", 2.0).round()),
]);

/// `lucide/pencil`
#[rustfmt::skip]
pub const PENCIL: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m21.174 6.812c1.101-1.101 1.101-2.886 0-3.986-1.1-1.101-2.885-1.102-3.986-.001l-13.346 13.349c-.232.232-.404.517-.5.83l-1.321 4.352c-.053.176-.004.367.126.497.13.13.321.178.497.125l4.353-1.32c.313-.095.598-.266.83-.497zm-6.174-1.812l4 4", 2.0).round()),
]);

/// `lucide/phone`
#[rustfmt::skip]
pub const PHONE: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m13.832 16.568c.425.195.929.069 1.213-.303l.355-.465c.378-.504.97-.8 1.6-.8h3c1.105 0 2 .895 2 2v3c0 1.105-.895 2-2 2-9.941 0-18-8.059-18-18 0-1.105.895-2 2-2h3c1.105 0 2 .895 2 2v3c0 .63-.296 1.222-.8 1.6l-.468.351c-.379.289-.501.805-.292 1.233 1.367 2.776 3.614 5.021 6.392 6.384", 2.0).round()),
]);

/// `lucide/pizza`
#[rustfmt::skip]
pub const PIZZA: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m12 14l-1 1m2.75 3.25l-1.25 1.42m5.275-14.016c-6.086 1.279-10.842 6.034-12.121 12.12m13.146-8.474c-2.126.58-3.38 2.774-2.8 4.9.58 2.126 2.774 3.38 4.9 2.8", 2.0).round()),
    Part::Line(Line::new("m21.964 20.732c.097.348-.001.721-.256.976-.255.255-.628.353-.976.256l-18-5c-.256-.071-.472-.241-.603-.472-.13-.231-.163-.504-.092-.76 1.847-6.651 7.044-11.848 13.695-13.695.256-.071.529-.038.76.092.231.131.401.347.472.603z", 2.0).round()),
]);

/// `lucide/plane`
#[rustfmt::skip]
pub const PLANE: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m17.8 19.2l-1.8-8.2 3.5-3.5c1.5-1.5 2-3.5 1.5-4.5-1-.5-3 0-4.5 1.5l-3.5 3.5-8.2-1.8c-.5-.1-.9.1-1.1.5l-.3.5c-.2.5-.1 1 .3 1.3l5.3 3.5-2 3h-3l-1 1 3 2 2 3 1-1v-3l3-2 3.5 5.3c.3.4.8.5 1.3.3l.5-.2c.4-.3.6-.7.5-1.2", 2.0).round()),
]);

/// `lucide/play`
#[rustfmt::skip]
pub const PLAY: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m5 5c0-.716.383-1.378 1.004-1.735.621-.357 1.385-.354 2.004.007l11.997 6.998c.616.358.996 1.016.996 1.728.001.712-.377 1.371-.993 1.73l-12 7c-.619.361-1.383.364-2.004.007-.621-.357-1.004-1.019-1.004-1.735z", 2.0).round()),
]);

/// `lucide/plug`
#[rustfmt::skip]
pub const PLUG: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m12 22v-5m3-9v-6m2 6c.552 0 1 .448 1 1v4c0 2.209-1.791 4-4 4h-4c-2.209 0-4-1.791-4-4v-4c0-.552.448-1 1-1zm-8 0v-6", 2.0).round()),
]);

/// `lucide/plus`
#[rustfmt::skip]
pub const PLUS: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m5 12h14m-7-7v14", 2.0).round()),
]);

/// `lucide/pointer`
#[rustfmt::skip]
pub const POINTER: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m22 14c0 4.418-3.582 8-8 8m4-11v-1c0-1.105-.895-2-2-2-1.105 0-2 .895-2 2m0 0v-1c0-1.105-.895-2-2-2-1.105 0-2 .895-2 2v1m0-.5v-5.5c0-1.105-.895-2-2-2-1.105 0-2 .895-2 2v10", 2.0).round()),
    Part::Line(Line::new("m18 11c0-1.105.895-2 2-2 1.105 0 2 .895 2 2v3c0 4.418-3.582 8-8 8h-2c-2.8 0-4.5-.86-5.99-2.34l-3.6-3.6c-.715-.791-.683-2.004.073-2.757.755-.753 1.968-.78 2.757-.063l1.76 1.76", 2.0).round()),
]);

/// `lucide/power`
#[rustfmt::skip]
pub const POWER: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m12 2v10m6.4-5.4c3.509 3.51 3.514 9.198.012 12.714-3.502 3.516-9.19 3.534-12.714.04-3.524-3.495-3.555-9.182-.068-12.714", 2.0).round()),
]);

/// `lucide/printer`
#[rustfmt::skip]
pub const PRINTER: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m6 18h-2c-1.105 0-2-.895-2-2v-5c0-1.105.895-2 2-2h16c1.105 0 2 .895 2 2v5c0 1.105-.895 2-2 2h-2m-12-9v-6c0-.552.448-1 1-1h10c.552 0 1 .448 1 1v6", 2.0).round()),
    Part::Line(Line::new("m7 14h10c.552 0 1 .448 1 1v6c0 .552-.448 1-1 1h-10c-.552 0-1-.448-1-1v-6c0-.552.448-1 1-1z", 2.0).round()),
]);

/// `lucide/puzzle`
#[rustfmt::skip]
pub const PUZZLE: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m15.39 4.39c.256.256.63.354.979.256.349-.099.617-.378.701-.73.287-1.196 1.401-2.005 2.627-1.908 1.226.096 2.2 1.07 2.296 2.296.096 1.226-.713 2.34-1.909 2.627-.352.084-.631.352-.73.701-.098.349 0 .723.256.979l1.683 1.682c.453.453.707 1.067.707 1.707 0 .64-.254 1.254-.707 1.707l-1.683 1.683c-.256.256-.63.354-.979.256-.349-.099-.617-.378-.701-.73-.287-1.196-1.401-2.005-2.627-1.908-1.226.096-2.2 1.07-2.296 2.296-.096 1.226.713 2.34 1.909 2.627.352.084.631.352.73.701.098.349 0 .723-.256.979l-1.683 1.682c-.453.453-1.067.707-1.707.707-.64 0-1.254-.254-1.707-.707l-1.683-1.683c-.256-.256-.63-.354-.979-.256-.349.099-.617.378-.701.73-.287 1.196-1.401 2.005-2.627 1.908-1.226-.096-2.2-1.07-2.296-2.296-.096-1.226.713-2.34 1.909-2.627.352-.084.631-.352.73-.701.098-.349 0-.723-.256-.979l-1.683-1.682c-.453-.453-.707-1.067-.707-1.707 0-.64.254-1.254.707-1.707l1.683-1.683c.256-.256.63-.354.979-.256.349.099.617.378.701.73.287 1.196 1.401 2.005 2.627 1.908 1.226-.096 2.2-1.07 2.296-2.296.096-1.226-.713-2.34-1.909-2.627-.352-.084-.631-.352-.73-.701-.098-.349 0-.723.256-.979l1.683-1.682c.453-.453 1.067-.707 1.707-.707.64 0 1.254.254 1.707.707z", 2.0).round()),
]);

/// `lucide/qr-code`
#[rustfmt::skip]
pub const QR_CODE: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m4 3h3c.552 0 1 .448 1 1v3c0 .552-.448 1-1 1h-3c-.552 0-1-.448-1-1v-3c0-.552.448-1 1-1z", 2.0).round()),
    Part::Line(Line::new("m17 3h3c.552 0 1 .448 1 1v3c0 .552-.448 1-1 1h-3c-.552 0-1-.448-1-1v-3c0-.552.448-1 1-1z", 2.0).round()),
    Part::Line(Line::new("m4 16h3c.552 0 1 .448 1 1v3c0 .552-.448 1-1 1h-3c-.552 0-1-.448-1-1v-3c0-.552.448-1 1-1z", 2.0).round()),
    Part::Line(Line::new("m21 16h-3c-1.105 0-2 .895-2 2v3m5 0v.01m-9-14.01v3c0 1.105-.895 2-2 2h-3m-4 0h.01m8.99-9h.01m-.01 13v.01m4-4.01h1m4 0v.01m-9 8.99v-1", 2.0).round()),
]);

/// `lucide/quote`
#[rustfmt::skip]
pub const QUOTE: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m16 3c-1.105 0-2 .895-2 2v6c0 1.105.895 2 2 2 .552 0 1 .448 1 1v1c0 1.105-.895 2-2 2-.552 0-1 .448-1 1v2c0 .552.448 1 1 1 3.314 0 6-2.686 6-6v-10c0-1.105-.895-2-2-2zm-11 0c-1.105 0-2 .895-2 2v6c0 1.105.895 2 2 2 .552 0 1 .448 1 1v1c0 1.105-.895 2-2 2-.552 0-1 .448-1 1v2c0 .552.448 1 1 1 3.314 0 6-2.686 6-6v-10c0-1.105-.895-2-2-2z", 2.0).round()),
]);

/// `lucide/receipt`
#[rustfmt::skip]
pub const RECEIPT: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m12 17v-10m4 1h-6c-1.105 0-2 .895-2 2 0 1.105.895 2 2 2h4c1.105 0 2 .895 2 2 0 1.105-.895 2-2 2h-6", 2.0).round()),
    Part::Line(Line::new("m4 3c0-.552.448-1 1-1 .248-.001.49.068.7.2l.933.6c.427.273.973.273 1.4 0l.934-.6c.427-.273.973-.273 1.4 0l.933.6c.427.273.973.273 1.4 0l.933-.6c.427-.273.973-.273 1.4 0l.934.6c.427.273.973.273 1.4 0l.933-.6c.21-.132.452-.201.7-.2.552 0 1 .448 1 1v18c0 .552-.448 1-1 1-.248.001-.49-.068-.7-.2l-.933-.6c-.427-.273-.973-.273-1.4 0l-.934.6c-.427.273-.973.273-1.4 0l-.933-.6c-.427-.273-.973-.273-1.4 0l-.933.6c-.427.273-.973.273-1.4 0l-.934-.6c-.427-.273-.973-.273-1.4 0l-.933.6c-.21.132-.452.201-.7.2-.552 0-1-.448-1-1z", 2.0).round()),
]);

/// `lucide/redo-2`
#[rustfmt::skip]
pub const REDO_2: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m15 14l5-5-5-5", 2.0).round()),
    Part::Line(Line::new("m20 9h-10.5c-3.038 0-5.5 2.462-5.5 5.5 0 3.038 2.462 5.5 5.5 5.5h3.5", 2.0).round()),
]);

/// `lucide/refresh-cw`
#[rustfmt::skip]
pub const REFRESH_CW: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m3 12c0-4.971 4.029-9 9-9 2.516.009 4.931.991 6.74 2.74l2.26 2.26", 2.0).round()),
    Part::Line(Line::new("m21 3v5h-5m5 4c0 4.971-4.029 9-9 9-2.516-.009-4.931-.991-6.74-2.74l-2.26-2.26", 2.0).round()),
    Part::Line(Line::new("m8 16h-5v5", 2.0).round()),
]);

/// `lucide/repeat-2`
#[rustfmt::skip]
pub const REPEAT_2: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m2 9l3-3 3 3", 2.0).round()),
    Part::Line(Line::new("m13 18h-6c-1.105 0-2-.895-2-2v-10m17 9l-3 3-3-3", 2.0).round()),
    Part::Line(Line::new("m11 6h6c1.105 0 2 .895 2 2v10", 2.0).round()),
]);

/// `lucide/reply`
#[rustfmt::skip]
pub const REPLY: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m20 18v-2c0-2.209-1.791-4-4-4h-12", 2.0).round()),
    Part::Line(Line::new("m9 17l-5-5 5-5", 2.0).round()),
]);

/// `lucide/rocket`
#[rustfmt::skip]
pub const ROCKET: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m12 15v5c0 0 3.03-.55 4-2 1.08-1.62 0-5 0-5m-11.5 3.5c-1.5 1.26-2 5-2 5 0 0 3.74-.5 5-2 .71-.84.7-2.13-.09-2.91-.805-.768-2.059-.807-2.91-.09", 2.0).round()),
    Part::Line(Line::new("m9 12c.532-1.381 1.202-2.704 2-3.95 2.369-3.788 6.532-6.078 11-6.05 0 2.72-.78 7.5-6 11-1.263.798-2.603 1.468-4 2z", 2.0).round()),
    Part::Line(Line::new("m9 12h-5c0 0 .55-3.03 2-4 1.62-1.08 5 .05 5 .05", 2.0).round()),
]);

/// `lucide/rotate-cw`
#[rustfmt::skip]
pub const ROTATE_CW: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m21 12c0 4.971-4.029 9-9 9-4.971 0-9-4.029-9-9 0-4.971 4.029-9 9-9 2.52 0 4.93 1 6.74 2.74l2.26 2.26", 2.0).round()),
    Part::Line(Line::new("m21 3v5h-5", 2.0).round()),
]);

/// `lucide/save`
#[rustfmt::skip]
pub const SAVE: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m15.2 3c.528.008 1.031.223 1.4.6l3.8 3.8c.377.369.592.872.6 1.4v10.2c0 1.105-.895 2-2 2h-14c-1.105 0-2-.895-2-2v-14c0-1.105.895-2 2-2z", 2.0).round()),
    Part::Line(Line::new("m17 21v-7c0-.552-.448-1-1-1h-8c-.552 0-1 .448-1 1v7m0-18v4c0 .552.448 1 1 1h7", 2.0).round()),
]);

/// `lucide/scan`
#[rustfmt::skip]
pub const SCAN: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m3 7v-2c0-1.105.895-2 2-2h2m10 0h2c1.105 0 2 .895 2 2v2m0 10v2c0 1.105-.895 2-2 2h-2m-10 0h-2c-1.105 0-2-.895-2-2v-2", 2.0).round()),
]);

/// `lucide/scissors`
#[rustfmt::skip]
pub const SCISSORS: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m9 6c0 1.657-1.343 3-3 3-1.657 0-3-1.343-3-3 0-1.657 1.343-3 3-3 1.657 0 3 1.343 3 3z", 2.0).round()),
    Part::Line(Line::new("m8.12 8.12l3.88 3.88m8-8l-11.88 11.88", 2.0).round()),
    Part::Line(Line::new("m9 18c0 1.657-1.343 3-3 3-1.657 0-3-1.343-3-3 0-1.657 1.343-3 3-3 1.657 0 3 1.343 3 3z", 2.0).round()),
    Part::Line(Line::new("m14.8 14.8l5.2 5.2", 2.0).round()),
]);

/// `lucide/search`
#[rustfmt::skip]
pub const SEARCH: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m21 21l-4.34-4.34", 2.0).round()),
    Part::Line(Line::new("m19 11c0 4.418-3.582 8-8 8-4.418 0-8-3.582-8-8 0-4.418 3.582-8 8-8 4.418 0 8 3.582 8 8z", 2.0).round()),
]);

/// `lucide/send`
#[rustfmt::skip]
pub const SEND: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m10.03 15.76c-.303-.837-.963-1.497-1.8-1.8l-5.71-2.08c-.337-.185-.537-.548-.516-.931.021-.384.261-.722.616-.869l17-7c.371-.149.796-.062 1.079.221.283.283.37.708.221 1.079l-7 17c-.159.379-.533.622-.944.613-.41-.009-.774-.268-.916-.653zm10.67-12.46l-11.36 11.36", 2.0).round()),
]);

/// `lucide/server`
#[rustfmt::skip]
pub const SERVER: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m4 2h16c1.105 0 2 .895 2 2v4c0 1.105-.895 2-2 2h-16c-1.105 0-2-.895-2-2v-4c0-1.105.895-2 2-2z", 2.0).round()),
    Part::Line(Line::new("m4 14h16c1.105 0 2 .895 2 2v4c0 1.105-.895 2-2 2h-16c-1.105 0-2-.895-2-2v-4c0-1.105.895-2 2-2z", 2.0).round()),
    Part::Line(Line::new("m6 6h.01m-.01 12h.01", 2.0).round()),
]);

/// `lucide/settings`
#[rustfmt::skip]
pub const SETTINGS: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m9.671 4.136c.114-1.201 1.123-2.119 2.329-2.119 1.207 0 2.216.918 2.33 2.119.067.76.501 1.439 1.161 1.821.661.381 1.466.416 2.158.094 1.096-.498 2.391-.082 2.994.96.602 1.043.315 2.372-.664 3.073-.624.438-.996 1.153-.996 1.916 0 .762.372 1.477.996 1.915.979.701 1.266 2.03.664 3.073-.603 1.042-1.898 1.458-2.994.96-.692-.322-1.497-.287-2.158.094-.66.382-1.094 1.061-1.161 1.821-.114 1.201-1.123 2.119-2.33 2.119-1.206 0-2.215-.918-2.329-2.119-.067-.76-.501-1.44-1.162-1.821-.661-.382-1.466-.417-2.158-.094-1.096.498-2.391.082-2.994-.96-.602-1.043-.315-2.372.664-3.073.624-.438.996-1.153.996-1.915 0-.763-.372-1.478-.996-1.916-.977-.701-1.264-2.03-.662-3.071.602-1.042 1.895-1.458 2.991-.962.692.322 1.497.287 2.158-.094.66-.382 1.094-1.061 1.161-1.821", 2.0).round()),
    Part::Line(Line::new("m15 12c0 1.657-1.343 3-3 3-1.657 0-3-1.343-3-3 0-1.657 1.343-3 3-3 1.657 0 3 1.343 3 3z", 2.0).round()),
]);

/// `lucide/share-2`
#[rustfmt::skip]
pub const SHARE_2: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m21 5c0 1.657-1.343 3-3 3-1.657 0-3-1.343-3-3 0-1.657 1.343-3 3-3 1.657 0 3 1.343 3 3z", 2.0).round()),
    Part::Line(Line::new("m9 12c0 1.657-1.343 3-3 3-1.657 0-3-1.343-3-3 0-1.657 1.343-3 3-3 1.657 0 3 1.343 3 3z", 2.0).round()),
    Part::Line(Line::new("m21 19c0 1.657-1.343 3-3 3-1.657 0-3-1.343-3-3 0-1.657 1.343-3 3-3 1.657 0 3 1.343 3 3z", 2.0).round()),
    Part::Line(Line::new("m8.59 13.51l6.83 3.98m-.01-10.98l-6.82 3.98", 2.0).round()),
]);

/// `lucide/shield`
#[rustfmt::skip]
pub const SHIELD: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m20 13c0 5-3.5 7.5-7.66 8.95-.218.074-.454.07-.67-.01-4.17-1.44-7.67-3.94-7.67-8.94v-7c0-.552.448-1 1-1 2 0 4.5-1.2 6.24-2.72.438-.374 1.082-.374 1.52 0 1.75 1.53 4.24 2.72 6.24 2.72.552 0 1 .448 1 1z", 2.0).round()),
]);

/// `lucide/shield-check`
#[rustfmt::skip]
pub const SHIELD_CHECK: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m20 13c0 5-3.5 7.5-7.66 8.95-.218.074-.454.07-.67-.01-4.17-1.44-7.67-3.94-7.67-8.94v-7c0-.552.448-1 1-1 2 0 4.5-1.2 6.24-2.72.438-.374 1.082-.374 1.52 0 1.75 1.53 4.24 2.72 6.24 2.72.552 0 1 .448 1 1z", 2.0).round()),
    Part::Line(Line::new("m9 12l2 2 4-4", 2.0).round()),
]);

/// `lucide/ship`
#[rustfmt::skip]
pub const SHIP: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m12 2v2m0 5.189v3.811m7-1v-6c0-1.105-.895-2-2-2h-10c-1.105 0-2 .895-2 2v6", 2.0).round()),
    Part::Line(Line::new("m19.38 19c1.076-1.815 1.636-3.89 1.62-6l-8.188-3.639c-.517-.23-1.107-.23-1.624 0l-8.188 3.64c-.046 2.844.954 5.605 2.81 7.76", 2.0).round()),
    Part::Line(Line::new("m2 20c.6.5 1.2 1 2.5 1 2.5 0 2.5-2 5-2 1.3 0 1.9.5 2.5 1 .6.5 1.2 1 2.5 1 2.5 0 2.5-2 5-2 1.3 0 1.9.5 2.5 1", 2.0).round()),
]);

/// `lucide/shopping-cart`
#[rustfmt::skip]
pub const SHOPPING_CART: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m2.05 2.05l1.099-.028c.49-.012.917.333 1.008.815l2.69 14.347c.089.473.502.816.983.816h10.17", 2.0).round()),
    Part::Line(Line::new("m4.563 5h16.435c.301-.001.587.135.777.368.191.234.265.541.204.836l-1.026 6.226c-.205.931-1.038 1.588-1.991 1.57h-12.712", 2.0).round()),
    Part::Line(Line::new("m20 20c0 1.105-.895 2-2 2-1.105 0-2-.895-2-2 0-1.105.895-2 2-2 1.105 0 2 .895 2 2z", 2.0).round()),
    Part::Line(Line::new("m10 20c0 1.105-.895 2-2 2-1.105 0-2-.895-2-2 0-1.105.895-2 2-2 1.105 0 2 .895 2 2z", 2.0).round()),
]);

/// `lucide/skip-back`
#[rustfmt::skip]
pub const SKIP_BACK: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m17.971 4.285c.618-.371 1.387-.38 2.014-.025.627.355 1.015 1.019 1.015 1.74v12c0 .721-.388 1.385-1.015 1.74-.627.355-1.396.346-2.014-.025l-9.997-5.998c-.604-.361-.974-1.012-.974-1.715-.001-.703.368-1.355.971-1.717zm-14.971 15.715v-16", 2.0).round()),
]);

/// `lucide/skip-forward`
#[rustfmt::skip]
pub const SKIP_FORWARD: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m21 4v16m-14.971-15.715c-.618-.371-1.387-.38-2.014-.025-.627.355-1.015 1.019-1.015 1.74v12c0 .721.388 1.385 1.015 1.74.627.355 1.396.346 2.014-.025l9.997-5.998c.604-.361.974-1.012.974-1.715.001-.703-.368-1.355-.971-1.717z", 2.0).round()),
]);

/// `lucide/sliders-horizontal`
#[rustfmt::skip]
pub const SLIDERS_HORIZONTAL: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m10 5h-7m9 14h-9m11-16v4m2 10v4m5-9h-9m9 7h-5m5-14h-7m-6 5v4m0-2h-5", 2.0).round()),
]);

/// `lucide/smartphone`
#[rustfmt::skip]
pub const SMARTPHONE: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m8 2h8c1.105 0 2 .895 2 2v16c0 1.105-.895 2-2 2h-8c-1.105 0-2-.895-2-2v-16c0-1.105.895-2 2-2z", 2.0).round()),
    Part::Line(Line::new("m12 18h.01", 2.0).round()),
]);

/// `lucide/smile`
#[rustfmt::skip]
pub const SMILE: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m22 12c0 5.523-4.477 10-10 10-5.523 0-10-4.477-10-10 0-5.523 4.477-10 10-10 5.523 0 10 4.477 10 10z", 2.0).round()),
    Part::Line(Line::new("m8 14c0 0 1.5 2 4 2 2.5 0 4-2 4-2m-7-5h.01m5.99 0h.01", 2.0).round()),
]);

/// `lucide/sparkles`
#[rustfmt::skip]
pub const SPARKLES: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m11.017 2.814c.088-.473.502-.816.983-.816.481 0 .895.343.983.816l1.051 5.558c.153.809.785 1.441 1.594 1.594l5.558 1.051c.473.088.816.502.816.983 0 .481-.343.895-.816.983l-5.558 1.051c-.809.153-1.441.785-1.594 1.594l-1.051 5.558c-.088.473-.502.816-.983.816-.481 0-.895-.343-.983-.816l-1.051-5.558c-.153-.809-.785-1.441-1.594-1.594l-5.558-1.051c-.473-.088-.816-.502-.816-.983 0-.481.343-.895.816-.983l5.558-1.051c.809-.153 1.441-.785 1.594-1.594zm8.983-.814v4m2-2h-4", 2.0).round()),
    Part::Line(Line::new("m6 20c0 1.105-.895 2-2 2-1.105 0-2-.895-2-2 0-1.105.895-2 2-2 1.105 0 2 .895 2 2z", 2.0).round()),
]);

/// `lucide/square`
#[rustfmt::skip]
pub const SQUARE: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m5 3h14c1.105 0 2 .895 2 2v14c0 1.105-.895 2-2 2h-14c-1.105 0-2-.895-2-2v-14c0-1.105.895-2 2-2z", 2.0).round()),
]);

/// `lucide/square-pen`
#[rustfmt::skip]
pub const SQUARE_PEN: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m12 3h-7c-1.105 0-2 .895-2 2v14c0 1.105.895 2 2 2h14c1.105 0 2-.895 2-2v-7", 2.0).round()),
    Part::Line(Line::new("m18.375 2.625c.828-.828 2.172-.828 3 0 .828.828.828 2.172 0 3l-9.013 9.014c-.237.237-.531.411-.853.505l-2.873.84c-.175.051-.364.003-.494-.126-.129-.13-.177-.319-.126-.494l.84-2.873c.095-.322.269-.615.506-.852z", 2.0).round()),
]);

/// `lucide/square-terminal`
#[rustfmt::skip]
pub const SQUARE_TERMINAL: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m7 11l2-2-2-2m4 6h4", 2.0).round()),
    Part::Line(Line::new("m5 3h14c1.105 0 2 .895 2 2v14c0 1.105-.895 2-2 2h-14c-1.105 0-2-.895-2-2v-14c0-1.105.895-2 2-2z", 2.0).round()),
]);

/// `lucide/star`
#[rustfmt::skip]
pub const STAR: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m11.525 2.295c.089-.181.273-.295.475-.295.202 0 .386.114.475.295l2.31 4.679c.308.625.905 1.059 1.595 1.16l5.166.756c.2.029.366.169.428.361.062.191.01.402-.134.543l-3.736 3.638c-.501.487-.729 1.19-.611 1.878l.882 5.14c.035.2-.046.402-.21.521-.164.119-.382.134-.561.039l-4.618-2.428c-.618-.325-1.355-.325-1.973 0l-4.617 2.428c-.179.095-.396.079-.56-.04-.163-.119-.245-.321-.21-.52l.881-5.139c.118-.689-.11-1.392-.611-1.879l-3.736-3.637c-.146-.141-.198-.352-.136-.545.063-.192.229-.333.43-.361l5.165-.755c.691-.1 1.288-.534 1.597-1.16z", 2.0).round()),
]);

/// `lucide/sticky-note`
#[rustfmt::skip]
pub const STICKY_NOTE: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m21 9c.002-.64-.253-1.254-.706-1.706l-3.588-3.588c-.452-.453-1.066-.708-1.706-.706h-10c-1.105 0-2 .895-2 2v14c0 1.105.895 2 2 2h14c1.105 0 2-.895 2-2z", 2.0).round()),
    Part::Line(Line::new("m15 3v5c0 .552.448 1 1 1h5", 2.0).round()),
]);

/// `lucide/sun`
#[rustfmt::skip]
pub const SUN: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m16 12c0 2.209-1.791 4-4 4-2.209 0-4-1.791-4-4 0-2.209 1.791-4 4-4 2.209 0 4 1.791 4 4z", 2.0).round()),
    Part::Line(Line::new("m12 2v2m0 16v2m-7.07-17.07l1.41 1.41m11.32 11.32l1.41 1.41m-17.07-7.07h2m16 0h2m-15.66 5.66l-1.41 1.41m14.14-14.14l-1.41 1.41", 2.0).round()),
]);

/// `lucide/table`
#[rustfmt::skip]
pub const TABLE: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m12 3v18", 2.0).round()),
    Part::Line(Line::new("m5 3h14c1.105 0 2 .895 2 2v14c0 1.105-.895 2-2 2h-14c-1.105 0-2-.895-2-2v-14c0-1.105.895-2 2-2z", 2.0).round()),
    Part::Line(Line::new("m3 9h18m-18 6h18", 2.0).round()),
]);

/// `lucide/tablet`
#[rustfmt::skip]
pub const TABLET: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m6 2h12c1.105 0 2 .895 2 2v16c0 1.105-.895 2-2 2h-12c-1.105 0-2-.895-2-2v-16c0-1.105.895-2 2-2z", 2.0).round()),
    Part::Line(Line::new("m12 18h.01", 2.0).round()),
]);

/// `lucide/tag`
#[rustfmt::skip]
pub const TAG: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m12.586 2.586c-.375-.375-.884-.586-1.414-.586h-7.172c-1.105 0-2 .895-2 2v7.172c0 .53.211 1.039.586 1.414l8.704 8.704c.946.94 2.474.94 3.42 0l6.58-6.58c.94-.946.94-2.474 0-3.42z", 2.0).round()),
    Part::Fill(Fill::new("m8 7.5c0 .276-.224.5-.5.5-.276 0-.5-.224-.5-.5 0-.276.224-.5.5-.5.276 0 .5.224.5.5z")),
    Part::Line(Line::new("m8 7.5c0 .276-.224.5-.5.5-.276 0-.5-.224-.5-.5 0-.276.224-.5.5-.5.276 0 .5.224.5.5z", 2.0).round()),
]);

/// `lucide/tags`
#[rustfmt::skip]
pub const TAGS: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m13.172 2c.53 0 1.039.211 1.414.586l6.71 6.71c.454.451.71 1.064.71 1.704 0 .64-.256 1.253-.71 1.704l-4.592 4.592c-.451.454-1.064.71-1.704.71-.64 0-1.253-.256-1.704-.71l-6.71-6.71c-.375-.375-.586-.884-.586-1.414v-6.172c0-.552.448-1 1-1zm-11.172 5v6.172c0 .53.211 1.039.586 1.414l6.71 6.71c.86.866 2.233.95 3.191.193", 2.0).round()),
    Part::Fill(Fill::new("m11 6.5c0 .276-.224.5-.5.5-.276 0-.5-.224-.5-.5 0-.276.224-.5.5-.5.276 0 .5.224.5.5z")),
    Part::Line(Line::new("m11 6.5c0 .276-.224.5-.5.5-.276 0-.5-.224-.5-.5 0-.276.224-.5.5-.5.276 0 .5.224.5.5z", 2.0).round()),
]);

/// `lucide/terminal`
#[rustfmt::skip]
pub const TERMINAL: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m12 19h8m-16-2l6-6-6-6", 2.0).round()),
]);

/// `lucide/thumbs-down`
#[rustfmt::skip]
pub const THUMBS_DOWN: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m9 18.12l1-4.12h-5.83c-.63 0-1.222-.296-1.6-.8-.378-.504-.496-1.156-.32-1.76l2.33-8c.249-.853 1.031-1.44 1.92-1.44h13.5c1.105 0 2 .895 2 2v8c0 1.105-.895 2-2 2h-2.76c-.759 0-1.452.43-1.79 1.11l-3.45 6.89c-.955-.012-1.853-.459-2.437-1.215-.585-.756-.792-1.737-.563-2.665m8-4.12v-12", 2.0).round()),
]);

/// `lucide/thumbs-up`
#[rustfmt::skip]
pub const THUMBS_UP: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m15 5.88l-1 4.12h5.83c.63 0 1.222.296 1.6.8.378.504.496 1.156.32 1.76l-2.33 8c-.249.853-1.031 1.44-1.92 1.44h-13.5c-1.105 0-2-.895-2-2v-8c0-1.105.895-2 2-2h2.76c.759 0 1.452-.43 1.79-1.11l3.45-6.89c.955.012 1.853.459 2.437 1.215.585.756.792 1.737.563 2.665m-8 4.12v12", 2.0).round()),
]);

/// `lucide/timer`
#[rustfmt::skip]
pub const TIMER: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m10 2h4m-2 12l3-3", 2.0).round()),
    Part::Line(Line::new("m20 14c0 4.418-3.582 8-8 8-4.418 0-8-3.582-8-8 0-4.418 3.582-8 8-8 4.418 0 8 3.582 8 8z", 2.0).round()),
]);

/// `lucide/toggle-left`
#[rustfmt::skip]
pub const TOGGLE_LEFT: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m12 12c0 1.657-1.343 3-3 3-1.657 0-3-1.343-3-3 0-1.657 1.343-3 3-3 1.657 0 3 1.343 3 3z", 2.0).round()),
    Part::Line(Line::new("m9 5h6c3.866 0 7 3.134 7 7h0c0 3.866-3.134 7-7 7h-6c-3.866 0-7-3.134-7-7h0c0-3.866 3.134-7 7-7z", 2.0).round()),
]);

/// `lucide/train-front`
#[rustfmt::skip]
pub const TRAIN_FRONT: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m8 3.1v3.9c0 2.209 1.791 4 4 4 2.209 0 4-1.791 4-4v-3.9m-7 11.9l-1-1m7 1l1-1", 2.0).round()),
    Part::Line(Line::new("m9 19c-2.8 0-5-2.2-5-5v-4c0-4.418 3.582-8 8-8 4.418 0 8 3.582 8 8v4c0 2.8-2.2 5-5 5zm-1 0l-2 3m10-3l2 3", 2.0).round()),
]);

/// `lucide/trash`
#[rustfmt::skip]
pub const TRASH: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m10 11v6m4-6v6m5-11v14c0 1.105-.895 2-2 2h-10c-1.105 0-2-.895-2-2v-14m-2 0h18m-13 0v-2c0-1.105.895-2 2-2h4c1.105 0 2 .895 2 2v2", 2.0).round()),
]);

/// `lucide/trending-down`
#[rustfmt::skip]
pub const TRENDING_DOWN: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m16 17h6v-6", 2.0).round()),
    Part::Line(Line::new("m22 17l-8.5-8.5-5 5-6.5-6.5", 2.0).round()),
]);

/// `lucide/trending-up`
#[rustfmt::skip]
pub const TRENDING_UP: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m16 7h6v6", 2.0).round()),
    Part::Line(Line::new("m22 7l-8.5 8.5-5-5-6.5 6.5", 2.0).round()),
]);

/// `lucide/triangle`
#[rustfmt::skip]
pub const TRIANGLE: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m13.73 4c-.358-.617-1.017-.996-1.73-.996-.713 0-1.372.379-1.73.996l-8 14c-.357.618-.357 1.38-.001 1.999.357.619 1.017 1 1.731 1.001h16c.714-.001 1.374-.382 1.731-1.001.356-.619.356-1.381-.001-1.999z", 2.0).round()),
]);

/// `lucide/trophy`
#[rustfmt::skip]
pub const TROPHY: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m10 14.66v2.34c0 .552-.448 1-1 1-1.105 0-2 .895-2 2v2m7-7.34v2.34c0 .552.448 1 1 1 1.105 0 2 .895 2 2v2m.916-12h1.584c1.381 0 2.5-1.119 2.5-2.5v-2.5c0-.552-.448-1-1-1h-3m-14 18h16", 2.0).round()),
    Part::Line(Line::new("m6 9c0 3.314 2.686 6 6 6 3.314 0 6-2.686 6-6v-6c0-.552-.448-1-1-1h-10c-.552 0-1 .448-1 1z", 2.0).round()),
    Part::Line(Line::new("m6.084 10h-1.584c-1.381 0-2.5-1.119-2.5-2.5v-2.5c0-.552.448-1 1-1h3", 2.0).round()),
]);

/// `lucide/truck`
#[rustfmt::skip]
pub const TRUCK: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m14 18v-12c0-1.105-.895-2-2-2h-8c-1.105 0-2 .895-2 2v11c0 .552.448 1 1 1h2m10 0h-6m10 0h2c.552 0 1-.448 1-1v-3.65c0-.227-.078-.447-.22-.624l-3.48-4.35c-.189-.237-.476-.376-.78-.376h-3.52", 2.0).round()),
    Part::Line(Line::new("m19 18c0 1.105-.895 2-2 2-1.105 0-2-.895-2-2 0-1.105.895-2 2-2 1.105 0 2 .895 2 2z", 2.0).round()),
    Part::Line(Line::new("m9 18c0 1.105-.895 2-2 2-1.105 0-2-.895-2-2 0-1.105.895-2 2-2 1.105 0 2 .895 2 2z", 2.0).round()),
]);

/// `lucide/tv`
#[rustfmt::skip]
pub const TV: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m17 2l-5 5-5-5", 2.0).round()),
    Part::Line(Line::new("m4 7h16c1.105 0 2 .895 2 2v11c0 1.105-.895 2-2 2h-16c-1.105 0-2-.895-2-2v-11c0-1.105.895-2 2-2z", 2.0).round()),
]);

/// `lucide/type`
#[rustfmt::skip]
pub const TYPE: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m12 4v16m-8-13v-2c0-.552.448-1 1-1h14c.552 0 1 .448 1 1v2m-11 13h6", 2.0).round()),
]);

/// `lucide/underline`
#[rustfmt::skip]
pub const UNDERLINE: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m6 4v6c0 3.314 2.686 6 6 6 3.314 0 6-2.686 6-6v-6m-14 16h16", 2.0).round()),
]);

/// `lucide/undo-2`
#[rustfmt::skip]
pub const UNDO_2: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m9 14l-5-5 5-5", 2.0).round()),
    Part::Line(Line::new("m4 9h10.5c3.038 0 5.5 2.462 5.5 5.5 0 3.038-2.462 5.5-5.5 5.5h-3.5", 2.0).round()),
]);

/// `lucide/user`
#[rustfmt::skip]
pub const USER: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m19 21v-2c0-2.209-1.791-4-4-4h-6c-2.209 0-4 1.791-4 4v2", 2.0).round()),
    Part::Line(Line::new("m16 7c0 2.209-1.791 4-4 4-2.209 0-4-1.791-4-4 0-2.209 1.791-4 4-4 2.209 0 4 1.791 4 4z", 2.0).round()),
]);

/// `lucide/users`
#[rustfmt::skip]
pub const USERS: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m16 21v-2c0-2.209-1.791-4-4-4h-6c-2.209 0-4 1.791-4 4v2m14-17.872c1.764.457 2.996 2.049 2.996 3.872 0 1.823-1.232 3.415-2.996 3.872m6 10.128v-2c-.001-1.823-1.235-3.414-3-3.87", 2.0).round()),
    Part::Line(Line::new("m13 7c0 2.209-1.791 4-4 4-2.209 0-4-1.791-4-4 0-2.209 1.791-4 4-4 2.209 0 4 1.791 4 4z", 2.0).round()),
]);

/// `lucide/user-plus`
#[rustfmt::skip]
pub const USER_PLUS: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m16 21v-2c0-2.209-1.791-4-4-4h-6c-2.209 0-4 1.791-4 4v2", 2.0).round()),
    Part::Line(Line::new("m13 7c0 2.209-1.791 4-4 4-2.209 0-4-1.791-4-4 0-2.209 1.791-4 4-4 2.209 0 4 1.791 4 4z", 2.0).round()),
    Part::Line(Line::new("m19 8v6m3-3h-6", 2.0).round()),
]);

/// `lucide/video`
#[rustfmt::skip]
pub const VIDEO: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m16 13l5.223 3.482c.153.102.351.112.513.025.162-.087.264-.257.264-.441v-8.196c0-.179-.096-.345-.251-.434-.155-.089-.346-.088-.501.002l-5.248 3.062", 2.0).round()),
    Part::Line(Line::new("m4 6h10c1.105 0 2 .895 2 2v8c0 1.105-.895 2-2 2h-10c-1.105 0-2-.895-2-2v-8c0-1.105.895-2 2-2z", 2.0).round()),
]);

/// `lucide/volume-2`
#[rustfmt::skip]
pub const VOLUME_2: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m11 4.702c0-.285-.172-.541-.435-.65-.264-.109-.566-.049-.768.152l-3.384 3.383c-.264.265-.623.414-.997.413h-2.416c-.552 0-1 .448-1 1v6c0 .552.448 1 1 1h2.416c.374-.001.733.148.997.413l3.383 3.384c.202.202.505.263.769.153.264-.109.435-.367.435-.652zm5 4.298c1.333 1.778 1.333 4.222 0 6m3.364 3.364c1.688-1.688 2.636-3.977 2.636-6.364 0-2.387-.948-4.676-2.636-6.364", 2.0).round()),
]);

/// `lucide/wallet`
#[rustfmt::skip]
pub const WALLET: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m19 7v-3c0-.552-.448-1-1-1h-13c-1.105 0-2 .895-2 2 0 1.105.895 2 2 2h15c.552 0 1 .448 1 1v4h-3c-1.105 0-2 .895-2 2 0 1.105.895 2 2 2h3c.552 0 1-.448 1-1v-2c0-.552-.448-1-1-1", 2.0).round()),
    Part::Line(Line::new("m3 5v14c0 1.105.895 2 2 2h15c.552 0 1-.448 1-1v-4", 2.0).round()),
]);

/// `lucide/webhook`
#[rustfmt::skip]
pub const WEBHOOK: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m18 16.98h-5.99c-1.1 0-1.95.94-2.48 1.9-.863 1.62-2.718 2.444-4.499 2-1.781-.445-3.03-2.045-3.031-3.88.01-.7.2-1.4.57-2", 2.0).round()),
    Part::Line(Line::new("m6 17l3.13-5.78c.53-.97.1-2.18-.5-3.1-.771-1.233-.812-2.787-.107-4.059.704-1.272 2.044-2.061 3.498-2.062 1.454 0 2.794.789 3.499 2.061", 2.0).round()),
    Part::Line(Line::new("m12 6l3.13 5.73c.53.97 1.77 1.27 2.87 1.27 2.209 0 4 1.791 4 4 0 2.209-1.791 4-4 4", 2.0).round()),
]);

/// `lucide/wifi`
#[rustfmt::skip]
pub const WIFI: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m12 20h.01m-10.01-11.18c5.694-5.093 14.306-5.093 20 0m-17 4.039c3.888-3.811 10.112-3.811 14 0m-10.5 3.57c1.944-1.906 5.056-1.906 7 0", 2.0).round()),
]);

/// `lucide/workflow`
#[rustfmt::skip]
pub const WORKFLOW: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m5 3h4c1.105 0 2 .895 2 2v4c0 1.105-.895 2-2 2h-4c-1.105 0-2-.895-2-2v-4c0-1.105.895-2 2-2z", 2.0).round()),
    Part::Line(Line::new("m7 11v4c0 1.105.895 2 2 2h4", 2.0).round()),
    Part::Line(Line::new("m15 13h4c1.105 0 2 .895 2 2v4c0 1.105-.895 2-2 2h-4c-1.105 0-2-.895-2-2v-4c0-1.105.895-2 2-2z", 2.0).round()),
]);

/// `lucide/wrench`
#[rustfmt::skip]
pub const WRENCH: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m14.7 6.3c-.381.389-.381 1.011 0 1.4l1.6 1.6c.389.381 1.011.381 1.4 0l3.106-3.105c.32-.322.863-.22.983.218.617 2.243-.119 4.641-1.888 6.152-1.768 1.512-4.251 1.864-6.371.905l-7.91 7.91c-.828.828-2.171.828-2.999-.001-.829-.828-.828-2.171 0-2.999l7.91-7.91c-.959-2.12-.607-4.603.905-6.371 1.511-1.769 3.909-2.505 6.152-1.888.438.12.54.662.219.984z", 2.0).round()),
]);

/// `lucide/x`
#[rustfmt::skip]
pub const X: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m18 6l-12 12m0-12l12 12", 2.0).round()),
]);

/// `lucide/zap`
#[rustfmt::skip]
pub const ZAP: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m15.914 4c.233-.66-.022-1.394-.614-1.768-.592-.373-1.364-.288-1.86.207l-9 9c-.429.429-.558 1.074-.326 1.635.232.56.779.926 1.386.926h4.002c.162 0 .314.079.408.211.093.133.117.302.063.455l-1.887 5.334c-.233.661.022 1.395.615 1.768.592.374 1.365.287 1.86-.208l9-9c.429-.429.557-1.074.324-1.634-.232-.561-.779-.926-1.385-.926h-3.997c-.163 0-.315-.079-.409-.211-.094-.133-.117-.303-.063-.456z", 2.0).round()),
]);

/// `lucide/zoom-in`
#[rustfmt::skip]
pub const ZOOM_IN: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m19 11c0 4.418-3.582 8-8 8-4.418 0-8-3.582-8-8 0-4.418 3.582-8 8-8 4.418 0 8 3.582 8 8z", 2.0).round()),
    Part::Line(Line::new("m21 21l-4.35-4.35m-5.65-8.65v6m-3-3h6", 2.0).round()),
]);

/// `lucide/zoom-out`
#[rustfmt::skip]
pub const ZOOM_OUT: Vector = Vector::new(24.0, 24.0, &[
    Part::Line(Line::new("m19 11c0 4.418-3.582 8-8 8-4.418 0-8-3.582-8-8 0-4.418 3.582-8 8-8 4.418 0 8 3.582 8 8z", 2.0).round()),
    Part::Line(Line::new("m21 21l-4.35-4.35m-8.65-5.65h6", 2.0).round()),
]);
