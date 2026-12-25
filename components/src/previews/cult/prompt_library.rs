use crate::ui::cult::prompt_library::{Prompt, PromptLibrary};
use incular::prelude::*;

pub fn preview() -> Widget {
    let prompts = [
        Prompt::new(
            "Shorter",
            "Writing",
            "Say the same in half as many words, and keep every number.",
        ),
        Prompt::new(
            "Find the bug",
            "Code",
            "Read this function line by line and say which input breaks it.",
        ),
        Prompt::new(
            "Reply kindly",
            "Writing",
            "Answer this letter with a no that leaves the door open.",
        ),
    ];
    let library = PromptLibrary::new(prompts);
    SizedBox::new().width(400.0).child(library).into()
}
