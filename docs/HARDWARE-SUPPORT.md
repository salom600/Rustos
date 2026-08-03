# Hardware Support — Honest Status

> Last updated: 2026-01

This document lists what hardware RustOS currently supports, inherited from
Redox OS.  **These limits are not RustOS-specific — they apply to every
Redox-based distribution**, because RustOS uses Redox's kernel and drivers
unchanged.

## TL;DR

✅ **Best experience**: Boot in **QEMU** or **VirtualBox**.  This is what the ISO is designed and tested for.

⚠️ **Real hardware**: works on a small set of Intel-era PCs from ~2015–2021.  Read this page carefully before trying to install on bare metal.

❌ **Modern laptops (2022+)**: probably won't work.  No Wi-Fi, no modern GPU.

---

## What works

### CPUs
- ✅ x86_64 (Intel and AMD) — primary target
- ⚠️ aarch64 (ARM 64-bit) — experimental, not built by our CI
- ⚠️ riscv64 — experimental, not built by our CI

### Graphics (display only — no acceleration)
- ✅ Bochs VBE / QEMU std (virtual)
- ✅ VirtualBox Graphics Adapter (virtual)
- ✅ Intel iGPU — Tiger Lake (11th gen), Kaby Lake (7th gen) — **modesetting only**
  - As of January 2026, Redox has a basic Linux-DRM-style modesetting driver
    ([Phoronix coverage](https://www.phoronix.com/news/Redox-OS-Own-Intel-GPU-Driver))
  - **No GPU acceleration.** Software rendering only.
- ❌ Intel Arc GPUs — not yet
- ❌ AMD GPUs — all generations — not supported
- ❌ NVIDIA GPUs — not supported

### Storage
- ✅ SATA SSDs / HDDs (AHCI)
- ✅ NVMe SSDs (basic support, may have issues)
- ✅ IDE / legacy PATA (in QEMU)
- ✅ USB install media (read-only, during boot)
- ❌ USB storage at runtime — not supported
- ❌ SD card readers — not supported

### Networking
- ✅ Wired Ethernet — Intel PRO/1000 family (e1000), Realtek 8139
- ✅ Virtual NICs in QEMU/VirtualBox
- ❌ **Wi-Fi** — no runtime support at all
- ❌ Bluetooth — not supported

### Input
- ✅ USB keyboards + mice (during boot)
- ⚠️ USB input at runtime — limited
- ✅ PS/2 keyboards + mice
- ✅ Laptop touchpads (basic, no gestures)

### Audio
- ✅ Intel HD Audio (some chipsets)
- ❌ USB audio devices
- ❌ Bluetooth audio

### Other
- ❌ Webcams
- ❌ Printers
- ❌ Scanners
- ❌ Suspend / resume (laptop)
- ❌ External displays via HDMI/DP (multi-monitor)

---

## Recommended test hardware

If you want to install RustOS on real hardware and have it actually work,
look for a desktop PC with:

- Intel CPU, 7th–11th generation (Kaby Lake → Tiger Lake)
- Intel iGPU only (no discrete GPU)
- Wired Ethernet (no Wi-Fi dependency)
- SATA SSD for the install target
- USB keyboard + mouse (or PS/2)

A Lenovo ThinkCentre M710q or a Dell OptiPlex 3050 are good candidates.

---

## Why these limits?

Redox OS started in 2015 as a research microkernel.  It has a small team
(mostly Jeremy Soller + community contributors).  Driver development is
ongoing but slow — every driver must be written in Rust from scratch,
because Redox's microkernel ABI is not compatible with Linux drivers.

The Redox team's September 2025 development priorities post lists driver
work as the #1 focus area for 2026.  See:
- https://www.redox-os.org/news/development-priorities-2025-09
- https://www.redox-os.org/news/this-month-251231

## How to help

If you have a device that doesn't work and you want it to work:
1. Boot the RustOS ISO in QEMU first to confirm it boots at all.
2. Boot on your hardware.  Capture the serial log (kernel cmdline `console=com1`).
3. Open an issue in this repo with: hardware model, lspci output, serial log.
4. (Advanced) Write a driver!  Redox drivers live at https://gitlab.redox-os.org/redox-os/drivers.

## What "supports all drivers and all devices" actually means

The original brief asked for a system that "supports all drivers and all
devices, including all types of computers, laptops, and all components."

This is not possible in 2026 — for any operating system.  Even Windows and
Linux can't do this; they require vendors to ship drivers.  For Redox (and
therefore RustOS), the limit is sharper: every driver must be Rust-native
and the pool of drivers is small.

What we *can* honestly claim:
- ✅ Runs in QEMU and VirtualBox on **any** host (Intel/AMD/RISC-V host).
- ✅ Boots on a defined set of Intel-era PCs.
- ⚠️ Will boot on more devices as Redox adds drivers upstream.

We won't claim more than this.
