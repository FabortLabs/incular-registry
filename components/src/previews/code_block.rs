use crate::ui::code_block::CodeBlock;
use incular::prelude::*;

pub fn preview() -> Widget {
    CodeBlock::new("fn main() {\n    let name = \"world\";\n    println!(\"Hello, {name}!\");\n}")
        .title("src/main.rs")
        .line_numbers(true)
        .into()
}

/// Code only
pub fn plain() -> Widget {
    CodeBlock::new("cargo add incular").into()
}

/// Title
pub fn title() -> Widget {
    CodeBlock::new("[dependencies]\nincular = \"0.1.6\"")
        .title("Cargo.toml")
        .into()
}

/// Line numbers
pub fn line_numbers() -> Widget {
    CodeBlock::new("let count = Signal::new(0);\ncount.set(1);\ncount.get()")
        .line_numbers(true)
        .into()
}
