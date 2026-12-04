.PHONY: setup build run test lint-check lint fmt-check fmt ci clean db-init db-reset db-status db-shell db-clean

MINIPG_VERSION := 0.4
MINIPG := .local/bin/minipg
PGDB := .local/dev.pgdb
MINIPG_URL := https://github.com/progrium/minipg/releases/download/v$(MINIPG_VERSION)/minipg_$(MINIPG_VERSION)_linux_amd64.zip
MINIPG_SHA256 := e6d94cfc49b5bd894a57860adef2ca96bd2ae8d6c8f23e3ef20fb34ec463e91b

# ===================== Development stuff =====================

setup: db-init
	cargo fetch

build:
	cargo build

run: db-init build
	$(MINIPG) run $(PGDB) --stop -- cargo run

test: db-init
	$(MINIPG) run $(PGDB) --stop -- cargo test

lint-check:
	cargo clippy --locked --all-targets --all-features -- -D warnings

lint:
	cargo clippy --locked --all-targets --all-features --fix -- -D warnings

fmt:
	cargo fmt --all

fmt-check:
	cargo fmt --check

ci: fmt-check lint-check build test

clean:
	cargo clean

# ===================== DB stuff =====================

# Will download the bin zip file, unzip it, and then init the database if we have it already.
db-init:
	@set -e; \
	if [ ! -x "$(MINIPG)" ]; then \
		mkdir -p .local/bin; \
		curl -fL "$(MINIPG_URL)" -o .local/minipg.zip; \
		echo "$(MINIPG_SHA256)  .local/minipg.zip" | sha256sum -c -; \
		unzip -o .local/minipg.zip -d .local/bin; \
		chmod +x "$(MINIPG)"; \
		rm .local/minipg.zip; \
	fi
	@if [ ! -d "$(PGDB)" ]; then \
		$(MINIPG) init "$(PGDB)"; \
	fi

db-shell: db-init
	$(MINIPG) $(PGDB)
	$(MINIPG) stop $(PGDB)

db-status: db-init
	$(MINIPG) status $(PGDB)

db-reset: db-clean db-init

db-clean:
	rm -rf .local
