use crate::format;
use std::io::{self, Write};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

pub fn run_countdown(duration: Duration) {
    let stopped = Arc::new(AtomicBool::new(false));
    let stopped_clone = Arc::clone(&stopped);
    ctrlc::set_handler(move || {
        stopped_clone.store(true, Ordering::SeqCst);
    })
    .expect("failed to set Ctrl-C handler");

    let deadline = Instant::now() + duration;
    while Instant::now() < deadline {
        if stopped.load(Ordering::SeqCst) {
            println!("\nInterrupted");
            std::process::exit(130);
        }
        let remaining = deadline.saturating_duration_since(Instant::now()).as_secs() + 1;
        print!("\r{}", format::format_duration(remaining));
        io::stdout().flush().unwrap();
        thread::sleep(Duration::from_secs(1));
    }
    print!("\r00:00:00\n\x07Done");
}
