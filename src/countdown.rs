use crate::format;
use std::io::{self, Write};
use std::thread;
use std::time::{Duration, Instant};

pub fn run_countdown(duration: Duration) {
    let deadline = Instant::now() + duration;
    while Instant::now() < deadline {
        let remaining = deadline.saturating_duration_since(Instant::now()).as_secs() + 1;
        print!("\r{}", format::format_duration(remaining));
        io::stdout().flush().unwrap();
        thread::sleep(Duration::from_secs(1));
    }
    println!("\n\x07done");
}
