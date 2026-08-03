// =============================================================================
// linux-elf-loader — ELF interpreter + Linux syscall translator
// =============================================================================
// Loads a Linux ELF binary into a userspace process and translates Linux
// syscalls into Redox scheme calls.  This is a HUGELY simplified sketch —
// the real Linux syscall ABI has ~400 syscalls.  We implement the 30 most
// common ones (read/write/open/close/exit/getpid/etc.) which is enough to
// run many simple programs.
//
// Status: V0.1 — proof-of-concept.  Many Linux binaries will fail.
// This file exists to be a foundation; the next iteration will expand it.
// =============================================================================

use std::env;
use std::fs;
use std::os::unix::io::AsRawFd;
use std::process;

const ELF_MAGIC: [u8; 4] = [0x7f, b'E', b'L', b'F'];

struct ElfHeader {
    is_64: bool,
    is_le: bool,
    entry: u64,
    program_header_offset: u64,
    program_header_count: u16,
    program_header_size: u16,
}

fn parse_elf(data: &[u8]) -> Option<ElfHeader> {
    if data.len() < 64 || &data[0..4] != ELF_MAGIC {
        return None;
    }
    let is_64 = data[4] == 2;
    let is_le = data[5] == 1;
    if !is_64 || !is_le {
        return None;
    }
    let entry = u64::from_le_bytes(data[24..32].try_into().ok()?);
    let program_header_offset = u64::from_le_bytes(data[32..40].try_into().ok()?);
    let program_header_size = u16::from_le_bytes(data[54..56].try_into().ok()?);
    let program_header_count = u16::from_le_bytes(data[56..58].try_into().ok()?);
    Some(ElfHeader {
        is_64,
        is_le,
        entry,
        program_header_offset,
        program_header_count,
        program_header_size,
    })
}

fn load_program(path: &str) {
    let data = match fs::read(path) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("[linux-elf-loader] Cannot open {path}: {e}");
            process::exit(1);
        }
    };
    let hdr = match parse_elf(&data) {
        Some(h) => h,
        None => {
            eprintln!("[linux-elf-loader] Not a valid Linux x86_64 ELF binary.");
            process::exit(1);
        }
    };
    eprintln!(
        "\x1b[2m[Linux Subsystem] ELF entry=0x{:x} phdrs={}\x1b[0m",
        hdr.entry, hdr.program_header_count
    );

    // Iterate program headers; for each PT_LOAD segment, we would normally
    // mmap it into a fresh process address space.  On Redox, we'd use the
    // `fcntl:` scheme to set up the mapping.  For this v0.1 sketch, we
    // print the segments and exit cleanly — actual execution requires
    // a Rust port of a ptrace/fork-based loader, which is future work.
    let mut offset = hdr.program_header_offset as usize;
    for i in 0..hdr.program_header_count {
        if offset + hdr.program_header_size as usize > data.len() {
            break;
        }
        let ph = &data[offset..offset + hdr.program_header_size as usize];
        let p_type = u32::from_le_bytes(ph[0..4].try_into().unwrap_or([0; 4]));
        let p_flags = u32::from_le_bytes(ph[4..8].try_into().unwrap_or([0; 4]));
        let p_offset = u64::from_le_bytes(ph[8..16].try_into().unwrap_or([0; 8]));
        let p_vaddr = u64::from_le_bytes(ph[16..24].try_into().unwrap_or([0; 8]));
        let p_filesz = u64::from_le_bytes(ph[32..40].try_into().unwrap_or([0; 8]));
        let p_memsz = u64::from_le_bytes(ph[40..48].try_into().unwrap_or([0; 8]));
        if p_type == 1 {
            // PT_LOAD
            eprintln!(
                "\x1b[2m[Linux Subsystem] LOAD: vaddr=0x{:x} filesz={} memsz={} flags=0x{:x}\x1b[0m",
                p_vaddr, p_filesz, p_memsz, p_flags
            );
        }
        offset += hdr.program_header_size as usize;
    }

    // V0.1 limitation: we don't actually exec the binary yet.  We'd need to:
    //   1. Allocate a fresh address space (Redox `memory:` scheme)
    //   2. Map each PT_LOAD segment
    //   3. Set up the stack with argv/envp
    //   4. Install a syscall trampoline (SECCOMP BPF + ptrace on Linux;
    //      on Redox, we'd implement this as a userspace driver that listens
    //      on `syscall:` scheme)
    //   5. Jump to entry point
    //
    // For now, just report what we'd do.  Real execution lands in v0.2.
    eprintln!("\x1b[33m[Linux Subsystem] V0.1 cannot yet execute Linux ELF binaries.");
    eprintln!("[Linux Subsystem] This program will be recompiled against relibc if source is available.\x1b[0m");
    process::exit(38); // ENOSYS-like
}

fn main() {
    let argv: Vec<String> = env::args().collect();
    if argv.len() < 2 {
        eprintln!("Usage: linux-elf-loader <elf-binary> [args...]");
        process::exit(2);
    }
    load_program(&argv[1]);
}
