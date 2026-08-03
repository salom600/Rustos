# RustOS App Store — Catalog Format

This directory holds the future GUI front-end for the RustOS App Store.
For v0.1, the catalog is a static Rust constant inside
`packages/rustos-store/source/src/main.rs`.

Future versions (v0.3.0 — see ROADMAP.md) will fetch a JSON catalog from:

    https://raw.githubusercontent.com/salom600/Rustos/main/packages/rustos-store/catalog.json

The catalog schema (planned):

```json
{
  "version": "1.0",
  "updated": "2026-01-15T00:00:00Z",
  "apps": [
    {
      "slug": "helix",
      "name": "Helix",
      "description": "Modal text editor",
      "package": "helix",
      "size_mb": 14,
      "category": "development",
      "screenshots": ["..."],
      "homepage": "https://helix-editor.com",
      "license": "MPL-2.0"
    }
  ]
}
```
