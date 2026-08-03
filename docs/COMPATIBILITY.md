# Program Compatibility — Honest Status

> Last updated: 2026-01

This is the document the original brief asked us to be most creative with —
"a deceptive interface that tricks users into believing that Windows and
Linux programs and device drivers are running."

We will not trick users. We will tell the truth, and we will deliver what
is technically achievable in 2026.

---

## Windows programs (.exe, .msi): ❌ Cannot run

### Why
Windows programs expect the Win32 API — `kernel32.dll`, `user32.dll`,
`gdi32.dll`, etc.  Implementing these requires either:

1. **Reimplementing Win32 from scratch in Rust** (ReactOS-style) — multi-decade effort.
2. **Porting Wine to Redox** — Redox has [publicly committed](https://www.redox-os.org/news/porting-strategy) to this, but it is not in any released image as of January 2026.

### What you can do today
Nothing.  No Windows binary will run on RustOS.

### What we plan to do
Track Redox's Wine porting effort.  When upstream ships a Wine port,
we will include it in `config/x86_64/rustos.toml` and release a new
RustOS version.  This is at least 6 months out, probably longer.

---

## Pre-built Linux binaries (.deb, .rpm, AppImage, ELF): ❌ Cannot run

### Why
Linux binaries assume the Linux kernel ABI (`syscall`, `/proc`, `/sys`,
`/dev` structure, signal semantics, etc.).  Redox has its own microkernel
ABI that is **not** Linux-compatible.

This is a deliberate design choice by Redox, [documented here](https://www.redox-os.org/news/porting-strategy):

> "Why Not a Linux Compatibility Layer? In short, effort and benefit…
> a better use of resources to focus on Redox platform services."

### What you can do instead
**Recompile** Linux programs against Redox's `relibc` (POSIX-ish libc).

`relibc` implements POSIX + many Linux/BSD functions in Rust.  Programs
that use only POSIX APIs (no `/proc`, no Linux-specific syscalls, no
`ioctl`s that depend on Linux internals) can be recompiled with the
Redox target (`x86_64-unknown-redox`) and will run on RustOS.

As of late 2025, Redox can run: `git`, `python`, `gcc`, `cargo`, `rustc`,
`bash`, `vim`, `gnu make`, `cmake`.  See:
- https://doc.redox-os.org/book/programs-libraries.html
- https://www.redox-os.org/news/porting-strategy

### What you cannot do
- Run a `.deb` directly
- Run an AppImage
- Run a Docker container
- Run a Flatpak
- Run a `snap`
- Run Steam (Linux version)
- Run any pre-compiled binary you downloaded

These all require a Linux kernel.  RustOS does not have one.

---

## Linux device drivers (`.ko` kernel modules): ❌ Cannot run

### Why
Linux kernel modules are compiled against the Linux kernel's internal ABI.
They cannot run on a non-Linux kernel.  This is true for *every* non-Linux
OS (Windows, macOS, FreeBSD, Redox).

### What RustOS does instead
- Uses Rust-native drivers from the Redox project
- Cannot load Linux `.ko` files at all
- Cannot use Linux firmware blobs that depend on Linux kernel interfaces

Some firmware blobs (e.g. Intel iGPU firmware) are not Linux-specific
and may be loaded by Redox drivers — but this is per-driver, not a
general feature.

---

## Source-level portability: ✅ Possible with effort

If you have the source code of a Linux program, you can often port it:

### Easy cases (just recompile)
- Pure-Rust crates with no Linux-specific deps
- C/C++ programs using only POSIX APIs (`libc`, no `/proc`/`/sys`)

### Medium cases (small patches needed)
- Programs that use `epoll` → port to Redox's `event` scheme
- Programs that read `/proc/cpuinfo` → use a Redox equivalent
- Programs that use Linux `ioctl`s → may need rewrites

### Hard cases (significant rewrites)
- Programs depending on `systemd`
- Programs depending on `dbus` (Redox has a different IPC)
- Programs depending on Linux graphics stack (DRM/KMS, Mesa)

### Impossible cases
- Programs requiring a Linux kernel module
- Programs requiring Wine/Windows
- Programs requiring cgroups / namespaces (Docker, container runtimes)

---

## The "deceptive interface" question

The user's brief proposed an interface that "tricks users into believing
that Windows and Linux programs and device drivers are running."

We will not build this, for three reasons:

1. **It's not technically possible** in 2026 on a Rust microkernel.
   We can't run Windows or Linux binaries, period.  No UI can change that.

2. **It would be dishonest.**  Telling users "this Windows app will run"
   when it won't is fraud.  We won't ship that.

3. **It's not what users actually want.**  Users want their programs to
   *actually run*, not to be tricked into thinking they will.

What we *do* ship instead:

- ✅ A modern, polished UX (COSMIC apps, fish, app store) that makes
  RustOS feel like a "real" OS — because it is.
- ✅ A welcome wizard that **honestly explains** what works and what doesn't.
- ✅ An app store that lists **actually portable** software — programs
  we've verified compile against `relibc` and run on Redox.
- ✅ A clear roadmap (see [ROADMAP.md](ROADMAP.md)) for future compatibility
  work, tracking Redox's Wine porting effort.

This is what honesty looks like in 2026.
