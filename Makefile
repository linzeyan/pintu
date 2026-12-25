# Pintu — turn a photo into a colouring page or a jigsaw puzzle, in the browser.
#
#   make setup    install tools and dependencies
#   make run      build the image core and serve the app with reload
#   make check    lint and tests; run before push

SHELL := /bin/bash
WASM  := target/wasm32-unknown-unknown/release/pintu_core.wasm

LINT_RUST := 1.100

.DEFAULT_GOAL := help
.PHONY: help setup wasm build run test coverage lint fmt check clean

help: ## Show this help
	@awk 'BEGIN {FS = ":.*?## "} /^[a-zA-Z0-9_-]+:.*?## / {printf "  \033[36m%-10s\033[0m %s\n", $$1, $$2}' $(MAKEFILE_LIST)

setup: ## Install tools and dependencies
	mise install
	rustup target add wasm32-unknown-unknown
	pnpm --dir web install --frozen-lockfile

wasm: ## Build the image core into web/pkg
	cargo build -p pintu-core --release --target wasm32-unknown-unknown
	mise exec -- wasm-bindgen --target web --out-dir web/pkg $(WASM)
	mise exec -- wasm-opt -O3 web/pkg/pintu_core_bg.wasm -o web/pkg/pintu_core_bg.wasm

build: wasm ## Build the static site into web/dist
	pnpm --dir web build

run: wasm ## Serve the app on http://localhost:5173 with reload
	pnpm --dir web dev

test: wasm ## Core tests, then web tests against the real core
	cargo test --release
	pnpm --dir web test

coverage: wasm ## Web test coverage
	pnpm --dir web coverage

lint: ## Format and lint checks
	cargo +$(LINT_RUST) fmt --check
	cargo +$(LINT_RUST) clippy --all-targets -- -D warnings
	pnpm --dir web lint

fmt: ## Format in place
	cargo +$(LINT_RUST) fmt
	pnpm --dir web format

check: lint test ## Everything to pass before a push

clean: ## Remove build output
	rm -rf target web/pkg web/dist web/coverage
