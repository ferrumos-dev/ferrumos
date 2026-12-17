SHELL := /usr/bin/env bash

PROJECT := ferrumos
TARGET_JSON := x86_64-ferrumos.json
TARGET_DIR := target/x86_64-ferrumos/debug
BOOTIMAGE := $(TARGET_DIR)/bootimage-$(PROJECT).bin
QEMU ?= qemu-system-x86_64

.PHONY: help install boot build run run-serial test clean

help:
	@echo "Available targets:"
	@echo "  make install     - Install system dependencies (Garuda/Arch)"
	@echo "  make boot        - Install the required Rust toolchain"
	@echo "  make build       - Build the bootable image"
	@echo "  make run         - Run QEMU with VGA and keyboard input"
	@echo "  make run-debug   - Run QEMU with cpu_reset logs in /tmp/qemu_ferrumos.log"
	@echo "  make run-serial  - Run headless QEMU with serial output"
	@echo "  make test        - Run kernel tests in QEMU and compare results with the baseline"
	@echo "  make clean       - Clean build artifacts"

install:
	sudo pacman -Syu --needed base-devel rustup qemu-base qemu-desktop llvm lld

boot:
	rustup toolchain install nightly
	rustup default nightly
	rustup component add rust-src llvm-tools-preview
	cargo install bootimage

build:
	cargo +nightly bootimage --target $(TARGET_JSON) -Zbuild-std=core,alloc,compiler_builtins -Zbuild-std-features=compiler-builtins-mem -Zjson-target-spec

run: build
	$(QEMU) \
		-drive format=raw,file=$(BOOTIMAGE) \
		-m 256M \
		-no-reboot \
		-no-shutdown

run-debug: build
	$(QEMU) \
		-drive format=raw,file=$(BOOTIMAGE) \
		-m 256M \
		-no-reboot \
		-no-shutdown \
		-d cpu_reset,int \
		-D /tmp/qemu_ferrumos.log \
		-display gtk

run-serial: build
	$(QEMU) \
		-drive format=raw,file=$(BOOTIMAGE) \
		-m 256M \
		-no-reboot \
		-no-shutdown \
		-nographic \
		-serial mon:stdio

test:
	bash ../../scripts/kernel_tests/run.sh

clean:
	cargo clean
