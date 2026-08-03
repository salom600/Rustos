// =============================================================================
// rustos-welcome-screen — Login greeter
// =============================================================================
// Reads /etc/rustos/branding.toml for theme colors, prints the RustOS login
// banner, and prompts for username. The real authentication is delegated to
// Redox's `login` command — this program just paints the screen.
//
// Future versions will use libcosmic to render a proper graphical greeter.
// =============================================================================

use std::fs;
use std::path::Path;

#[derive(serde::Deserialize, Default)]
struct Branding {
    #[serde(default)]
    identity: Identity,
    #[serde(default)]
    theme: Theme,
}

#[derive(serde::Deserialize, Default)]
struct Identity {
    #[serde(default)]
    name: String,
    #[serde(default)]
    codename: String,
    #[serde(default)]
    version: String,
}

#[derive(serde::Deserialize, Default)]
struct Theme {
    #[serde(default)]
    primary_color: String,
    #[serde(default)]
    accent_color: String,
    #[serde(default)]
    background_color: String,
    #[serde(default)]
    foreground_color: String,
}

const DEFAULT_BRANDING: &str = r##"
[identity]
name = "RustOS"
codename = "Aurora"
version = "0.1.0"

[theme]
primary_color = "#FF6B35"
accent_color  = "#00D9FF"
background_color = "#0B1021"
foreground_color = "#E8EAED"
"##;

fn load_branding() -> Branding {
    let path = Path::new("/etc/rustos/branding.toml");
    let content = match fs::read_to_string(path) {
        Ok(s) if !s.is_empty() => s,
        _ => DEFAULT_BRANDING.to_string(),
    };
    toml::from_str(&content).unwrap_or_default()
}

fn print_greeting(b: &Branding) {
    // We don't have a TUI library yet — print a styled banner.
    println!("\x1b[1;38;5;208m");
    println!("  ____             _  _       ");
    println!(" |  _ \\ _   _  __| || | ___  ");
    println!(" | |_) | | | |/ _` || |/ _ \\ ");
    println!(" |  _ <| |_| | (_| || | (_) |");
    println!(" |_| \\_\\\\__,_|\\__,_||_|\\___/ ");
    println!("\x1b[0m");
    println!("\x1b[1;36m{} {} ({})\x1b[0m",
        b.identity.name, b.identity.version, b.identity.codename);
    println!("\x1b[2mBuilt on the Redox microkernel — 100% Rust userspace.\x1b[0m");
    println!();
    println!("{}", "─".repeat(60));
    println!();
}

fn main() {
    let branding = load_branding();
    print_greeting(&branding);

    // Read username from stdin. Hand off to `login` for actual auth.
    use std::io::Write;
    print!("\x1b[1;37mlogin:\x1b[0m ");
    let _ = std::io::stdout().flush();

    let mut user = String::new();
    if std::io::stdin().read_line(&mut user).is_err() {
        eprintln!("(could not read username)");
        std::process::exit(1);
    }
    let user = user.trim();
    if user.is_empty() {
        eprintln!("(no username given — exiting)");
        std::process::exit(1);
    }

    // Hand off to Redox's `login` binary. If `login` is not on PATH, we
    // can't actually authenticate — but we still printed a nice screen.
    let status = std::process::Command::new("login")
        .arg(user)
        .status();
    match status {
        Ok(s) => std::process::exit(s.code().unwrap_or(0)),
        Err(_) => {
            eprintln!("(login binary unavailable; cannot authenticate)");
            std::process::exit(1);
        }
    }
}
