# RustOS Boot Theme

This directory holds source assets for the boot + login experience.
The actual rendered assets are baked into the ISO via
`packages/rustos-boot-theme/res/`.

| File | Purpose |
|---|---|
| `boot-logo.txt` | ASCII art shown by the bootloader fallback path |
| `boot-logo.svg` | Vector version of the boot logo (not yet rendered to framebuffer) |
| `wallpaper.svg` | Default desktop wallpaper |
| `theme.toml` | Color palette + fonts (consumed by future Orbital theme code) |
