# RustOS

> A **Rust-forward operating system** built on the [Redox OS](https://www.redox-os.org/) microkernel.  Ships a custom Rust userspace (fish 4.0 shell, COSMIC Files/Terminal/Editor, Redox's own Rust coreutils), custom branding, a built-in app store, and a first-run welcome wizard.  Builds unattended in GitHub Actions and produces a downloadable bootable ISO.

[![Build ISO](https://github.com/salom600/Rustos/actions/workflows/build-iso.yml/badge.svg?branch=main)](https://github.com/salom600/Rustos/actions/workflows/build-iso.yml)
[![Nightly](https://github.com/salom600/Rustos/actions/workflows/nightly.yml/badge.svg)](https://github.com/salom600/Rustos/actions/workflows/nightly.yml)
[![Lint](https://github.com/salom600/Rustos/actions/workflows/lint.yml/badge.svg)](https://github.com/salom600/Rustos/actions/workflows/lint.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

---

## 🎯 What this is — and isn't

### What it is
- **A custom distribution variant of Redox OS**, defined by `config/x86_64/rustos.toml`.
- **Fully Rust userspace**: shell, coreutils, terminal, editor, file manager, app store, welcome wizard — all Rust.
- **Built in CI**: every push to `main` and every tag push triggers a GitHub Actions build that produces a downloadable bootable ISO.
- **Custom branding**: boot logo, wallpaper, login greeter, OS-release metadata.
- **Honest about limits**: see [HARDWARE-SUPPORT.md](docs/HARDWARE-SUPPORT.md) and [COMPATIBILITY.md](docs/COMPATIBILITY.md).

### What it is NOT (yet)
- ❌ **Cannot run Windows binaries.**  Redox's Wine port is aspirational, not shipping.  See [COMPATIBILITY.md](docs/COMPATIBILITY.md).
- ❌ **Cannot run pre-built Linux binaries.**  Redox is *source-compatible* with many Linux programs via `relibc` (POSIX-ish), but you must recompile.  `.deb`/`.rpm`/AppImage files do not run.
- ❌ **Does not have full GPU acceleration.**  As of January 2026, Redox only has modesetting on Intel Tiger Lake / Kaby Lake iGPUs.  No AMD/NVIDIA.
- ❌ **Does not ship the full COSMIC desktop.**  Redox uses its own Orbital desktop.  We include the COSMIC *applications* (Files, Terminal, Editor), which Redox officially ports.
- ❌ **Does not support Wi-Fi, USB hot-plug, or Bluetooth** at runtime.  See [HARDWARE-SUPPORT.md](docs/HARDWARE-SUPPORT.md).

These limits are **inherited from Redox OS** and apply to every Redox-based distribution.  We do not promise features Redox itself does not have.  What we *do* promise: a reproducible, branded, Rust-first OS that you can build, run in QEMU/VirtualBox, and modify.

---

## 🚀 Quick start

### Option 1 — Download a pre-built ISO
1. Go to the [Releases page](https://github.com/salom600/Rustos/releases) and download the latest `rustos-x86_64.iso`.
2. (Optional) Verify the checksum:
   ```bash
   sha256sum -c rustos-x86_64.iso.sha256
   ```
3. Boot the ISO in QEMU or VirtualBox:
   ```bash
   qemu-system-x86_64 -cdrom rustos-x86_64.iso -m 2048 -smp 2 -serial stdio -boot d
   ```

### Option 2 — Build it yourself locally
```bash
git clone https://github.com/salom600/Rustos.git
cd Rustos

# Install build deps (Ubuntu/Debian)
sudo apt install podman fuse genext2fs make m4 perl qemu-system-x86 \
  qemu-utils tar wget autoconf autopoint bison build-essential flex \
  gperf libfuse-dev libssl-dev pkg-config rsync unzip git

# Build (and optionally boot in QEMU)
bash scripts/build-local.sh --qemu
```
Build time: ~60–90 min on a 4-core machine.

### Option 3 — Build via GitHub Actions (no local toolchain needed)
1. Fork this repo.
2. Push a tag: `git tag v0.1.0 && git push origin v0.1.0`.
3. Wait ~90 minutes; download the ISO from the [Releases page](https://github.com/salom600/Rustos/releases).

---

## 🏗️ Project structure

```
Rustos/
├── .config                       # Tells Redox build system: ARCH + CONFIG_NAME
├── .github/
│   ├── workflows/
│   │   ├── build-iso.yml        # Main ISO build (90 min)
│   │   ├── nightly.yml           # Daily rolling build
│   │   └── lint.yml              # Fast TOML/yaml/script validation
│   └── ISSUE_TEMPLATE/
│       └── build-failure.md      # Auto-created on CI failure
├── config/
│   └── x86_64/
│       └── rustos.toml           # 🎯 The distribution definition
├── packages/                    # Custom Redox cookbook recipes
│   ├── rustos-welcome/          # First-run welcome wizard (Rust)
│   ├── rustos-welcome-screen/   # Login greeter (Rust)
│   ├── rustos-store/            # App store front-end (Rust)
│   └── rustos-boot-theme/       # Boot logo + wallpaper assets
├── scripts/
│   ├── apply-overlays.sh        # Injects our config + packages into Redox
│   ├── build-local.sh           # End-to-end local build
│   ├── fetch-redox.sh           # Just clone upstream Redox
│   └── verify-iso.sh            # QEMU smoke-test of the ISO
├── docs/
│   ├── ARCHITECTURE.md
│   ├── BUILDING.md
│   ├── HARDWARE-SUPPORT.md      # Honest about what works
│   ├── COMPATIBILITY.md         # Honest about Linux/Windows compat
│   └── ROADMAP.md
├── assets/branding/             # Logos, screenshots
├── Makefile                     # Convenience targets
├── LICENSE
└── README.md
```

---

## 🔁 CI/CD pipeline

| Workflow | Trigger | Runtime | Output |
|---|---|---|---|
| `lint.yml` | every push/PR | ~2 min | Validation pass/fail |
| `build-iso.yml` | push to `main`, tags `v*`, manual | ~90 min | `rustos-x86_64.iso` artifact + GitHub Release on tag |
| `nightly.yml` | daily 03:00 UTC, manual | ~90 min | Rolling `nightly` release |

### Automatic repair strategy
When a build fails, `build-iso.yml` automatically opens a tracking issue (`.github/ISSUE_TEMPLATE/build-failure.md`) with:
- Direct link to the failed run
- Common causes & fixes lookup table
- Triage instructions

The issue auto-closes when a green build lands on `main`.

We deliberately do **not** auto-rewrite code on failure — that's unsafe.  Instead we surface failures immediately and provide the human (you) with the context needed to fix them in the next commit.  See [`docs/ROADMAP.md`](docs/ROADMAP.md) for plans to add automated error-classification.

---

## 🧱 Architecture

RustOS is a **drop-in configuration** on top of upstream Redox OS.  We don't fork Redox — we clone it at a pinned tag, then apply our config + custom packages + branding.  This means:

- **Upstream Redox bug fixes** flow in automatically when we bump the pinned tag in `scripts/build-local.sh` (or `build-iso.yml`).
- **Our customisations** are isolated in this repo and reviewable in PRs.
- **The build is reproducible** — the same tag always produces the same ISO (modulo upstream cookbook recipe changes).

See [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) for the full diagram.

---

## 📜 License

MIT — see [LICENSE](LICENSE).

This project redistributes Redox OS components under their respective licenses (MIT).  See https://doc.redox-os.org/book/license.html for Redox licensing details.

---

## 🙏 Acknowledgements

- [Redox OS](https://www.redox-os.org/) — Jeremy Soller and the Redox community, for the only mature Rust microkernel OS.
- [System76 COSMIC](https://system76.com/cosmic) — for the COSMIC apps we ship.
- [fish shell](https://fishshell.com/) — for going 100% Rust in 4.0.
- [uutils/coreutils](https://github.com/uutils/coreutils) — for proving Rust coreutils can be production-grade.
