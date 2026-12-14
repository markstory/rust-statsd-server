.ONESHELL:
.DELETE_ON_ERROR:
.PHONY: install test test_unit test_integration

ENV=env
DIST=./dist/

clean:
	cargo clean
	rm -rf test/.venv
.PHONY: clean

dist:
	mkdir -p $(DIST)

build-rs: ## Build a debug build of the application
	cargo build
.PHONY: build-rs

target/release/statsd: src/*.rs
	cargo build --release

install: dist target/release/statsd ## Copy a release build to $(DIST)
	mv target/release/statsd $(DIST)
.PHONY: install


test: test-rs test-integration ## Run all tests
.PHONY: test

test-rs: ## Run rust unit tests
	cargo test
.PHONY: test-rs

test-integration: build-rs
	cd tests && uv run pytest
.PHONY: test-integration


# Help
###################

help: ## this help
	@ awk 'BEGIN {FS = ":.*##"; printf "Usage: make \033[36m<target>\033[0m\n\nTargets:\n"} /^[a-zA-Z_-]+:.*?##/ { printf "  \033[36m%-10s\033[0m\t%s\n", $$1, $$2 }' $(MAKEFILE_LIST)
.PHONY: help
