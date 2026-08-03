# RustOS Roadmap

This roadmap tracks the work needed to turn RustOS from a "Redox config
variant" into a polished daily-driver OS.  Items are ordered by
dependency, not by date — dates are estimates only and depend on
upstream Redox progress.

---

## v0.1.0 — Aurora (current)

**Theme**: First bootable, branded ISO with custom Rust userspace.

- ✅ Custom Redox config (`config/x86_64/rustos.toml`)
- ✅ GitHub Actions CI producing downloadable ISOs
- ✅ GitHub Releases on tag push
- ✅ Nightly rolling release
- ✅ `rustos-welcome` first-run wizard (Rust)
- ✅ `rustos-welcome-screen` login greeter (Rust, CLI prototype)
- ✅ `rustos-store` app store front-end (Rust, CLI prototype)
- ✅ `rustos-boot-theme` branding assets (SVG wallpaper, ASCII boot logo)
- ✅ Custom `os-release`, motd, `/etc/rustos/branding.toml`
- ✅ Honest docs: HARDWARE-SUPPORT.md, COMPATIBILITY.md

## v0.2.0 — Graphical Login

**Theme**: Replace CLI greeter with a libcosmic-based greeter.

- [ ] Port `rustos-welcome-screen` to libcosmic (Iced-based GUI)
- [ ] Add wallpaper rendering at login
- [ ] Add user list + avatar picker
- [ ] Multi-language support (start with EN, AR, ES)
- [ ] Accessibility: large-text mode, high-contrast theme

## v0.3.0 — App Store v2

**Theme**: Real package catalog with one-click install.

- [ ] Move catalog from static Rust constant → fetched JSON index
- [ ] Host index in this repo at `packages/rustos-store/catalog.json`
- [ ] Add categories (Dev tools, Games, Productivity, etc.)
- [ ] Add screenshots + descriptions per app
- [ ] Add "Recently updated" feed
- [ ] GUI front-end using libcosmic
- [ ] Verify each catalog entry actually builds + runs on Redox (CI gate)

## v0.4.0 — Driver Surface Expansion

**Theme**: Pull in upstream Redox driver work as it lands.

- [ ] Track Redox Intel GPU driver progress (modesetting → acceleration)
- [ ] Add Wi-Fi driver when upstream ships one
- [ ] Add USB hot-plug support when upstream ships it
- [ ] Test on at least 5 real-hardware configurations
- [ ] Publish a hardware compatibility list

## v0.5.0 — Live + Installer

**Theme**: Make installation to real hardware easy and safe.

- [ ] Graphical installer (libcosmic)
- [ ] Live mode by default (no install required to try)
- [ ] Disk partitioning UI
- [ ] Dual-boot alongside Windows/Linux (where feasible)
- [ ] Encrypted install (LUKS-like — depends on Redox crypto work)
- [ ] Post-install first-boot wizard

## v0.6.0 — Gaming Foundations

**Theme**: Make RustOS attractive to game developers.

- [ ] Vulkan or Mesa port (depends on Redox graphics stack)
- [ ] Native Rust game runtime examples (Bevy, Macroquad)
- [ ] `rustos-game-portal` — a small launcher for Rust games
- [ ] Document how to compile a Bevy game for Redox target
- [ ] Document gamepad input (depends on Redox input stack)

## v0.7.0 — Wine Integration

**Theme**: Begin running Windows programs, when upstream Redox ships Wine.

- [ ] Track Redox Wine porting effort (https://www.redox-os.org/news/porting-strategy)
- [ ] When upstream ships: add `wine` package to `rustos.toml`
- [ ] Document which Windows programs actually run
- [ ] Add `rustos-wine-helper` — a small wrapper that handles prefix setup

## v1.0.0 — First Stable

**Theme**: Daily-driver-ready for a defined set of hardware.

- [ ] All v0.2–v0.7 items complete
- [ ] Published hardware compatibility list (≥10 verified configurations)
- [ ] Published software compatibility list (≥50 verified programs)
- [ ] Documentation complete (user guide, dev guide, porting guide)
- [ ] At least 3 active maintainers
- [ ] Security policy + CVE response process

---

## Out of scope (intentionally)

These items are deliberately **not** on the roadmap:

- **Running Linux binaries directly** — would require a Linux compatibility
  layer that Redox has explicitly rejected.  Not happening.

- **Running Windows binaries directly** (without Wine) — would require
  reimplementing Win32.  Not happening.

- **Custom kernel from scratch** — Redox is the base, full stop.  We are
  not rewriting a kernel.

- **COSMIC compositor on Redox** — Redox uses Orbital.  We use COSMIC
  *apps*, not the COSMIC compositor.

- **Mobile/ARM daily-driver** — Redox aarch64 is experimental.  Out of scope.

---

## How to contribute

Pick an unchecked box above, open an issue, and start a PR.  All work goes
through the standard fork + PR workflow on this repo.

For questions about whether something is feasible, check:
- Redox docs: https://doc.redox-os.org/book/
- Redox news: https://www.redox-os.org/news/
- This repo's docs: `docs/HARDWARE-SUPPORT.md`, `docs/COMPATIBILITY.md`

If you're not sure, ask in a Discussion or Issue first.
