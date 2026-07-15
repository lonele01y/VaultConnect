.PHONY: test build-contracts build-frontend lint deploy trustlines ci clean help

# ─── Default target ───────────────────────────────────────────────────────────
help:
	@echo ""
	@echo "  VaultConnect — Build System"
	@echo ""
	@echo "  Usage: make <target>"
	@echo ""
	@echo "  Targets:"
	@echo "    test             Run all Soroban contract tests"
	@echo "    build-contracts  Build all 3 WASM contracts"
	@echo "    build-frontend   Build Next.js production bundle"
	@echo "    lint             Lint Rust + TypeScript/Next.js"
	@echo "    deploy           Deploy contracts to Stellar Testnet"
	@echo "    trustlines       Set up VCT asset trustlines"
	@echo "    ci               Full pipeline: lint → test → build"
	@echo "    clean            Remove all build artifacts"
	@echo ""

# ─── Rust / Soroban ───────────────────────────────────────────────────────────
test:
	cd contracts && cargo test --all -- --nocapture

# Rust 1.82+ enables wasm reference-types/multivalue by default, which the
# Soroban host rejects. The optimize pass (wasm-opt) lowers them, producing
# deployable *.optimized.wasm — which scripts/deploy.js consumes.
STELLAR ?= stellar
WASM_DIR = contracts/target/wasm32-unknown-unknown/release

build-contracts:
	cd contracts/vaultconnect-token && cargo build --target wasm32-unknown-unknown --release
	cd contracts/vaultconnect-matrix && cargo build --target wasm32-unknown-unknown --release
	cd contracts/vaultconnect-router && cargo build --target wasm32-unknown-unknown --release
	$(STELLAR) contract optimize --wasm $(WASM_DIR)/vaultconnect_matrix.wasm
	$(STELLAR) contract optimize --wasm $(WASM_DIR)/vaultconnect_router.wasm
	@echo "✓ Deployable WASM at $(WASM_DIR)/*.optimized.wasm"

lint-contracts:
	cd contracts && cargo fmt --all -- --check
	cd contracts && cargo clippy --target wasm32-unknown-unknown -- -D warnings

# ─── Frontend ─────────────────────────────────────────────────────────────────
build-frontend:
	cd frontend && npm run build

lint-frontend:
	cd frontend && npm run lint
	cd frontend && npx tsc --noEmit

# ─── Combined ─────────────────────────────────────────────────────────────────
lint: lint-contracts lint-frontend

# ─── Deployment ───────────────────────────────────────────────────────────────
deploy:
	node scripts/deploy.js

trustlines:
	node scripts/setup-trustlines.js

# ─── Full CI pipeline ─────────────────────────────────────────────────────────
ci: lint test build-contracts build-frontend
	@echo ""
	@echo "✓ CI pipeline complete"
	@echo ""

# ─── Cleanup ──────────────────────────────────────────────────────────────────
clean:
	cd contracts && cargo clean
	cd frontend && rm -rf .next out node_modules/.cache
	@echo "✓ Clean complete"
