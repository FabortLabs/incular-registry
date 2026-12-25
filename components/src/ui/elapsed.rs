//! A length of time as a player or a stopwatch shows it.

use std::time::Duration;

/// `m:ss`, or `h:mm:ss` from an hour up.
#[must_use]
pub fn elapsed(time: Duration) -> String {
    let seconds = time.as_secs();
    let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}
