APP_NAME := app
DIST_DIR := dist
APP_BUNDLE := $(DIST_DIR)/$(APP_NAME).app

.PHONY: release bundle

start:
	cargo run

release: bundle

bundle:
	cargo build --release --locked
	bash scripts/package-macos.sh "$(APP_BUNDLE)"
