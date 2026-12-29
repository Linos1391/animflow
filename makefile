# Only support my machine only lol: Linux Fedora

SHELL := /bin/bash
.PHONY: help

help:
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | sort | awk 'BEGIN {FS = ":.*?## "}; {printf "\033[36m%-15s\033[0m %s\n", $$1, $$2}'

deps: ## Install all dependencies
	pn i;
	cd src-tauri; cargo build

update: ## Update the system
	pn update;
	cd src-tauri; cargo update

dev: ## Run Tauri in development
	pn run tauri dev

test: ## Test the codebase
	cargo install cargo-llvm-cov;
	cd src-tauri; cargo llvm-cov --html --ignore-filename-regex "(^|/)(lib|main)\.rs$$" -- --test-threads=1;

# 	Quick note: to later opt out and clean machine:
# 		cargo uninstall cargo-llvm-cov
# 		rustup component remove llvm-tools-preview

bump: ## Bump the version number (E.g. make bump VERSION=1.3.91)
ifndef VERSION
	$(error VERSION is undefined. Use: make bump VERSION=1.3.91)
endif
	@set -euo pipefail; \
	$(MAKE) deps; \

	@echo "Bumping version to $(VERSION)..."; \
	
#	Update package.json
	pn version "$(VERSION)" --no-git-tag-version; \
	
# 	Update Cargo.toml
	sed -i '/^\[package\]/,/^\[/ s/^version = ".*"/version = "$(VERSION)"/' src-tauri/Cargo.toml; \
	cd src-tauri && cargo check && cd ..; \

# 	Update tauri.conf.json
	tmp=$$(mktemp); \
	jq --arg v "$(VERSION)" '.version = $$v' src-tauri/tauri.conf.json > "$$tmp"; \
	mv "$$tmp" src-tauri/tauri.conf.json; \
	
	git add package.json package-lock.json src-tauri/Cargo.toml src-tauri/Cargo.lock src-tauri/tauri.conf.json; \
	git commit -m "bump: version $(VERSION)"; \

	@echo "Done! Updated to $(VERSION)"