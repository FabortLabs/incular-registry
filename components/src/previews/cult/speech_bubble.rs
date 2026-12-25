use crate::ui::cult::speech_bubble::{Speaker, SpeechBubble};
use incular::prelude::*;

pub fn preview() -> Widget {
    let lines = [
        ("Are you still at the station?", Speaker::Them, true),
        ("Yes", Speaker::You, false),
        (
            "The train is late again, so I have read half of your book",
            Speaker::You,
            true,
        ),
        ("Which half?", Speaker::Them, true),
    ];
    let lines = lines.map(|(text, speaker, tail)| {
        let side = if speaker == Speaker::You {
            Alignment::CENTER_RIGHT
        } else {
            Alignment::CENTER_LEFT
        };
        let bubble = SpeechBubble::new(text, speaker).tail(tail);
        Align::new(side, bubble).height_factor(1.0)
    });
    let lines = Column::new(lines)
        .main_axis_size(MainAxisSize::Min)
        .spacing(6.0);
    SizedBox::new().width(360.0).child(lines).into()
}
