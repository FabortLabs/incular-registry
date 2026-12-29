use crate::ui::{
    button::{Button, ButtonSize, ButtonVariant},
    drawing::scatter,
    elevenlabs::live_waveform::{Hearing, LiveWaveform, WaveLayout},
    timer::every,
};
use incular::prelude::*;
use std::time::Duration;

/// Stands in for the sound of a microphone.
fn voice(tick: u16, pitch: u16) -> f32 {
    let time = f32::from(tick) * 0.24;
    let loud = (time.sin() * (time * 0.37).cos()).abs();
    let high = f32::from(pitch) / 40.0;
    let level = scatter(tick.wrapping_mul(31).wrapping_add(pitch)).mul_add(0.5, 0.5);
    (loud * level * high.mul_add(-0.75, 1.0)).max(0.05)
}

fn example(layout: WaveLayout) -> Widget {
    Widget::with_mounted_value(
        move || {
            let count = if layout == WaveLayout::Mirrored {
                40
            } else {
                120
            };
            let levels = (0..count).map(|index| match layout {
                WaveLayout::Mirrored => voice(12, index),
                WaveLayout::Scrolling => voice(index, 0),
            });
            let hearing = (Signal::new(Hearing::Live), Signal::new(true));
            (
                Signal::new(levels.collect::<Vec<_>>()),
                hearing,
                Signal::new(count),
            )
        },
        move |(levels, (hearing, live), tick), _| {
            let wave = LiveWaveform::new("Microphone", levels.clone(), hearing.get());
            let wave = SizedBox::new().height(72.0).child(wave.layout(layout));
            let (levels, tick) = (levels.clone(), tick.clone());
            let heard = move || {
                let now = tick.get_untracked().wrapping_add(1);
                tick.set(now);
                levels.update(|levels| match layout {
                    WaveLayout::Mirrored => {
                        for (level, pitch) in levels.iter_mut().zip(0_u16..) {
                            *level = f32::midpoint(*level, voice(now, pitch));
                        }
                    }
                    WaveLayout::Scrolling => {
                        levels.rotate_left(1);
                        if let Some(last) = levels.last_mut() {
                            *last = voice(now, 0);
                        }
                    }
                });
            };
            let wave = every(Duration::from_millis(50), live.clone(), heard, wave);
            let states = [
                ("Listen", Hearing::Live),
                ("Process", Hearing::Processing),
                ("Off", Hearing::Off),
            ];
            let states = states.map(|(label, state)| {
                let (hearing, live) = (hearing.clone(), live.clone());
                Button::new(label)
                    .size(ButtonSize::Small)
                    .variant(if hearing.get() == state {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Outline
                    })
                    .on_press(move || {
                        hearing.set(state);
                        live.set(state == Hearing::Live);
                    })
            });
            let states = Row::new(states)
                .main_axis_size(MainAxisSize::Min)
                .spacing(8.0);
            Column::new([wave, states.into()])
                .main_axis_size(MainAxisSize::Min)
                .spacing(20.0)
                .into()
        },
    )
}

pub fn preview() -> Widget {
    example(WaveLayout::Mirrored)
}

/// Scrolling
pub fn scrolling() -> Widget {
    example(WaveLayout::Scrolling)
}
