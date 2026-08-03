---
title: "[CI] Build failure on {{ REF }}"
labels:
  - ci-failure
  - bug
---

## 🚨 Build failure detected

The latest CI run failed and needs triage. The "automatic repair strategy" of this project is:
1. This issue is automatically created on the first failure.
2. The next push should include a fix in the same commit message (`Fixes #N`).
3. The issue auto-closes when the fix lands on `main`.

### Run details
- **Ref**: `{{ REF }}`
- **Commit**: [`{{ COMMIT_SHA }}`](https://github.com/salom600/Rustos/commit/{{ COMMIT_SHA }})
- **Run log**: [{{ RUN_URL }}]({{ RUN_URL }})

### Suggested triage
1. Click the **Run log** link above and download the failed job's logs.
2. Search for the first `::error::` annotation — that is usually the root cause.
3. Common causes & fixes:

   | Symptom | Likely cause | Fix |
   |---|---|---|
   | `podman: command not found` | apt cache stale | Re-run, or pin Podman version |
   | `No space left on device` | Disk ran out during build | Increase `root-reserve-mb` in `build-iso.yml`, or remove more caches |
   | `recipe 'X' not found` | Missing `recipe.toml` under `packages/X/` | Add the recipe, or remove from `config/x86_64/rustos.toml` |
   | `error[E0463]: can't find crate` | Rust target not installed | Check `cookbook/recipes/X/recipe.toml`'s `[build]` section |
   | `genext2fs: not found` | Missing apt dep | Add `genext2fs` to the apt install line in `build-iso.yml` |
   | QEMU smoke-test "Boot marker not found" | Bootloader failed, kernel panic, or wrong serial config | Download `rustos-boot-log` artifact and inspect |

4. After applying the fix, push to `main` (or the same PR branch). The build will re-run automatically.
5. When the build is green, append a comment with the artifact URL and **close this issue**.

### Build pipeline reference
- Workflow: `.github/workflows/build-iso.yml`
- Build script: `scripts/apply-overlays.sh` + Redox `make all CONFIG_NAME=rustos`
- Architecture: Redox OS 0.9.0 + RustOS overlay (see `docs/ARCHITECTURE.md`)
