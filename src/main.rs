mod countdown;
mod duration;
mod format;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: timer <duration>\nExample: timer 25m\nctrl+c to stop");
        std::process::exit(1);
    }
    let duration = match duration::parse_duration(&args[1]) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("Error: {e:?}");
            std::process::exit(1)
        }
    };
    countdown::run_countdown(duration);
}
