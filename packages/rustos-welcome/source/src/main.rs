// =============================================================================
// rustos-welcome — First-run welcome wizard
// =============================================================================
// Runs on first login. Detects whether `/etc/rustos/.welcome_done` exists;
// if not, prints a friendly welcome screen and creates the marker so it
// doesn't run again.
//
// Future versions will offer:
//   - Locale / timezone selection
//   - Keyboard layout picker
//   - Optional `rustos-store` invocation for app installation
// =============================================================================

use std::fs;
use std::path::Path;

const MARKER_PATH: &str = "/etc/rustos/.welcome_done";

fn print_banner() {
    // ANSI 256-color banner. Safe to print on any terminal — codes are
    // ignored if color is not supported.
    println!("\x1b[38;5;208m");
    println!("  ____             _  _       ");
    println!(" |  _ \\ _   _  __| || | ___  ");
    println!(" | |_) | | | |/ _` || |/ _ \\ ");
    println!(" |  _ <| |_| | (_| || | (_) |");
    println!(" |_| \\_\\\\__,_|\\__,_||_|\\___/ ");
    println!("\x1b[0m");
}

fn print_welcome_text() {
    println!("\x1b[1;36mWelcome to RustOS 0.1.0 (Aurora).\x1b[0m");
    println!();
    println!("RustOS is built on the Redox microkernel and a fully-Rust");
    println!("userspace. This is an experiment in what a Rust-first OS can");
    println!("feel like in 2026.");
    println!();
    println!("\x1b[1;37mGetting started\x1b[0m");
    println!("  • Type \x1b[36mhelp\x1b[0m in fish shell to see built-ins.");
    println!("  • Open files with \x1b[36mcosmic-files\x1b[0m.");
    println!("  • Edit text with \x1b[36mcosmic-edit\x1b[0m.");
    println!("  • Browse the App Store with \x1b[36mrustos-store\x1b[0m.");
    println!();
    println!("\x1b[2mHardware note: RustOS currently supports wired networking");
    println!("and Intel Tiger Lake / Kaby Lake iGPUs (modesetting only).");
    println!("Wi-Fi, USB hot-plug, and AMD/NVIDIA acceleration are not yet");
    println!("supported. See /etc/rustos/HARDWARE-SUPPORT.md.\x1b[0m");
    println!();
}

fn main() {
    // Detect the marker — skip the welcome if we've already shown it.
    if Path::new(MARKER_PATH).exists() {
        // Silent on subsequent logins. Future: show "tip of the day" instead.
        return;
    }

    print_banner();
    print_welcome_text();

    // Touch the marker file. If we can't (e.g. read-only filesystem), don't
    // fail — just don't mark. The welcome will show again next time, which
    // is acceptable behavior.
    if let Some(parent) = Path::new(MARKER_PATH).parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(MARKER_PATH, "ok\n");

    println!("\x1b[2m(This welcome will not show again. To re-trigger,");
    println!("delete /etc/rustos/.welcome_done.)\x1b[0m");
}
