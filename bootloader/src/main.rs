//! FerrumBoot UEFI application. All protocols stay owned by the firmware.

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

mod diagnostics;
mod display;

use diagnostics::Log;
use ferrum_bootloader::memory;
use uefi::boot::{self, MemoryType};
use uefi::mem::memory_map::{MemoryMap, MemoryMapMut};
use uefi::proto::console::gop::GraphicsOutput;
use uefi::proto::console::text::{Key, ScanCode};
use uefi::{entry, system, ResultExt, Status};

#[entry]
fn main() -> Status {
    if let Err(error) = uefi::helpers::init() {
        return error.status();
    }
    let mut log = Log::open();
    log.line(format_args!(
        "\r\nFERRUMBOOT_START version={}",
        env!("CARGO_PKG_VERSION")
    ));
    match run(&mut log) {
        Ok(()) => {
            log.line(format_args!("FERRUMBOOT_RETURN"));
            Status::SUCCESS
        }
        Err((stage, status)) => {
            log.line(format_args!(
                "FERRUMBOOT_FAILED stage={stage} status={status:?}"
            ));
            uefi::println!("FerrumBoot failed at {stage} ({status:?})");
            boot::stall(core::time::Duration::from_secs(5));
            status
        }
    }
}

fn run(log: &mut Log) -> Result<(), (&'static str, Status)> {
    // The diagnostic screen waits for a person and may remain open for minutes.
    if let Err(error) = boot::set_watchdog_timer(0, 0x10000, None) {
        if error.status() != Status::UNSUPPORTED {
            return Err(("watchdog", error.status()));
        }
    }
    log.line(format_args!(
        "FERRUMBOOT_FIRMWARE vendor={} revision={}",
        system::firmware_vendor(),
        system::uefi_revision()
    ));
    let mut gop = boot::get_handle_for_protocol::<GraphicsOutput>()
        .and_then(boot::open_protocol_exclusive::<GraphicsOutput>)
        .map_err(|e| ("graphics", e.status()))?;
    let mode = gop.current_mode_info();
    let (width, height) = mode.resolution();
    log.line(format_args!(
        "FERRUMBOOT_GOP width={width} height={height} stride={} format={}",
        mode.stride(),
        display::format_name(mode.pixel_format())
    ));

    let mut map =
        boot::memory_map(MemoryType::LOADER_DATA).map_err(|e| ("memory-map", e.status()))?;
    if !map.is_sorted() {
        map.sort();
    }
    let summary = memory::summarize(map.entries()).map_err(|reason| {
        log.line(format_args!("FERRUMBOOT_MAP_ERROR reason={reason:?}"));
        ("memory-validation", Status::COMPROMISED_DATA)
    })?;
    for region in map.entries() {
        log.line(format_args!(
            "FERRUMBOOT_REGION start={:#x} pages={} type={:?}",
            region.phys_start, region.page_count, region.ty
        ));
    }
    log.line(format_args!(
        "FERRUMBOOT_MAP regions={} conventional_bytes={} largest_bytes={}",
        summary.regions, summary.conventional_bytes, summary.largest_bytes
    ));
    display::render(&mut gop, &summary, log.enabled()).map_err(|e| ("display", e.status()))?;
    log.line(format_args!("FERRUMBOOT_READY"));
    wait_for_escape().map_err(|e| ("input", e.status()))
}

fn wait_for_escape() -> uefi::Result {
    system::with_stdin(|input| {
        let events = [input.wait_for_key_event()?];
        loop {
            boot::wait_for_event(&events).discard_errdata()?;
            if matches!(input.read_key()?, Some(Key::Special(ScanCode::ESCAPE))) {
                return Ok(());
            }
        }
    })
}
