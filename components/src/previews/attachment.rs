use crate::ui::{
    attachment::{Attachment, AttachmentSize, AttachmentState, attachments},
    icons::lucide,
    theme::hex,
    vector::vector,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let files = [
        Attachment::new("quarterly-report.pdf")
            .detail("PDF, 2.4 MB")
            .icon(|color| vector(lucide::FILE_TEXT, 16.0, color))
            .on_open(|| {})
            .on_remove(|| {}),
        Attachment::new("site-visit.mp4")
            .detail("Uploading, 62%")
            .icon(|color| vector(lucide::VIDEO, 16.0, color))
            .state(AttachmentState::Uploading)
            .on_remove(|| {}),
        Attachment::new("notes.txt")
            .detail("The connection was lost")
            .icon(|color| vector(lucide::FILE, 16.0, color))
            .state(AttachmentState::Failed)
            .on_retry(|| {})
            .on_remove(|| {}),
    ];
    Column::new(files)
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(8.0)
        .into()
}

fn drawing(size: AttachmentSize) -> Attachment {
    Attachment::new("drawing.svg")
        .detail("Image, 18 KB")
        .icon(|color| vector(lucide::IMAGE, 16.0, color))
        .size(size)
}

/// Small
pub fn small() -> Widget {
    drawing(AttachmentSize::Small).into()
}

/// Extra small
pub fn extra_small() -> Widget {
    drawing(AttachmentSize::ExtraSmall).into()
}

/// Row of tiles
///
/// It scrolls when there is no room for all.
pub fn tiles() -> Widget {
    let photo = |name: &str, light: Color, dark: Color| {
        let sky = LinearGradient::new(
            Offset::ZERO,
            Offset::new(0.0, 100.0),
            GradientStops::even(&[light, dark]),
        );
        let picture = Container::new().background(sky);
        Attachment::new(name)
            .detail("Photo")
            .picture(picture)
            .vertical()
            .on_open(|| {})
    };
    attachments(
        "Photos",
        [
            photo("dawn.jpg", hex(0xfb_92_3c), hex(0xbe_18_5d)),
            photo("lake.jpg", hex(0x38_bd_f8), hex(0x1e_40_af)),
            photo("forest.jpg", hex(0xa3_e6_35), hex(0x06_5f_46)),
            photo("dunes.jpg", hex(0xfd_e6_8a), hex(0xb4_53_09)),
        ],
    )
}
