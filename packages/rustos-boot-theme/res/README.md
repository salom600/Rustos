# RustOS Boot Theme Assets

This package contains static branding assets used at boot and login time.

## Files

| File | Purpose | Format |
|---|---|---|
| `boot-logo.txt` | ASCII boot logo (fallback if graphical boot unavailable) | UTF-8 text |
| `wallpaper.svg` | Default desktop wallpaper | SVG (renders at any size) |
| `os-release` | OS identification data | POSIX `os-release(5)` |
| `motd` | Message of the day shown on TTY login | UTF-8 text |

## Generating a binary boot logo

Future versions will include a binary boot logo for the Redox bootloader.
Redox's bootloader accepts a `BOOTLOADER_LOGO` env var pointing at a raw
 framebuffer image (640×480, 32bpp BGRA).  To generate one from this SVG:

```bash
# Requires: rsvg-convert, imagemagick
rsvg-convert -w 640 -h 480 wallpaper.svg > /tmp/wp.png
convert /tmp/wp.png -depth 8 -flip bgra:boot-logo-640x480.bgra
```

This is left as a manual step until it's automated in CI.
