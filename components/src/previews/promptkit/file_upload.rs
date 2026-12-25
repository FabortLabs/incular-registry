use crate::ui::promptkit::file_upload::FileUpload;
use incular::prelude::*;

pub fn preview() -> Widget {
    // Open your app's file dialog in the second callback.
    let upload = FileUpload::new(|_files| {}, || {}).hint("PDF or text, up to 10 MB");
    SizedBox::new().width(360.0).child(upload).into()
}
