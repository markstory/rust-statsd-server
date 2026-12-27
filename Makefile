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
	cargo build --all-features
.PHONY: build-rs

target/release/statsd: src/*.rs
	cargo build --release

install: dist target/release/statsd ## Copy a release build to $(DIST)
	mv target/release/statsd $(DIST)
.PHONY: install

# Linting and style
###################

style: style-rs style-py ## Run style checking tools for all packages
.PHONY: style

style-rs: ## Run cargo fmt --check
	@rustup component add rustfmt 2> /dev/null
	cargo fmt --all --check
.PHONY: style-rs

style-py: install-py ## Run ruff format check on python code
	cd tests && uv run ruff format --check .
.PHONY: style-rs

lint: lint-rs lint-py ## Run linting tools for all packages
.PHONY: lint

lint-rs: ## Run clippy for rust
	@rustup component add clippy 2> /dev/null
	cargo clippy --all-targets --all-features --no-deps --fix --allow-dirty --allow-staged -- -D warnings
.PHONY: lint-rs

lint-py:
	cd tests && uv run ruff check --fix .
.PHONY: lint-py

format: format-rs format-py ## Run style + lint fixing
.PHONY: format

format-rs: ## Run style and lint fixing for rust (clippy, fmt)
	@rustup component add clippy 2> /dev/null
	@rustup component add rustfmt 2> /dev/null
	cargo fmt --all
	cargo clippy --all-targets --all-features --no-deps --fix --allow-dirty --allow-staged -- -D warnings
.PHONY: format-rs

format-py: ## Run style fixing for py (ruff --fix)
	cd tests && uv run ruff format .
.PHONY: format-rs

# Tests
################

test: test-rs test-integration ## Run all tests
.PHONY: test

test-rs: ## Run rust unit tests
	cargo test --all-features
.PHONY: test-rs

test-integration: build-rs
	cd tests && uv run pytest
.PHONY: test-integration


# Help
###################

help: ## this help
	@ awk 'BEGIN {FS = ":.*##"; printf "Usage: make \033[36m<target>\033[0m\n\nTargets:\n"} /^[a-zA-Z_-]+:.*?##/ { printf "  \033[36m%-10s\033[0m\t%s\n", $$1, $$2 }' $(MAKEFILE_LIST)
.PHONY: help
