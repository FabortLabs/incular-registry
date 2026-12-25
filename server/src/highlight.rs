//! Rust source as HTML, with a class on what should stand out.

use maud::{Markup, PreEscaped, html};

const KEYWORDS: [&str; 36] = [
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "false",
    "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref",
    "return", "self", "Self", "static", "struct", "super", "trait", "true", "type", "use", "where",
    "while",
];

/// Marks up `source`. Its text stays exactly what it is.
#[must_use]
pub fn rust(source: &str) -> PreEscaped<String> {
    let mut html = String::new();
    let mut rest = source;
    while let Some(first) = rest.chars().next() {
        let (class, length) = token(rest, first);
        let (text, after) = rest.split_at(length);
        let marked = html! {
            @if let Some(class) = class { span class=(class) { (text) } } @else { (text) }
        };
        html.push_str(&marked.into_string());
        rest = after;
    }
    PreEscaped(html)
}

/// Without the brackets of links to other documentation, which lead nowhere
/// outside of it.
#[must_use]
pub fn unlinked(text: &str) -> String {
    text.replace("[`", "`").replace("`]", "`")
}

/// Marks up a sentence of documentation, in which backticks are around code.
#[must_use]
pub fn prose(text: &str) -> Markup {
    let text = unlinked(text);
    html! {
        @for (index, part) in text.split('`').enumerate() {
            @if index % 2 == 1 { code { (part) } } @else { (part) }
        }
    }
}

/// The class and the length in bytes of what `rest` starts with.
fn token(rest: &str, first: char) -> (Option<&'static str>, usize) {
    if rest.starts_with("//") {
        return (Some("c"), rest.find('\n').unwrap_or(rest.len()));
    }
    if rest.starts_with("/*") {
        return (Some("c"), rest.find("*/").map_or(rest.len(), |end| end + 2));
    }
    if let Some(length) = raw_string(rest) {
        return (Some("s"), length);
    }
    if first == '"' {
        return (Some("s"), 1 + quoted(&rest[1..], '"'));
    }
    if first == '\'' {
        return character(rest).map_or((None, 1), |length| (Some("s"), length));
    }
    if rest.starts_with("#[") || rest.starts_with("#![") {
        return (Some("a"), rest.find(']').map_or(rest.len(), |end| end + 1));
    }
    if first.is_ascii_digit() {
        return (Some("n"), number(rest));
    }
    if first.is_alphabetic() || first == '_' {
        let length = rest
            .find(|c: char| !c.is_alphanumeric() && c != '_')
            .unwrap_or(rest.len());
        return (word(&rest[..length], &rest[length..]), length);
    }
    let length = rest
        .char_indices()
        .skip(1)
        .find(|(_, c)| c.is_alphanumeric() || "\"'/#_".contains(*c))
        .map_or(rest.len(), |(at, _)| at);
    (None, length)
}

fn word(word: &str, after: &str) -> Option<&'static str> {
    if KEYWORDS.contains(&word) {
        Some("k")
    } else if word.starts_with(char::is_uppercase) {
        Some("t")
    } else if after.starts_with('(') || after.starts_with("::<") {
        Some("f")
    } else if after.starts_with('!') && !after.starts_with("!=") {
        Some("a")
    } else {
        None
    }
}

/// The length of a number. `1..2` is two of them, and `1.max(2)` starts with
/// one.
fn number(rest: &str) -> usize {
    let mut characters = rest.char_indices().peekable();
    while let Some((at, c)) = characters.next() {
        let next = characters.peek().map(|(_, next)| *next);
        let point = c == '.' && next.is_none_or(|next| next.is_ascii_digit());
        if !c.is_alphanumeric() && c != '_' && !point {
            return at;
        }
    }
    rest.len()
}

/// The length up to and with the `end` that no backslash precedes.
fn quoted(rest: &str, end: char) -> usize {
    let mut escaped = false;
    for (at, c) in rest.char_indices() {
        if c == end && !escaped {
            return at + c.len_utf8();
        }
        escaped = c == '\\' && !escaped;
    }
    rest.len()
}

/// The length of `'a'`, but not of the lifetime `'a`.
fn character(rest: &str) -> Option<usize> {
    let mut inside = rest.chars().skip(1);
    let first = inside.next()?;
    if first == '\\' {
        return Some(1 + quoted(&rest[1..], '\''));
    }
    (inside.next() == Some('\'')).then(|| 2 + first.len_utf8())
}

/// The length of `r"…"` or `r#"…"#`.
fn raw_string(rest: &str) -> Option<usize> {
    let after = rest.strip_prefix('r')?;
    let text = after.trim_start_matches('#');
    let hashes = after.len() - text.len();
    let text = text.strip_prefix('"')?;
    let end = format!("\"{}", "#".repeat(hashes));
    let start = rest.len() - text.len();
    Some(
        text.find(&end)
            .map_or(rest.len(), |at| start + at + end.len()),
    )
}
