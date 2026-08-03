// =============================================================================
// rustos-store — Minimal App Store front-end
// =============================================================================
// Prototype: ships with a static catalog (see CATALOG below). In a future
// release this catalog will be fetched from a package index hosted in this
// same GitHub repo (e.g. raw.githubusercontent.com/salom600/Rustos/main/
// packages/rustos-store/catalog.json).
//
// Usage:
//   rustos-store list
//   rustos-store info <slug>
//   rustos-store install <slug>
// =============================================================================

use serde::{Deserialize, Serialize};
use std::process::Command;

#[derive(Debug, Serialize, Deserialize, Clone)]
struct App {
    slug: &'static str,
    name: &'static str,
    description: &'static str,
    /// Package name as known by the Redox cookbook (so `pkg install` works).
    package: &'static str,
    /// Approximate installed size in MiB.
    size_mb: u32,
}

// Catalog — embedded at build time for v0.1.
// To add new apps, edit this list and rebuild.
const CATALOG: &[App] = &[
    App {
        slug: "cosmic-files",
        name: "COSMIC Files",
        description: "Modern file manager from System76's COSMIC suite.",
        package: "cosmic-files",
        size_mb: 8,
    },
    App {
        slug: "cosmic-term",
        name: "COSMIC Terminal",
        description: "Hardware-accelerated terminal from the COSMIC suite.",
        package: "cosmic-term",
        size_mb: 6,
    },
    App {
        slug: "cosmic-edit",
        name: "COSMIC Editor",
        description: "Lightweight text editor from the COSMIC suite.",
        package: "cosmic-edit",
        size_mb: 5,
    },
    App {
        slug: "helix",
        name: "Helix",
        description: "Modal text editor (Rust) — tree-sitter + LSP.",
        package: "helix",
        size_mb: 14,
    },
    App {
        slug: "ripgrep",
        name: "ripgrep",
        description: "Fast recursive grep (Rust).",
        package: "ripgrep",
        size_mb: 2,
    },
    App {
        slug: "fd",
        name: "fd",
        description: "Fast find replacement (Rust).",
        package: "fd",
        size_mb: 1,
    },
    App {
        slug: "bat",
        name: "bat",
        description: "cat(1) with syntax highlighting (Rust).",
        package: "bat",
        size_mb: 3,
    },
    App {
        slug: "nushell",
        name: "Nushell",
        description: "Structured-data shell (Rust).",
        package: "nushell",
        size_mb: 9,
    },
];

fn list() {
    println!("{:<15} {:<20} {:>6}  {}", "SLUG", "NAME", "MB", "DESCRIPTION");
    println!("{}", "-".repeat(80));
    for a in CATALOG {
        println!("{:<15} {:<20} {:>6}  {}", a.slug, a.name, a.size_mb, a.description);
    }
}

fn info(slug: &str) {
    if let Some(a) = CATALOG.iter().find(|a| a.slug == slug) {
        println!("Name:        {}", a.name);
        println!("Slug:        {}", a.slug);
        println!("Package:     {}", a.package);
        println!("Size:        {} MiB", a.size_mb);
        println!("Description: {}", a.description);
    } else {
        eprintln!("Unknown app: {}", slug);
        std::process::exit(2);
    }
}

fn install(slug: &str) {
    let app = match CATALOG.iter().find(|a| a.slug == slug) {
        Some(a) => a,
        None => {
            eprintln!("Unknown app: {}", slug);
            std::process::exit(2);
        }
    };
    println!("Installing {} ({})…", app.name, app.package);
    // Redox ships a `pkg` command — call it.
    let status = Command::new("pkg")
        .args(["install", &app.package])
        .status();
    match status {
        Ok(s) if s.success() => println!("✅ Installed {}.", app.name),
        Ok(s) => {
            eprintln!("❌ pkg failed (exit {:?}).", s.code());
            std::process::exit(1);
        }
        Err(e) => {
            eprintln!("❌ Could not run `pkg` — is it installed? ({e})");
            eprintln!("   On Redox, the package manager is `pkg`.");
            std::process::exit(1);
        }
    }
}

fn usage() {
    eprintln!("rustos-store — App Store front-end");
    eprintln!();
    eprintln!("USAGE:");
    eprintln!("  rustos-store list              List available apps");
    eprintln!("  rustos-store info <slug>        Show app details");
    eprintln!("  rustos-store install <slug>     Install an app");
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("list") => list(),
        Some("info") => match args.get(2) {
            Some(slug) => info(slug),
            None => { usage(); std::process::exit(2); }
        },
        Some("install") => match args.get(2) {
            Some(slug) => install(slug),
            None => { usage(); std::process::exit(2); }
        },
        _ => { usage(); std::process::exit(2); }
    }
}
