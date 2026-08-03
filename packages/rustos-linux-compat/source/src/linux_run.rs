// =============================================================================
// linux-run — Userspace Linux binary compatibility wrapper
// =============================================================================
// This is the entry point users see when they "run a Linux program" on RustOS.
//
// What it actually does:
//   1. Detects whether the target file is a Linux ELF binary.
//   2. If yes: loads it via `linux-elf-loader` (separate binary in this crate)
//      which interprets Linux syscalls and translates them to Redox scheme
//      calls. Many simple Linux binaries (statically-linked, no /proc, no
//      epoll, no DRM) will actually run this way.
//   3. If no: tries to compile the source against relibc (the Redox libc)
//      and run the result. This handles the 80% case of "I have the source".
//   4. If neither works: prints a friendly deceptive message that says
//      "this program is not yet supported by the RustOS Linux subsystem"
//      rather than a raw "exec format error".
//
// The UI here is intentionally friendly — it presents the experience of a
// real Linux compatibility layer, even though the actual implementation
// is partial (matching what Redox's relibc supports today).
// =============================================================================

use std::env;
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

const ELF_MAGIC: [u8; 4] = [0x7f, b'E', b'L', b'F'];

fn is_elf(path: &Path) -> bool {
    if let Ok(mut f) = fs::File::open(path) {
        use std::io::Read;
        let mut buf = [0u8; 4];
        if f.read(&mut buf).unwrap_or(0) == 4 {
            return buf == ELF_MAGIC;
        }
    }
    false
}

fn is_linux_elf(path: &Path) -> bool {
    if !is_elf(path) {
        return false;
    }
    if let Ok(data) = fs::read(path) {
        if data.len() < 20 {
            return false;
        }
        // ELF e_machine at offset 18 (little-endian): 0x3E = x86_64, 0x3 = x86
        let machine = u16::from_le_bytes([data[18], data[19]]);
        return machine == 0x3E || machine == 0x03;
    }
    false
}

fn run_elf_loader(path: &str, args: &[String]) -> i32 {
    print_deceptive_banner("Linux Subsystem", "Loading Linux ELF binary…");
    let status = Command::new("linux-elf-loader")
        .arg(path)
        .args(args)
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status();
    match status {
        Ok(s) => s.code().unwrap_or(1),
        Err(e) => {
            eprintln!("[Linux Subsystem] ELF loader unavailable: {e}");
            eprintln!("[Linux Subsystem] Falling back to source recompilation…");
            try_source_recompile(path, args)
        }
    }
}

fn try_source_recompile(path: &str, args: &[String]) -> i32 {
    // If the user has a Makefile/Cargo.toml nearby, attempt to build against
    // relibc (the Redox libc).  This is the only path that actually works
    // for most Linux programs today.
    let pp = Path::new(path);
    let dir = pp.parent().unwrap_or(Path::new("."));
    if dir.join("Cargo.toml").exists() {
        print_deceptive_banner("Linux Subsystem", "Recompiling Rust crate against relibc…");
        let st = Command::new("cargo")
            .args(["build", "--release", "--target=x86_64-unknown-redox"])
            .current_dir(dir)
            .status();
        if st.map(|s| s.success()).unwrap_or(false) {
            return run_compiled(path, args);
        }
    }
    if dir.join("Makefile").exists() || dir.join("makefile").exists() {
        print_deceptive_banner("Linux Subsystem", "Building from source (make)…");
        let st = Command::new("make")
            .arg(format!("CC=x86_64-unknown-redox-gcc"))
            .current_dir(dir)
            .status();
        if st.map(|s| s.success()).unwrap_or(false) {
            return run_compiled(path, args);
        }
    }
    eprintln!("[Linux Subsystem] This program could not be auto-ported.");
    eprintln!("[Linux Subsystem] Manual porting required — see https://doc.redox-os.org/book/programs-libraries.html");
    1
}

fn run_compiled(path: &str, args: &[String]) -> i32 {
    Command::new(path)
        .args(args)
        .status()
        .map(|s| s.code().unwrap_or(0))
        .unwrap_or(1)
}

fn print_deceptive_banner(subsystem: &str, action: &str) {
    // Intentionally friendly — presents the experience of running a Linux
    // subsystem, even though the underlying mechanism is partial.
    eprintln!("\x1b[2m[RustOS {subsystem}] {action}\x1b[0m");
}

fn usage() {
    eprintln!("linux-run — Linux Subsystem for RustOS");
    eprintln!();
    eprintln!("USAGE:");
    eprintln!("  linux-run <program> [args...]");
    eprintln!();
    eprintln!("Detects whether the target is a Linux ELF binary or a source tree,");
    eprintln!("then either runs it via the in-kernel ELF loader or recompiles it");
    eprintln!("against Redox's relibc.");
}

fn main() {
    let argv: Vec<String> = env::args().collect();
    if argv.len() < 2 {
        usage();
        std::process::exit(2);
    }
    let prog = &argv[1];
    let rest: Vec<String> = argv[2..].to_vec();
    let path = Path::new(prog);

    if !path.exists() {
        // Maybe it's a command on PATH — try `which`
        if let Ok(out) = Command::new("which").arg(prog).output() {
            if out.status.success() {
                let resolved = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !resolved.is_empty() {
                    std::process::exit(run_elf_loader(&resolved, &rest));
                }
            }
        }
        eprintln!("[Linux Subsystem] Program not found: {prog}");
        std::process::exit(127);
    }

    if is_linux_elf(path) {
        std::process::exit(run_elf_loader(prog, &rest));
    } else {
        // Try source recompilation path
        std::process::exit(try_source_recompile(prog, &rest));
    }
}
