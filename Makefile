# =============================================================================
# Makefile for Outlook for Linux
#
# Shortcuts for the common development commands. Run `make` or `make help`
# to list all targets.
# =============================================================================

.DEFAULT_GOAL := help

.PHONY: help
help: ## Show this help
	@awk 'BEGIN {FS = ":.*##"; printf "Usage: make \033[36m<target>\033[0m\n\nTargets:\n"} \
		/^[a-zA-Z_-]+:.*##/ { printf "  \033[36m%-15s\033[0m %s\n", $$1, $$2 }' $(MAKEFILE_LIST)

.PHONY: tools
tools: ## Install Tauri CLI 2
	cargo install tauri-cli --version "^2" --locked

.PHONY: dev
dev: ## Run the application in development
	cargo tauri dev

.PHONY: build
build: ## Build the workspace
	cargo build --workspace

.PHONY: test
test: ## Run all tests
	cargo test --workspace

.PHONY: format
format: ## Apply code formatting
	cargo fmt

.PHONY: lint
lint: ## Verify formatting and run Clippy without changing files
	cargo fmt --check
	cargo clippy --workspace --all-targets -- -D warnings

.PHONY: rpm
rpm: ## Build the Fedora RPM
	cargo tauri build --bundles rpm

.PHONY: install
install: ## Build and install the Fedora RPM
	./scripts/install-fedora.sh

.PHONY: icons
icons: ## Regenerate the PNG icons from design/icon.svg
	./scripts/generate-icons.sh

.PHONY: version
version: ## Show the GitVersion-calculated version (requires the .NET SDK)
	dotnet tool restore
	dotnet tool run dotnet-gitversion -- --config GitVersion.yml --show-variable MajorMinorPatch

.PHONY: clean
clean: ## Clean build output
	cargo clean

.PHONY: check
check: lint test ## Run all pre-PR checks (lint, test)
