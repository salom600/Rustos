# =============================================================================
# RustOS — top-level Makefile
# =============================================================================
# Convenience targets that wrap scripts/*.sh so users don't have to remember
# the exact incantations.
#
# These targets assume you want to do everything locally.  For CI, the
# GitHub Actions workflow is the source of truth (see
# .github/workflows/build-iso.yml).
# =============================================================================

REDUX_DIR ?= redox
CONFIG_NAME ?= rustos
ARCH ?= x86_64

.DEFAULT_GOAL := help

.PHONY: help fetch apply build iso verify clean lint release

help: ## Show this help
        @awk 'BEGIN {FS = ":.*##"; printf "Usage:\n  make \033[36m<target>\033[0m\n\nTargets:\n"} \
             /^[a-zA-Z_-]+:.*?##/ { printf "  \033[36m%-12s\033[0m %s\n", $$1, $$2 }' \
             $(MAKEFILE_LIST)

fetch: ## Clone upstream Redox OS (depth 1, tag 0.9.0)
        @bash scripts/fetch-redox.sh $(REDUX_DIR)

apply: ## Apply RustOS overlays into ./redox/
        @bash scripts/apply-overlays.sh $(REDUX_DIR)

build: fetch apply ## Full local build (fetch + apply + bootstrap + make all + iso)
        @bash scripts/build-local.sh

iso: ## Just run `make live` against an already-built tree
        @if [ ! -d $(REDUX_DIR) ]; then echo "Run 'make build' first."; exit 1; fi
        @cd $(REDUX_DIR) && make live CONFIG_NAME=$(CONFIG_NAME) ARCH=$(ARCH)

verify: ## Boot the produced ISO in QEMU for 90s and check for boot markers
        @bash scripts/verify-iso.sh rustos-x86_64.iso

lint: ## Validate TOML/yaml/script syntax (fast, <2 min)
        @python3 -c "import glob, yaml; [yaml.safe_load(open(f)) for f in glob.glob('.github/workflows/*.yml')]; print('YAML OK')"
        @python3 -c "import glob; [__import__('tomllib' if __import__('sys').version_info >= (3,11) else 'toml').loads(open(f).read()) for f in glob.glob('config/**/*.toml', recursive=True)]; print('TOML OK')"
        @if command -v shellcheck >/dev/null; then shellcheck scripts/*.sh; fi

clean: ## Remove build artifacts (keeps ./redox/ for incremental builds)
        @rm -f rustos-x86_64.iso rustos-x86_64.iso.sha256 boot.log
        @echo "Cleaned artifacts. (./redox/ preserved — run 'make clean-all' to remove it too.)"

clean-all: clean ## Also remove ./redox/ and Podman cache
        @rm -rf $(REDUX_DIR)
        @rm -rf ~/.local/share/containers/storage
        @echo "Removed $(REDUX_DIR) and Podman cache."

release: ## Tag the current HEAD as a release (interactive)
        @test -n "$(VERSION)" || (echo "Usage: make release VERSION=0.1.0"; exit 1)
        @git tag -s v$(VERSION) -m "RustOS v$(VERSION)"
        @git push origin v$(VERSION)
        @echo "Pushed tag v$(VERSION). Watch CI at:"
        @echo "  https://github.com/salom600/Rustos/actions"
