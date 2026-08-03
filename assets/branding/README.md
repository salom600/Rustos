# RustOS Branding Assets

Vector assets (SVG) for RustOS.  Rendered into the ISO by
`packages/rustos-boot-theme/`.

| File | Purpose |
|---|---|
| `logo.svg` | Gear + "R" mark, square aspect |
| `banner.svg` | Logo + "RustOS" wordmark, wide aspect |
| `wallpaper.svg` | Same as `packages/rustos-boot-theme/res/wallpaper.svg` |

To convert SVG to PNG (if needed):

```bash
rsvg-convert -w 1024 logo.svg -o logo.png
rsvg-convert -w 1920 banner.svg -o banner.png
```
