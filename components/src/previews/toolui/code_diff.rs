use crate::ui::toolui::code_diff::CodeDiff;
use incular::prelude::*;

pub fn preview() -> Widget {
    let old = "fn greet() {\n    println!(\"Hello\");\n}";
    let new = "fn greet(name: &str) {\n    println!(\"Hello, {name}\");\n}";
    CodeDiff::new("src/main.rs", old, new).into()
}
