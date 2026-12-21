//! Console presentation helpers for double-clicked Windows executables.

use std::{thread, time::Duration};

/// Keeps a console executable visible long enough to read its output. GUI
/// applications should use their window event loop instead.
pub fn delay_for_display(seconds: u64) {
    if seconds == 0 {
        return;
    }
    eprintln!("hruit: keeping this console visible for {seconds}s...");
    thread::sleep(Duration::from_secs(seconds));
}
