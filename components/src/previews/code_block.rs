use crate::ui::code_block::CodeBlock;
use incular::prelude::*;

pub fn preview() -> Widget {
    CodeBlock::new(
        "fn main() {\n    let name = \"world\";\n    println!(\"Hello, {name}!\");\n}",
    )
    .title("src/main.rs")
    .line_numbers(true)
    .into()
}
