use crate::ui::{
    assistantui::connection_notice::{Connection, ConnectionNotice},
    timer::every,
};
use incular::prelude::*;
use std::time::Duration;

/// Press "Try again": it takes two tries.
pub fn preview() -> Widget {
    let state = Signal::new(Connection::Lost);
    let (retry, next, running) = (state.clone(), state.clone(), Signal::new(false));
    let (start, stop) = (running.clone(), running.clone());
    let notice = ConnectionNotice::new(state, move || {
        retry.set(Connection::Trying(1));
        start.set(true);
    });
    let tick = move || {
        if next.get_untracked() == Connection::Trying(1) {
            next.set(Connection::Trying(2));
        } else {
            next.set(Connection::Back(84));
            stop.set(false);
        }
    };
    every(Duration::from_millis(1400), running, tick, notice)
}

/// Back again
pub fn back() -> Widget {
    ConnectionNotice::new(Signal::new(Connection::Back(84)), || {}).into()
}
