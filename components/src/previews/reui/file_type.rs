use crate::ui::reui::file_type::{FileLook, FileType};
use incular::prelude::*;

const FILES: [&str; 12] = [
    "report.pdf",
    "letter.docx",
    "budget.xlsx",
    "talk.pptx",
    "pier.jpg",
    "logo.svg",
    "tour.mp4",
    "song.mp3",
    "main.rs",
    "app.js",
    "site.css",
    "photos.zip",
];

fn show(change: impl Fn(FileType) -> FileType) -> Widget {
    let files = FILES.map(|name| change(FileType::new(name).size(48.0)));
    let files = Wrap::new(files).spacing(16.0).run_spacing(16.0);
    SizedBox::new().width(368.0).child(files).into()
}

pub fn preview() -> Widget {
    show(|file| file)
}

/// Solid
pub fn solid() -> Widget {
    show(|file| file.look(FileLook::Solid))
}

/// Quiet
///
/// For lists where colour means something else.
pub fn quiet() -> Widget {
    show(|file| file.look(FileLook::Quiet))
}

/// Signs
///
/// What a file is, whatever its format.
pub fn signs() -> Widget {
    let files = [
        "report.pdf",
        "budget.xlsx",
        "talk.pptx",
        "pier.jpg",
        "tour.mp4",
        "song.mp3",
        "main.rs",
        "photos.zip",
        "logo.fig",
        "setup.exe",
        "inter.ttf",
        "plans/",
    ];
    let files = files.map(|name| FileType::new(name).size(48.0).sign(true));
    let files = Wrap::new(files).spacing(16.0).run_spacing(16.0);
    SizedBox::new().width(368.0).child(files).into()
}
