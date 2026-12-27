fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: timer <duration>\nExample: timer 25m");
        std::process::exit(1);
    }
    println!("Collect: {}", args[1]);
}
