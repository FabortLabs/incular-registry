use crate::ui::{
    elevenlabs::bar_visualizer::{AgentState, BarVisualizer},
    timer::every,
};
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    let levels = Signal::new(vec![0.5; 11]);
    let bars = BarVisualizer::new(AgentState::Speaking, levels.clone());
    // Your audio code sets the levels; here, waves stand in for a voice.
    let time = Signal::new(0.0_f32);
    let listen = move || {
        time.update(|time| *time += 0.08);
        let time = time.get_untracked();
        let bands = (0_u8..11).map(f32::from);
        let level = |band: f32| {
            let wave = band.mul_add(1.7, time * 7.0).sin() * band.mul_add(-0.6, time * 3.1).cos();
            wave.mul_add(0.4, 0.55)
        };
        levels.set(bands.map(level).collect());
    };
    let bars = SizedBox::new().width(260.0).height(80.0).child(bars);
    every(Duration::from_millis(80), Signal::new(true), listen, bars)
}

/// Thinking
pub fn thinking() -> Widget {
    let bars = BarVisualizer::new(AgentState::Thinking, Signal::new(Vec::new()));
    SizedBox::new().width(260.0).height(80.0).child(bars).into()
}

/// Connecting
pub fn connecting() -> Widget {
    let bars = BarVisualizer::new(AgentState::Connecting, Signal::new(Vec::new()));
    SizedBox::new().width(260.0).height(80.0).child(bars).into()
}
