CARGO ?= cargo

.PHONY: build check fmt lint shim shim-apple shim-cmio run-daemon

build:
	$(CARGO) build

check:
	$(CARGO) check --workspace --all-targets

fmt:
	$(CARGO) fmt --all

lint:
	$(CARGO) clippy --workspace --all-targets -- -D warnings

shim: shim-apple shim-cmio

shim-apple:
	./shim/camlock-apple/build.sh

shim-cmio:
	./shim/camlock-cmio/build.sh

run-daemon:
	$(CARGO) run --package camlockd -- --socket /tmp/camlockd.sock
