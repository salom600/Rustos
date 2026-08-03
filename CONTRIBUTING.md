# Contributing to RustOS

Thank you for your interest!  This document covers the basics.

## Project orientation

RustOS is **not a fork** of Redox — it's a thin overlay.  All of our code
lives in these directories:

| Path | What goes here |
|---|---|
| `config/x86_64/rustos.toml` | Package selection + filesystem layout |
| `packages/<name>/` | Custom Redox cookbook recipes (each must have `recipe.toml` + Rust source) |
| `overlays/` | Static config files (themes, installer config) copied into the image |
| `scripts/` | Local + CI build helpers |
| `.github/workflows/` | CI pipelines |
| `docs/` | User-facing documentation |
| `assets/branding/` | Logos + wallpapers (SVG) |

## Workflow

1. **Fork** the repo.
2. **Branch**: `git checkout -b feat/my-feature`.
3. **Make changes**.
4. **Validate locally**:
   ```bash
   make lint          # fast, ~2 min
   ```
5. **If you changed packages or config**, build the ISO locally to confirm:
   ```bash
   make build         # ~60-90 min
   make verify        # ~90s QEMU smoke-test
   ```
6. **Push + open a PR**.  CI will run `lint.yml` + `build-iso.yml`.

## Commit message conventions

- `feat(scope): ...` — new feature
- `fix(scope): ...` — bug fix
- `docs: ...` — documentation only
- `chore: ...` — tooling, deps, CI config
- `refactor(scope): ...` — code restructure, no behavior change

Where `scope` is one of: `config`, `packages`, `scripts`, `ci`, `docs`, `branding`.

## Adding a new package to the image

1. Create `packages/<name>/recipe.toml` (see `packages/rustos-welcome/recipe.toml` for a template).
2. If the package has Rust source: create `packages/<name>/source/Cargo.toml` + `src/main.rs`.
3. Add the package name to `config/x86_64/rustos.toml` under `[packages]`.
4. Run `make lint` to validate the TOML.
5. (Optional) Run `make build` to confirm it compiles for Redox.

## Reporting bugs

Open an issue with:
- What you expected
- What actually happened
- The exact command you ran
- Output of `cat /etc/os-release` (if you booted RustOS)
- The relevant log (boot.log for boot issues, GitHub Actions log for build issues)

## Code of conduct

Be excellent to each other.  Disagreements are fine; personal attacks are not.

## License

By contributing, you agree your contributions are licensed under the MIT
license (see [LICENSE](LICENSE)).
