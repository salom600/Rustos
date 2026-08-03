# Building RustOS

## Prerequisites

### System packages (Ubuntu 24.04 / Debian 13)
```bash
sudo apt update
sudo apt install -y \
  podman fuse genext2fs make m4 perl \
  qemu-system-x86 qemu-utils tar wget \
  autoconf autopoint bison build-essential flex gperf \
  libfuse-dev libssl-dev pkg-config rsync unzip git ca-certificates
```

### Disk space
- **~14 GB** free during build (Redox + cookbook + toolchain + build artifacts)
- **~22 GB** free on GitHub Actions `ubuntu-latest` after `maximize-build-space`

### Memory
- **8 GB RAM minimum** for local builds (Podman is memory-hungry)
- **16 GB RAM recommended**

### CPU
- 4 cores minimum, 8+ recommended
- Build time scales roughly linearly with cores

## Build locally

```bash
git clone https://github.com/salom600/Rustos.git
cd Rustos

# Full end-to-end build + QEMU boot
bash scripts/build-local.sh --qemu
```

The script:
1. Clones Redox 0.9.0 into `./redox/`
2. Applies our overlays via `scripts/apply-overlays.sh`
3. Runs `./podman_bootstrap.sh -d` (one-time, ~10 min)
4. Runs `make all CONFIG_NAME=rustos` (~50 min)
5. Runs `make iso CONFIG_NAME=rustos` (~5 min)
6. Copies the result to `./rustos-x86_64.iso`

## Build via GitHub Actions

### On every push to `main`
- `lint.yml` runs (~2 min) — fast validation
- `build-iso.yml` runs (~90 min) — produces an ISO artifact (no release)

### On tag push (`v*`)
- `build-iso.yml` runs to completion
- A **GitHub Release** is created automatically with the ISO + checksum attached

### Nightly
- `nightly.yml` runs daily at 03:00 UTC
- Updates the rolling `nightly` tag/release

## Verify the ISO

```bash
# Headless boot test (90s) + serial-log marker check
bash scripts/verify-iso.sh rustos-x86_64.iso
```

You should see output ending in `✅ ISO appears bootable.`

## Booting in QEMU (interactive)

```bash
qemu-system-x86_64 \
  -cdrom rustos-x86_64.iso \
  -m 2048 -smp 2 \
  -serial stdio \
  -boot d
```

Press **Ctrl-A, X** to exit QEMU.

## Booting in VirtualBox

1. New VM → Linux (64-bit) → 2 GB RAM → 20 GB disk (optional)
2. Settings → Storage → Attach the ISO to the optical drive
3. Settings → Display → Enable 3D acceleration **off** (Redox doesn't use it)
4. Start the VM

## Booting on real hardware

⚠️ **Read [HARDWARE-SUPPORT.md](HARDWARE-SUPPORT.md) first.**  In short:

- ✅ Intel Tiger Lake / Kaby Lake iGPU — modesetting only, no acceleration
- ✅ Wired networking (Intel PRO/1000 family)
- ✅ Internal SATA SSDs/HDDs
- ❌ Wi-Fi, Bluetooth, USB hot-plug at runtime
- ❌ AMD/NVIDIA GPUs
- ❌ Most modern laptops

To flash to USB:
```bash
# Find your USB device (be careful!)
lsblk

# Flash (replace /dev/sdX with your USB device)
sudo dd if=rustos-x86_64.iso of=/dev/sdX bs=4M status=progress conv=fsync
sync
```

## Customising the build

### Change the package set
Edit `config/x86_64/rustos.toml` and add/remove entries in `[packages]`.
Any package name must correspond to a recipe in `redox/cookbook/recipes/`
(or our own `packages/` directory).

### Change the branding
- Edit `packages/rustos-boot-theme/res/wallpaper.svg`
- Edit `packages/rustos-boot-theme/res/boot-logo.txt`
- Edit the `os-release` and `motd` blocks in `config/x86_64/rustos.toml`

### Bump the Redox version
1. Update `REDOX_TAG=0.9.0` in `scripts/build-local.sh`
2. Update `REDOX_TAG=0.9.0` in `.github/workflows/build-iso.yml` (and `nightly.yml`)
3. Test locally before pushing

## Troubleshooting

### `podman: command not found`
Podman didn't install. Re-run the apt command from Prerequisites.

### `No space left on device`
You ran out of disk. The Redox build needs ~14 GB free.
- Local: clear `redox/cookbook/prefix` and `~/.local/share/containers`, then re-run.
- CI: increase `root-reserve-mb` in `.github/workflows/build-iso.yml`.

### `recipe 'X' not found`
You added a package to `rustos.toml` but it doesn't exist as a recipe.
Either remove it from the config, or create a recipe under `packages/X/recipe.toml`.

### QEMU smoke-test fails ("Boot marker not found")
The bootloader may have panicked. Download the `rustos-boot-log` artifact
from the failed Actions run and inspect the last 100 lines for the panic
message.  Common causes:
- Wrong `CONFIG_NAME` (must be `rustos`)
- Kernel config mismatch (try a clean build: `rm -rf redox/build/`)

### Podman "permission denied" on rootless socket
```bash
# Re-run user namespace setup
podman system migrate
```
