# RustOS Architecture

## High-level pipeline

```
┌────────────────────────────────────────────────────────────────────┐
│                         User pushes to git                          │
│                         (main / v-tag / nightly)                   │
└─────────────────────────────────────┬────────────────────────────────┘
                                       │
                                       ▼
            ┌─────────────────────────────────────────────┐
            │            GitHub Actions runner            │
            │            ubuntu-latest (4 vCPU, 16 GB)    │
            │            after maximize-build-space:      │
            │            ~22 GB free on /                  │
            └─────────────────────┬───────────────────────────┘
                                  │
                                  ▼
   ┌──────────────────────────────────────────────────────────────┐
   │ Step 1: git clone https://gitlab.redox-os.org/redox-os/redox │
   │         --branch 0.9.0 --depth=1  →  ./redox                │
   └──────────────────────────────┬───────────────────────────────┘
                                  │
                                  ▼
   ┌──────────────────────────────────────────────────────────────┐
   │ Step 2: bash scripts/apply-overlays.sh redox                 │
   │   • cp .config              → redox/.config                  │
   │   • cp config/x86_64/rustos.toml → redox/config/x86_64/      │
   │   • cp -r packages/*        → redox/cookbook/recipes/        │
   │   • cp -r assets/branding   → redox/recipes/orbital/res/      │
   └──────────────────────────────┬───────────────────────────────┘
                                  │
                                  ▼
   ┌──────────────────────────────────────────────────────────────┐
   │ Step 3: ./podman_bootstrap.sh -d                              │
   │   • installs Podman deps in rootless container                │
   │   • downloads precompiled Rust toolchain (redoxer)            │
   │   • clones cookbook/recipes into redox/cookbook/recipes/      │
   └──────────────────────────────┬───────────────────────────────┘
                                  │
                                  ▼
   ┌──────────────────────────────────────────────────────────────┐
   │ Step 4: make all CONFIG_NAME=rustos ARCH=x86_64              │
   │   • builds kernel (Rust)                                      │
   │   • builds drivers (Rust)                                    │
   │   • cross-compiles all recipes via cookbook                   │
   │   • assembles filesystem image (genext2fs)                   │
   └──────────────────────────────┬───────────────────────────────┘
                                  │
                                  ▼
   ┌──────────────────────────────────────────────────────────────┐
   │ Step 5: make iso CONFIG_NAME=rustos ARCH=x86_64              │
   │   • bundles kernel + initfs + filesystem into a bootable ISO │
   │   • uses Redox's own bootloader (BIOS + UEFI)                 │
   └──────────────────────────────┬───────────────────────────────┘
                                  │
                                  ▼
   ┌──────────────────────────────────────────────────────────────┐
   │ Step 6: QEMU smoke-test (60s, headless)                      │
   │   • boot ISO, capture serial log                             │
   │   • grep for "RustOS" | "redox" | "orbital" | "login:"      │
   └──────────────────────────────┬───────────────────────────────┘
                                  │
                                  ▼
   ┌──────────────────────────────────────────────────────────────┐
   │ Step 7: upload-artifact + (on tag) softprops/gh-release      │
   │   • rustos-x86_64.iso  +  rustos-x86_64.iso.sha256           │
   └──────────────────────────────────────────────────────────────┘
```

## Layers in the resulting ISO

| Layer | Source | Language | Purpose |
|---|---|---|---|
| Bootloader | Redox `bootloader` recipe | Rust | BIOS + UEFI boot, loads kernel |
| Kernel | Redox `kernel` recipe | Rust | Microkernel — sched, mem, IPC |
| Initfs | Redox `initfs` recipe | Rust | Initial RAM filesystem, loads drivers |
| Drivers | Redox `drivers` recipe | Rust | Disk, network, GPU (modesetting), input |
| Orbital (DE) | Redox `orbital` recipe | Rust | Window manager / display server |
| COSMIC apps | Redox `cosmic-*` recipes | Rust | Files, Terminal, Editor |
| Shell | Redox `fish` recipe | Rust | fish 4.0 (100% Rust since Dec 2024) |
| Coreutils | Redox `coreutils` recipe | Rust | ls, cat, cp, mv, etc. |
| **RustOS packages** | `packages/*` in this repo | Rust | Welcome wizard, login greeter, app store |
| Branding assets | `packages/rustos-boot-theme` | SVG/text | Boot logo, wallpaper, motd |

## Why this design (and not a from-scratch kernel?)

A from-scratch Rust OS that supports real hardware in 2026 is a multi-year,
multi-person effort.  Redox has been in development since 2015 and still
doesn't ship Wi-Fi or GPU acceleration.  Building on top of Redox:

- ✅ Inherits 10 years of driver work
- ✅ Produces a real, bootable ISO today
- ✅ Lets our customisation work focus on UX (branding, app store, welcome)
- ✅ Lets us stay honest about what works (a from-scratch kernel would
   over-promise and under-deliver)

## Why we don't fork Redox

A fork would mean:
- Maintaining a divergent copy of the entire Redox tree
- Manual rebases on every upstream release
- Harder for contributors to navigate (where is "our" code?)

Instead, we **layer on top of Redox**:
- Our repo is small (~50 KB of config + Rust sources)
- The pinned Redox tag lives in two files: `scripts/build-local.sh` and `.github/workflows/build-iso.yml`
- Bumping to a new Redox release is a single-line change
- All our code is in `packages/`, `config/`, `overlays/`, `scripts/` — easy to review

## The "deceptive interface" goal

The user's original brief asked for "a deceptive interface that tricks users
into believing that Windows and Linux programs and device drivers are running."

Honest answer: **this is not achievable in 2026 on a Rust microkernel OS**,
and we will not pretend otherwise.  What we *can* do — and have done — is:

1. **Source-level Linux compatibility** via Redox's `relibc`.  Programs that
   use only POSIX APIs can be recompiled against Redox and run unchanged.
2. **A consistent, polished UX** so users feel they're using a "real" OS —
   because they are.  COSMIC apps + fish + app store + welcome wizard =
   a daily-driver feel even if not a daily-driver reality yet.
3. **A clear roadmap** (see `ROADMAP.md`) toward the future Wine-on-Redox
   work that Redox itself has committed to.

See `COMPATIBILITY.md` for the honest technical breakdown.
