// =============================================================================
// rustos-browser — Built-in web browser for RustOS
// =============================================================================
// V0.1 strategy:
//   1. If `servo` is installed (the Rust web engine, https://servo.org),
//      launch it with the given URL.
//   2. If not, fall back to fetching the URL via HTTP and rendering as
//      plain text.  This is the "lynx-style" fallback — useful for docs.
//   3. If no URL given, open the RustOS home page.
//
// Future versions (v0.3+) will bundle Servo or use NetSurf-Rust port.
// =============================================================================

use std::env;
use std::process::Command;

const HOME_PAGE: &str = "https://github.com/salom600/Rustos";

fn try_servo(url: &str) -> bool {
    if let Ok(status) = Command::new("servo").arg(url).status() {
        return status.success();
    }
    false
}

fn try_text_fetch(url: &str) -> i32 {
    eprintln!("\x1b[2m[rustos-browser] Servo not available — falling back to text fetch.\x1b[0m");
    eprintln!("\x1b[2m[rustos-browser] Fetching: {url}\x1b[0m");
    eprintln!();

    // Use `curl` if available, else `wget`.
    let st = Command::new("curl")
        .args(["-sL", "--max-time", "30", url])
        .status();
    if st.map(|s| s.success()).unwrap_or(false) {
        return 0;
    }
    let st = Command::new("wget")
        .args(["-qO-", "--timeout=30", url])
        .status();
    st.map(|s| s.code().unwrap_or(1)).unwrap_or(1)
}

fn usage() {
    eprintln!("rustos-browser — Built-in Rust web browser");
    eprintln!();
    eprintln!("USAGE:");
    eprintln!("  rustos-browser [URL]");
    eprintln!();
    eprintln!("If no URL is given, opens the RustOS home page.");
}

fn main() {
    let argv: Vec<String> = env::args().collect();
    let url = if argv.len() >= 2 {
        argv[1].as_str()
    } else {
        HOME_PAGE
    };

    if argv.iter().any(|a| a == "-h" || a == "--help") {
        usage();
        return;
    }

    if try_servo(url) {
        return;
    }
    std::process::exit(try_text_fetch(url));
}
