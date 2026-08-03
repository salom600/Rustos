// =============================================================================
// win-pe-loader — PE/COFF loader + Win32 API shim
// =============================================================================
// Parses a Windows PE binary, maps its sections, and provides a Win32 API
// compatibility shim that translates the most common Win32 calls into
// POSIX + Redox scheme calls.
//
// This is a v0.1 foundation — actual PE execution requires:
//   1. Full PE relocations
//   2. DLL import resolution (we'd need re-implementations of KERNEL32.DLL,
//      USER32.DLL, GDI32.DLL, etc.)
//   3. SEH (structured exception handling)
//   4. TLS callbacks
//
// What v0.1 actually does: parses the PE header and prints what it sees,
// then exits cleanly.  This is a foundation for future work.
// =============================================================================

use std::env;
use std::fs;
use std::process;

const DOS_MAGIC: [u8; 2] = [b'M', b'Z'];
const NT_MAGIC: [u8; 4] = [b'P', b'E', 0, 0];

fn parse_pe(data: &[u8]) -> Option<()> {
    if data.len() < 64 || &data[0..2] != DOS_MAGIC {
        eprintln!("[Windows Subsystem] Not a Windows PE binary (no MZ magic).");
        return None;
    }
    let pe_offset = u32::from_le_bytes([
        data[0x3C], data[0x3D], data[0x3E], data[0x3F],
    ]) as usize;
    if pe_offset + 24 > data.len() {
        eprintln!("[Windows Subsystem] Truncated PE header.");
        return None;
    }
    if &data[pe_offset..pe_offset + 4] != NT_MAGIC {
        eprintln!("[Windows Subsystem] Not a Windows PE binary (no PE magic).");
        return None;
    }

    let coff_offset = pe_offset + 4;
    let machine = u16::from_le_bytes([
        data[coff_offset], data[coff_offset + 1],
    ]);
    let num_sections = u16::from_le_bytes([
        data[coff_offset + 2], data[coff_offset + 3],
    ]);
    let opt_header_size = u16::from_le_bytes([
        data[coff_offset + 16], data[coff_offset + 17],
    ]);

    let arch = match machine {
        0x8664 => "x86_64 (Windows AMD64)",
        0x14c  => "x86 (Windows i386)",
        0xaa64 => "ARM64 (Windows)",
        _      => "unknown",
    };
    eprintln!("\x1b[2m[Windows Subsystem] PE arch={arch} sections={num_sections} opt_hdr_size={opt_header_size}\x1b[0m");

    // Optional header: at coff_offset + 20
    let opt_offset = coff_offset + 20;
    if opt_offset + opt_header_size as usize > data.len() {
        eprintln!("[Windows Subsystem] Truncated optional header.");
        return None;
    }
    let opt_magic = u16::from_le_bytes([data[opt_offset], data[opt_offset + 1]]);
    let is_pe32_plus = opt_magic == 0x20b;
    let entry_offset = if is_pe32_plus { opt_offset + 16 } else { opt_offset + 16 };
    let entry_rva = u32::from_le_bytes([
        data[entry_offset], data[entry_offset + 1],
        data[entry_offset + 2], data[entry_offset + 3],
    ]);
    eprintln!(
        "\x1b[2m[Windows Subsystem] PE32{} entry RVA=0x{:08x}\x1b[0m",
        if is_pe32_plus { "+" } else { "" },
        entry_rva
    );

    Some(())
}

fn main() {
    let argv: Vec<String> = env::args().collect();
    if argv.len() < 2 {
        eprintln!("Usage: win-pe-loader <program.exe> [args...]");
        process::exit(2);
    }
    let data = match fs::read(&argv[1]) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("[Windows Subsystem] Cannot read {}: {e}", argv[1]);
            process::exit(1);
        }
    };
    if parse_pe(&data).is_none() {
        process::exit(1);
    }
    eprintln!("\x1b[33m[Windows Subsystem] V0.1 cannot yet execute Windows binaries.");
    eprintln!("[Windows Subsystem] The PE was parsed successfully.  Execution requires the");
    eprintln!("[Windows Subsystem] Win32 shim layer (KERNEL32.DLL, USER32.DLL, etc.) which");
    eprintln!("[Windows Subsystem] is on the roadmap for v0.4.0.  See docs/ROADMAP.md.\x1b[0m");
    process::exit(38); // ENOSYS-like
}
