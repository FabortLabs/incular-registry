use crate::ui::elevenlabs::waveform::Waveform;
use incular::prelude::*;

pub fn preview() -> Widget {
    let levels = (0_u8..90).map(|index| {
        let place = f32::from(index);
        ((place * 0.35).sin() * (place * 0.12).cos())
            .abs()
            .mul_add(0.8, 0.1)
    });
    let voice_note = Waveform::new("Voice note, 40% played", levels).played(0.4);
    SizedBox::new().height(80.0).child(voice_note).into()
}
