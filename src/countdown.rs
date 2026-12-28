use crate::format;
use std::thread;
use std::time::{Duration, Instant};

pub fn run_countdown(duration: Duration) {
    let deadline = Instant::now() + duration;
    while Instant::now() < deadline {
        let remaining = deadline.saturating_duration_since(Instant::now()).as_secs() + 1;
        println!("{}", format::format_duration(remaining));
        thread::sleep(Duration::from_secs(1));
    }
    println!("done");
}
