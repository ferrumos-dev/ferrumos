SHELL := /usr/bin/env bash

PROJECT := ferrumos_graphic

.PHONY: help install boot build run run-screen run-debug run-serial clean

help:
	@echo "Available targets:"
	@echo "  make install     - Install system dependencies (Garuda/Arch)"
	@echo "  make boot        - Install the toolchain from rust-toolchain.toml and the no_std target"
	@echo "  make build       - Build the runner, kernel and BIOS image"
	@echo "  make run         - Run QEMU with a serial terminal"
	@echo "  make run-screen  - Run QEMU with the interactive display"
	@echo "  make run-debug   - Run QEMU with serial tracing"
	@echo "  make run-serial  - Run QEMU with serial input fallback"
	@echo "  make clean       - Clean build artifacts"

install:
	sudo pacman -Syu --needed base-devel rustup qemu-base qemu-desktop llvm lld

boot:
	rustup toolchain install

build:
	cargo build

run: build
	FERRUMOS_SERIAL_FALLBACK=1 cargo run

run-screen: build
	cargo run

run-debug: build
	FERRUMOS_SERIAL_FALLBACK=1 RUST_BACKTRACE=1 cargo run

run-serial: build
	FERRUMOS_SERIAL_FALLBACK=1 RUST_BACKTRACE=1 cargo run

clean:
	cargo clean
