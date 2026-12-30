//! The start of the frontend window: it runs the sample window until it closes.

fn main() {
    if let Err(why) = fs_engine_blinc_window::sample::run() {
        eprintln!("fs-engine-blinc-window: {why}");
        std::process::exit(1);
    }
}
