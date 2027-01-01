.PHONY: default all help print-rustfmt-nightly fmt fmt-check size-check declared-check pins-check vendor-plugin lint test build run package

# The largest a Rust source file may get before it has to be split.
RUST_FILE_LINE_LIMIT ?= 500

# Single source of truth for the rustfmt toolchain; rustfmt.toml uses unstable
# options. CI installs whatever this names via print-rustfmt-nightly.
RUSTFMT_NIGHTLY ?= nightly-2026-09-21

# Keep a Homebrew cargo/rustc from shadowing rust-toolchain.toml. CARGO is called
# by full path because make 3.81 ignores an exported PATH for shell-less recipes.
CARGO := $(shell command -v rustup >/dev/null 2>&1 && rustup which cargo 2>/dev/null)
ifeq ($(CARGO),)
CARGO := cargo
else
export PATH := $(patsubst %/,%,$(dir $(CARGO))):$(PATH)
endif

RUSTFMT_RUN = RUSTFMT="$$(rustup which --toolchain $(RUSTFMT_NIGHTLY) rustfmt)" rustup run $(RUSTFMT_NIGHTLY) cargo fmt --all

# Default: the whole gate.
default: all

all: fmt-check size-check declared-check pins-check lint test build

help:
	@echo "targets: all fmt fmt-check size-check declared-check pins-check vendor-plugin lint test build run package"

print-rustfmt-nightly:
	@echo $(RUSTFMT_NIGHTLY)

fmt:
	# Twice: rustfmt is not idempotent in one pass under indent_style = "Visual".
	$(RUSTFMT_RUN)
	$(RUSTFMT_RUN)

fmt-check:
	$(RUSTFMT_RUN) --check

size-check:
	@./scripts/check-file-size.sh $(RUST_FILE_LINE_LIMIT)

declared-check:
	@./scripts/check-declared-modules.sh

pins-check:
	@./scripts/check-action-pins.sh

vendor-plugin:
	./scripts/vendor-bundesliga-plugin.sh

# No --workspace: fulltime-plugin-fixture only builds for wasm32-wasip2.
lint:
	$(CARGO) clippy --all-targets -- -D warnings
	$(CARGO) clippy -p fulltime-core --features plugin-host --all-targets -- -D warnings

test: vendor-plugin
	$(CARGO) test -p fulltime-core --features plugin-host
	$(CARGO) test -p fulltime-ui

build:
	$(CARGO) build

run:
	$(CARGO) run -p fulltime-core

# cargo-packager reads its config from the manifest in the current directory.
# Needs `cargo install cargo-packager --locked`.
package:
	./scripts/vendor-bundesliga-plugin.sh --release
	cd crates/fulltime-core && $(CARGO) packager --release --formats app,dmg
