# cli-timer

A simple console countdown timer written in Rust.

## Download

### For regular users

1. Download `timer.exe` from [Releases](../../releases).
2. Run it from the folder where it lives, or add that folder to `PATH`
   to call `timer` from anywhere.

### For developers

    git clone <repo-url>
    cd cli-timer
    cargo build --release

The binary will be at `target/release/timer.exe`.

## Usage

If you downloaded the release:

    timer 25m

If you cloned the repo:

    cargo run -- 25m

Output:

    00:25:00

## Time format

Units: `h`, `m`, `s` (lowercase). Examples:

- `30s`
- `2m`
- `1h1m1s`
- `2h40s`
- `3s2m` — order doesn't matter
- `2h3h` — duplicates add up (5h)
- `0s` — error (zero duration)

## Controls

Press `Ctrl+C` to cancel the countdown.

## Development

    cargo test
    cargo clippy -- -D warnings
    cargo fmt --check