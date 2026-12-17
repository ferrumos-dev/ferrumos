//! Portable kernel loading and memory diagnostics for FerrumBoot.

#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod kernel;
pub mod memory;
