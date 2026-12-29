# Makefile for Music Theory in Rust

# ANSI color codes
BLUE := \033[1;34m
GREEN := \033[1;32m
YELLOW := \033[1;33m
RED := \033[1;31m
CYAN := \033[1;36m
RESET := \033[0m

# Variables
PROJECT_NAME := "Music Theory in Rust"
CODE_NAME := "mt-rs"
CARGO_TARGET_DIR ?= $(CURDIR)/target
BIN_DIR := $(CARGO_TARGET_DIR)/bin
MODE := debug
export CARGO_TARGET_DIR
TARGET := $(CARGO_TARGET_DIR)/$(MODE)
GIT_COMMIT := $(shell git rev-parse --short HEAD 2>/dev/null || echo "unknown")
GIT_BRANCH := $(shell git rev-parse --abbrev-ref HEAD 2>/dev/null || echo "unknown")
BUILD_TIME := $(shell date -u '+%Y-%m-%dT%H:%M:%SZ')
RUST_VERSION := $(shell rustc --version 2>/dev/null || echo "unknown")

# List of binaries to build and install
BINARIES := mt

# Git remotes to push to
GIT_REMOTES := macpro github codeberg
REMOTE_macpro := ssh://macpro.local:23231/music-comp/$(CODE_NAME).git
REMOTE_github := git@github.com:music-comp/$(CODE_NAME).git
REMOTE_codeberg := ssh://git@codeberg.org/music-comp/$(CODE_NAME).git


# Default target
.DEFAULT_GOAL := help

# Help target
.PHONY: help
help:
	@echo ""
	@echo "$(CYAN)╔══════════════════════════════════════════════════════════╗$(RESET)"
	@echo "$(CYAN)║$(RESET) $(BLUE)$(PROJECT_NAME) Build System$(RESET)                        $(CYAN)║$(RESET)"
	@echo "$(CYAN)╚══════════════════════════════════════════════════════════╝$(RESET)"
	@echo ""
	@echo "$(GREEN)Building:$(RESET)"
	@echo "  $(YELLOW)make build$(RESET)            - Build all binaries ($(BINARIES))"
	@echo "  $(YELLOW)make build-release$(RESET)    - Build optimized release binaries"
	@echo "  $(YELLOW)make build MODE=release$(RESET) - Build with custom mode"
	@echo ""
	@echo "$(GREEN)Testing & Quality:$(RESET)"
	@echo "  $(YELLOW)make test$(RESET)             - Run all tests"
	@echo "  $(YELLOW)make lint$(RESET)             - Run fmt + six Clippy states"
	@echo "  $(YELLOW)make format$(RESET)           - Format all code with rustfmt"
	@echo "  $(YELLOW)make coverage$(RESET)         - Generate test coverage report"
	@echo "  $(YELLOW)make coverage-html$(RESET)    - Generate HTML coverage report"
	@echo "  $(YELLOW)make coverage-check$(RESET)   - Verify coverage meets 90% threshold"
	@echo "  $(YELLOW)make docs$(RESET)             - Build rustdoc (warnings as errors)"
	@echo "  $(YELLOW)make check$(RESET)            - Build + lint + test"
	@echo "  $(YELLOW)make check-all$(RESET)        - Build + lint + tests + coverage + docs"
	@echo ""
	@echo "$(GREEN)Dependencies:$(RESET)"
	@echo "  $(YELLOW)make check-deps$(RESET)       - Check for outdated dependencies"
	@echo "  $(YELLOW)make deps$(RESET)             - Update dependencies"
	@echo ""
	@echo "$(GREEN)Cleaning:$(RESET)"
	@echo "  $(YELLOW)make clean$(RESET)            - Clean bin directory"
	@echo "  $(YELLOW)make clean-all$(RESET)        - Full clean (cargo clean)"
	@echo ""
	@echo "$(GREEN)Publishing:$(RESET)"
	@echo "  $(YELLOW)make publish$(RESET)          - Publish all crates to crates.io"
	@echo "  $(YELLOW)make publish-dry-run$(RESET)  - Verify crates are ready to publish"
	@echo "  $(YELLOW)make publish-one CRATE=name$(RESET) - Publish a single crate"
	@echo ""
	@echo "$(GREEN)Utilities:$(RESET)"
	@echo "  $(YELLOW)make push$(RESET)             - Push to all configured remotes"
	@echo "  $(YELLOW)make remotes$(RESET)          - Configure git remotes"
	@echo "  $(YELLOW)make tracked-files$(RESET)    - Save list of tracked files"
	@echo ""
	@echo "$(GREEN)Information:$(RESET)"
	@echo "  $(YELLOW)make info$(RESET)             - Show build information"
	@echo "  $(YELLOW)make check-tools$(RESET)      - Verify required tools are installed"
	@echo ""
	@echo "$(CYAN)Current status:$(RESET) Branch: $(GIT_BRANCH) | Commit: $(GIT_COMMIT)"
	@echo ""

# Info target
.PHONY: info
info:
	@echo ""
	@echo "$(CYAN)╔══════════════════════════════════════════════════════════╗$(RESET)"
	@echo "$(CYAN)║$(RESET)  $(BLUE)Build Information$(RESET)                                       $(CYAN)║$(RESET)"
	@echo "$(CYAN)╚══════════════════════════════════════════════════════════╝$(RESET)"
	@echo ""
	@echo "$(GREEN)Project:$(RESET)"
	@echo "  Name:           $(PROJECT_NAME)"
	@echo "  Build Mode:     $(MODE)"
	@echo "  Build Time:     $(BUILD_TIME)"
	@echo ""
	@echo "$(GREEN)Paths:$(RESET)"
	@echo "  Binary Dir:     $(BIN_DIR)/"
	@echo "  Target Dir:     $(TARGET)/"
	@echo "  Workspace:      $$(pwd)"
	@echo ""
	@echo "$(GREEN)Git:$(RESET)"
	@echo "  Branch:         $(GIT_BRANCH)"
	@echo "  Commit:         $(GIT_COMMIT)"
	@echo ""
	@echo "$(GREEN)Tools:$(RESET)"
	@echo "  Rust:           $(RUST_VERSION)"
	@echo "  Cargo:          $$(cargo --version 2>/dev/null || echo 'not found')"
	@echo "  Rustfmt:        $$(rustfmt --version 2>/dev/null || echo 'not found')"
	@echo "  Clippy:         $$(cargo clippy --version 2>/dev/null || echo 'not found')"
	@echo ""
	@echo "$(GREEN)Binaries:$(RESET)"
	@for bin in $(BINARIES); do \
		if [ -f $(BIN_DIR)/$$bin ]; then \
			echo "  $$bin:          $(GREEN)✓ installed$(RESET)"; \
		else \
			echo "  $$bin:          $(RED)✗ not built$(RESET)"; \
		fi; \
	done
	@echo ""

# Check tools target
.PHONY: check-tools
check-tools:
	@echo "$(BLUE)Checking for required tools...$(RESET)"
	@command -v rustc >/dev/null 2>&1 && echo "$(GREEN)✓ rustc found (version: $$(rustc --version))$(RESET)" || echo "$(RED)✗ rustc not found$(RESET)"
	@command -v cargo >/dev/null 2>&1 && echo "$(GREEN)✓ cargo found (version: $$(cargo --version))$(RESET)" || echo "$(RED)✗ cargo not found$(RESET)"
	@command -v rustfmt >/dev/null 2>&1 && echo "$(GREEN)✓ rustfmt found$(RESET)" || echo "$(RED)✗ rustfmt not found (install: rustup component add rustfmt)$(RESET)"
	@cargo clippy --version >/dev/null 2>&1 && echo "$(GREEN)✓ clippy found$(RESET)" || echo "$(RED)✗ clippy not found (install: rustup component add clippy)$(RESET)"
	@cargo llvm-cov --version >/dev/null 2>&1 && echo "$(GREEN)✓ llvm-cov found$(RESET)" || echo "$(RED)✗ llvm-cov not found (install: cargo install cargo-llvm-cov)$(RESET)"
	@command -v git >/dev/null 2>&1 && echo "$(GREEN)✓ git found$(RESET)" || echo "$(RED)✗ git not found$(RESET)"
	@test -f Cargo.toml && echo "$(GREEN)✓ Cargo.toml found$(RESET)" || echo "$(RED)✗ Cargo.toml not found$(RESET)"

# Recreate the output directory after clean, including under parallel make.
.PHONY: prepare-bin
prepare-bin: clean
	@echo "$(BLUE)Creating bin directory...$(RESET)"
	@mkdir -p "$(BIN_DIR)"
	@echo "$(GREEN)✓ Directory created$(RESET)"

# Both profiles update the same copy before exposing the shortcut.
define copy-binaries
	@echo "$(CYAN)• Copying binaries to $(BIN_DIR)/$(RESET)"
	@for bin in $(BINARIES); do \
		cp "$(TARGET)/$$bin" "$(BIN_DIR)/$$bin" || exit 1; \
		echo "  $(GREEN)✓$(RESET) $$bin (size: $$(du -h "$(BIN_DIR)/$$bin" | cut -f1))"; \
	done
	$(link-mt)
endef

# Only default builds expose a checkout-local shortcut. Never replace a
# user's file or link, or follow a symlinked bin directory.
ifeq ($(abspath $(BIN_DIR)),$(abspath $(CURDIR)/target/bin))
define link-mt
	@if [ -L ./bin ] || { [ -e ./bin ] && [ ! -d ./bin ]; }; then \
		echo "Skipping ./bin/mt: ./bin is a symlink or not a directory" >&2; \
	elif [ -L ./bin/mt ] && [ "$$(readlink ./bin/mt)" = "../target/bin/mt" ]; then \
		:; \
	elif [ -e ./bin/mt ] || [ -L ./bin/mt ]; then \
		echo "Skipping ./bin/mt: existing entry left untouched" >&2; \
	else \
		mkdir -p ./bin && ln -s ../target/bin/mt ./bin/mt; \
	fi
endef
endif

# Build targets
.PHONY: build
build: prepare-bin
	@echo "$(BLUE)Building $(PROJECT_NAME) in $(MODE) mode...$(RESET)"
	@echo "$(CYAN)• Compiling workspace...$(RESET)"
	@if [ "$(MODE)" = "release" ]; then \
		cargo build --release --locked; \
	else \
		cargo build --locked; \
	fi
	$(copy-binaries)
	@echo "$(GREEN)✓ Build complete$(RESET)"
	@echo "$(CYAN)→ Binaries available in $(BIN_DIR)/$(RESET)"

.PHONY: build-release
build-release: MODE = release
build-release: TARGET = $(CARGO_TARGET_DIR)/$(MODE)
build-release: prepare-bin
	@echo "$(BLUE)Building $(PROJECT_NAME) in release mode...$(RESET)"
	@echo "$(CYAN)• Compiling optimized workspace...$(RESET)"
	@cargo build --release --workspace --locked
	$(copy-binaries)
	@echo "$(GREEN)✓ Release build complete$(RESET)"
	@echo "$(CYAN)→ Optimized binaries in $(BIN_DIR)/$(RESET)"

# Cleaning targets
.PHONY: clean
clean:
	@echo "$(BLUE)Cleaning bin directory...$(RESET)"
	@rm -rf -- "$(BIN_DIR)"
	@echo "$(GREEN)✓ Clean complete$(RESET)"

.PHONY: clean-all
clean-all: clean
	@echo "$(BLUE)Performing full cargo clean...$(RESET)"
	@cargo clean
	@echo "$(GREEN)✓ Full clean complete$(RESET)"

# Testing & Quality targets
.PHONY: test
test:
	@echo "$(BLUE)Running tests...$(RESET)"
	@echo "$(CYAN)• Running all workspace tests...$(RESET)"
	@cargo test --all-features --workspace --locked
	@echo "$(GREEN)✓ All tests passed$(RESET)"

.PHONY: lint
lint:
	@echo "$(BLUE)Running linter checks...$(RESET)"
	@echo "$(CYAN)• Checking code formatting...$(RESET)"
	@cargo fmt --all -- --check
	@echo "$(GREEN)✓ Format check passed$(RESET)"
	@echo "$(CYAN)• Running clippy (default features)...$(RESET)"
	@cargo clippy --workspace --all-targets --locked -- -D warnings
	@echo "$(GREEN)✓ Clippy (default) passed$(RESET)"
	@echo "$(CYAN)• Running clippy (all features)...$(RESET)"
	@cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
	@echo "$(GREEN)✓ Clippy (all features) passed$(RESET)"
	@cargo clippy -p music-comp-mt --no-default-features --all-targets --locked -- -D warnings
	@cargo clippy -p music-comp-mt --all-targets --no-default-features --features midi --locked -- -D warnings
	@cargo clippy -p music-comp-mt --all-targets --no-default-features --features serde --locked -- -D warnings
	@cargo clippy -p music-comp-mt --all-features --all-targets --locked -- -D warnings
	@echo "$(GREEN)All six Clippy states passed$(RESET)"

.PHONY: format
format:
	@echo "$(BLUE)Formatting code...$(RESET)"
	@echo "$(CYAN)• Running rustfmt on all files...$(RESET)"
	@cargo fmt --all
	@echo "$(GREEN)✓ Code formatted$(RESET)"

.PHONY: coverage
coverage:
	@echo "$(BLUE)Generating test coverage report...$(RESET)"
	@echo "$(CYAN)• Running tests with coverage (workspace)...$(RESET)"
	@cargo llvm-cov --workspace --all-features --locked
	@echo "$(GREEN)✓ Coverage report generated$(RESET)"
	@echo "$(YELLOW)→ For detailed HTML report, run: make coverage-html$(RESET)"

.PHONY: coverage-html
coverage-html:
	@echo "$(BLUE)Generating HTML coverage report...$(RESET)"
	@echo "$(CYAN)• Running tests with coverage (workspace)...$(RESET)"
	@cargo llvm-cov --html --workspace --all-features --locked
	@echo "$(GREEN)✓ HTML coverage report generated$(RESET)"
	@echo "$(CYAN)→ Report: $(CARGO_TARGET_DIR)/llvm-cov/html/index.html$(RESET)"

.PHONY: coverage-check
coverage-check:
	@echo "$(BLUE)Checking coverage threshold (90%)...$(RESET)"
	@cargo llvm-cov --workspace --all-features --locked --summary-only --fail-under-lines 90

# Common checks
.PHONY: common-checks
common-checks: lint build

# Combined check targets
.PHONY: check
check: common-checks test
	@echo ""
	@echo "$(GREEN)✓ All checks passed (build + lint + test)$(RESET)"
	@echo ""

.PHONY: check-all
check-all: common-checks test coverage-check docs
	@echo ""
	@echo "$(GREEN)✓ Full validation complete (build + lint + coverage + docs)$(RESET)"
	@echo ""

# Routine dependency inspection never installs tools or updates the lockfile.
.PHONY: check-deps
check-deps:
	@echo "$(BLUE)Checking for outdated dependencies...$(RESET)"
	@command -v cargo-outdated >/dev/null 2>&1 || { echo "$(RED)✗ cargo-outdated is required; install it explicitly before make check-deps$(RESET)"; exit 2; }
	@outdated_output=$$(cargo outdated --root-deps-only --ignore-external-rel 2>&1); outdated_status=$$?; \
	printf '%s\n\n' "$$outdated_output"; \
	if [ $$outdated_status -ne 0 ]; then \
		echo "$(RED)✗ cargo outdated failed with exit $$outdated_status$(RESET)"; \
		exit $$outdated_status; \
	fi; \
	if printf '%s\n' "$$outdated_output" | grep -E "^[a-z0-9_-]+[[:space:]]+" | grep -v "^----" | awk '{print $$3}' | grep -v "^---$$" | grep -v "^Compat$$" | grep -E "^[0-9]" | grep -q .; then \
		echo "$(RED)✗ Compatible dependency updates available$(RESET)"; \
		echo "$(YELLOW)→ Run 'make deps' to update dependencies explicitly$(RESET)"; \
		exit 1; \
	else \
		echo "$(GREEN)✓ No compatible updates reported by cargo outdated$(RESET)"; \
	fi

.PHONY: deps
deps:
	@command -v cargo-upgrade >/dev/null 2>&1 || { echo "$(RED)✗ cargo-upgrade is required; install cargo-edit explicitly before make deps$(RESET)"; exit 2; }
	@cargo upgrade

.PHONY: package-check
package-check:
	@echo "$(BLUE)Extracting and validating both workspace packages...$(RESET)"
	@cargo package --workspace --all-features --locked
	@echo "$(GREEN)✓ Package extraction/build checks passed (no publication)$(RESET)"

.PHONY: docs
docs: DOCS_PATH = $(CARGO_TARGET_DIR)/doc/music_comp_mt
docs:
	@RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features --locked
	@echo
	@echo "Docs are available here:"
	@echo " * $(DOCS_PATH)"
	@echo " * file://$(DOCS_PATH)/index.html"
	@echo

# Utility targets
.PHONY: tracked-files
tracked-files:
	@echo "$(BLUE)Saving tracked files list...$(RESET)"
	@mkdir -p $(TARGET)
	@git ls-files > $(TARGET)/git-tracked-files.txt
	@echo "$(GREEN)✓ Tracked files saved to $(TARGET)/git-tracked-files.txt$(RESET)"
	@echo "$(CYAN)• Total files: $$(wc -l < $(TARGET)/git-tracked-files.txt)$(RESET)"

.PHONY: remotes
remotes:
	@echo "$(BLUE)Configuring git remotes...$(RESET)"
	@for remote in $(GIT_REMOTES); do \
		case $$remote in \
			macpro)   url="$(REMOTE_macpro)"   ;; \
			github)   url="$(REMOTE_github)"   ;; \
			codeberg) url="$(REMOTE_codeberg)" ;; \
		esac; \
		if git remote get-url $$remote >/dev/null 2>&1; then \
			echo "  $(YELLOW)⊙$(RESET) $$remote already exists ($$url)"; \
		else \
			git remote add $$remote $$url; \
			echo "  $(GREEN)✓$(RESET) Added $$remote → $$url"; \
		fi; \
	done
	@echo "$(GREEN)✓ Remotes configured$(RESET)"

push:
	@echo "$(BLUE)Pushing changes ...$(RESET)"
	@for remote in $(GIT_REMOTES); do \
		echo "$(CYAN)• $$remote:$(RESET)"; \
		git push $$remote main && git push $$remote --tags; \
		echo "$(GREEN)✓ Pushed$(RESET)"; \
	done

# Crates in dependency order (leaf crates first, dependent crates later)
PUBLISH_ORDER := music-comp-mt music-comp-mt-cli
# crates.io rate limit delay (seconds)
PUBLISH_DELAY := 372
.PHONY: publish
publish:
	@echo ""
	@echo "$(CYAN)╔══════════════════════════════════════════════════════════╗$(RESET)"
	@echo "$(CYAN)║$(RESET) $(BLUE)Publishing $(PROJECT_NAME) Crates to crates.io$(RESET)      $(CYAN)║$(RESET)"
	@echo "$(CYAN)╚══════════════════════════════════════════════════════════╝$(RESET)"
	@echo ""
	@echo "$(YELLOW)⚠ This will publish all crates in dependency order$(RESET)"
	@echo "$(YELLOW)⚠ Ensure all tests pass and versions are updated$(RESET)"
	@echo ""
	@read -p "Continue? [y/N] " -n 1 -r; \
	echo; \
	if [[ ! $$REPLY =~ ^[Yy]$$ ]]; then \
		echo "$(RED)✗ Aborted$(RESET)"; \
		exit 1; \
	fi
	@echo ""
	@echo "$(BLUE)Publishing crates in dependency order...$(RESET)"
	@echo "$(YELLOW)Note: Publishing ~10 new crates/hour to avoid rate limits$(RESET)"
	@echo ""
	@for crate in $(PUBLISH_ORDER); do \
		echo ""; \
		echo "$(CYAN)• Publishing $$crate...$(RESET)"; \
		output=$$(cargo publish -p $$crate 2>&1); \
		result=$$?; \
		if [ $$result -eq 0 ]; then \
			echo "  $(GREEN)✓$(RESET) $$crate published successfully"; \
			echo "  $(YELLOW)→ Waiting 6 minutes for crates.io rate limit and index update...$(RESET)"; \
			sleep $(PUBLISH_DELAY); \
		elif echo "$$output" | grep -q "already exists"; then \
			echo "  $(YELLOW)⊙$(RESET) $$crate already published, skipping"; \
		elif echo "$$output" | grep -q "429 Too Many Requests"; then \
			echo "  $(YELLOW)⚠$(RESET) Rate limit hit for $$crate"; \
			retry_after=$$(echo "$$output" | sed -n 's/.*after \([^.]*\).*/\1/p' | head -1); \
			if [ -n "$$retry_after" ]; then \
				echo "  $(YELLOW)→$(RESET) Server says: retry after $$retry_after"; \
			fi; \
			echo "  $(YELLOW)→$(RESET) Tip: Email help@crates.io to request a limit increase"; \
			echo "  $(YELLOW)→$(RESET) Or wait and run: cd crates/$$crate && cargo publish"; \
			exit 1; \
		else \
			echo "  $(RED)✗$(RESET) Failed to publish $$crate"; \
			echo "$$output"; \
			exit 1; \
		fi; \
	done
	@echo ""
	@echo "$(GREEN)✓ All crates published successfully!$(RESET)"
	@echo ""

.PHONY: publish-dry-run
publish-dry-run:
	@echo "$(YELLOW)Cargo publish dry-run requires the matching version of music-comp-mt to be visible in the registry index.$(RESET)"
	@cargo publish -p music-comp-mt --all-features --locked --dry-run
	@cargo publish -p music-comp-mt-cli --all-features --locked --dry-run

.PHONY: publish-one
publish-one:
	@if [ -z "$(CRATE)" ]; then \
		echo "$(RED)Error: CRATE variable not set$(RESET)"; \
		echo "Usage: make publish-one CRATE=music-comp-mt"; \
		exit 1; \
	fi
	@echo ""
	@echo "$(CYAN)Publishing $(CRATE)...$(RESET)"
	@cargo publish -p $(CRATE)
	@echo ""
	@echo "$(GREEN)✓ Published $(CRATE)$(RESET)"
	@echo ""
