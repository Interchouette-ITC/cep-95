# CEP-95 (Odra) tip helpers. Unset Cursor sandbox cargo/target env.
CARGO ?= env -u CARGO_TARGET_DIR -u PLAYWRIGHT_BROWSERS_PATH cargo
CARGO_ODRA ?= env -u CARGO_TARGET_DIR -u PLAYWRIGHT_BROWSERS_PATH cargo odra
CONTRACT ?= OwnedCep95
WASM_STAGE := tests/wasm

.PHONY: build-contract stage-wasm check

build-contract:
	$(CARGO_ODRA) build -c $(CONTRACT)
	@mkdir -p $(WASM_STAGE)
	@src=$$(ls -1 wasm/*.wasm 2>/dev/null | head -1); \
	test -n "$$src" || { echo "build-contract: no wasm under wasm/"; exit 1; }; \
	cp -f "$$src" "$(WASM_STAGE)/cep95.wasm"; \
	echo "staged $$src -> $(WASM_STAGE)/cep95.wasm"

stage-wasm: build-contract

check:
	$(CARGO_ODRA) test
