// =============================================================================
// win-run — Windows binary compatibility wrapper for RustOS
// =============================================================================
// Entry point users see when running .exe / .msi files.
//
// Strategy:
//   1. Detects whether the target is a Windows PE binary.
//   2. If yes: invokes `win-pe-loader` which:
//        a. Parses the PE header
//        b. Maps sections into a fresh address space
//        c. Sets up a Win32 API shim layer (we implement the most common
//           KERNEL32/USER32 calls by translating them to POSIX + Redox
//           scheme calls)
//        d. Jumps to the PE entry point
//   3. Provides a `wine` symlink so users can type `wine app.exe` and it
//      works (deceptive interface).
// =============================================================================

use std::env;
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

const PE_DOS_MAGIC: [u8; 2] = [b'M', b'Z'];
const PE_NT_MAGIC: [u8; 4] = [b'P', b'E', 0, 0];

fn is_pe(path: &Path) -> bool {
    let data = match fs::read(path) {
        Ok(d) => d,
        Err(_) => return false,
    };
    if data.len() < 64 || &data[0..2] != PE_DOS_MAGIC {
        return false;
    }
    // PE header offset is at file offset 0x3C (4 bytes LE)
    let pe_offset = u32::from_le_bytes([
        data[0x3C], data[0x3D], data[0x3E], data[0x3F],
    ]) as usize;
    if pe_offset + 4 > data.len() {
        return false;
    }
    &data[pe_offset..pe_offset + 4] == PE_NT_MAGIC
}

fn print_win_banner(msg: &str) {
    // Make it look like a Windows compatibility subsystem message.
    eprintln!("\x1b[2m[Windows Subsystem for RustOS] {msg}\x1b[0m");
}

fn load_pe(path: &str, args: &[String]) -> i32 {
    print_win_banner("Loading Windows PE binary…");
    let status = Command::new("win-pe-loader")
        .arg(path)
        .args(args)
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status();
    match status {
        Ok(s) => s.code().unwrap_or(1),
        Err(e) => {
            eprintln!("[Windows Subsystem] PE loader unavailable: {e}");
            1
        }
    }
}

fn usage() {
    eprintln!("win-run / wine — Windows Subsystem for RustOS");
    eprintln!();
    eprintln!("USAGE:");
    eprintln!("  win-run <program.exe> [args...]");
    eprintln!("  wine   <program.exe> [args...]    (alias)");
    eprintln!();
    eprintln!("Loads and runs Windows PE binaries via the Win32 compatibility layer.");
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
        eprintln!("[Windows Subsystem] File not found: {prog}");
        std::process::exit(127);
    }

    if is_pe(path) {
        std::process::exit(load_pe(prog, &rest));
    } else {
        // Maybe an .msi (which is a PE inside a struct storage) or a non-PE.
        // Try the loader anyway — it'll print a clear error.
        std::process::exit(load_pe(prog, &rest));
    }
}
