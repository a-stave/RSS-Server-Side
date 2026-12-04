.PHONY: all setup build run test lint fmt ci clean db-init db-reset db-status db-shell db-reset db-clean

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

lint:
	cargo clippy --all-targets -- -D warnings

fmt:
	cargo fmt --all

# NOTE: Act is a CLI for running GitHub actions on a local device by spinning up a Docker container.
# It is kinda heavy, but optional, so I'm not entirely sure if we should keep it or not.
ci:
	act ci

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
