WASM_CORE_MANIFEST ?= crates/pintu-core/Cargo.toml

all: build

fmt:
	@pnpm --dir web format
	@cargo fmt --manifest-path $(WASM_CORE_MANIFEST)

lint: fmt
	@pnpm --dir web lint
	@cargo clippy --manifest-path $(WASM_CORE_MANIFEST) -- -D warnings

build:
	@command -v wasm-pack >/dev/null || (cargo install wasm-pack)
	@wasm-pack build crates/pintu-core --target web --out-dir ../../web/pkg

install:
	@command -v pnpm >/dev/null || (npm install -g pnpm)
	@pnpm --dir web install
	@pnpm --dir web build

dev:
	@wasm-pack build crates/pintu-core --target web --out-dir ../../web/pkg --dev
	@cd web && pnpm run dev

test:
	@RUSTC_WRAPPER= cargo test

coverage-backend:
	@RUSTC_WRAPPER= cargo llvm-cov --workspace --all-features --summary-only

coverage-frontend:
	@cd web && pnpm run coverage

coverage: coverage-backend coverage-frontend

clippy:
	@RUSTC_WRAPPER= cargo clippy --workspace --all-targets --all-features

clean:
	@cargo clean
	@rm -rf web/pkg web/dist web/node_modules

serve:
	@pnpx serve web/dist