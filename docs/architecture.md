# FerrumOS source architecture

FerrumOS is organized as a modular monolithic kernel, following the
[T02/T04 diagrams](./greenlights/objecitf_obligatoire_2/pdf/02_FerrumOS_Architecture_T02_T04.pdf).
The shared project uses one Cargo package, `ferrumos`, made of a `no_std` library,
a boot executable and a `src/` directory at the root. The build configuration
and the Rust toolchain file are also at the root.

BIOS boot, framebuffer display, serial diagnostics and keyboard input are
implemented in these modules. The other layers remain integration points. The
console edits and echoes lines without running commands. User space, system calls
and isolation are still to be designed and validated. The [boot guide](./boot.md)
describes the tested configuration.

## Code map

```text
src/
├── lib.rs
├── main.rs
├── boot/
│   ├── mod.rs
│   └── runtime.rs
├── arch/
│   ├── mod.rs
│   └── x86_64/
│       ├── mod.rs
│       ├── cpu.rs
│       ├── io.rs
│       ├── memory.rs
│       └── interrupts.rs
├── kernel/
│   ├── mod.rs
│   ├── memory/mod.rs
│   ├── interrupts/mod.rs
│   ├── scheduler/mod.rs
│   ├── executor/mod.rs
│   └── telemetry/mod.rs
├── drivers/
│   ├── mod.rs
│   ├── console.rs
│   ├── serial/           mod.rs and uart.rs
│   ├── display/mod.rs
│   ├── input/            mod.rs and ps2.rs
│   ├── storage/mod.rs
│   └── network/mod.rs
├── services/
│   ├── mod.rs
│   ├── filesystem/mod.rs
│   └── network/mod.rs
├── ui/
│   ├── mod.rs
│   ├── shell/mod.rs
│   └── monitor/mod.rs
└── programs/mod.rs
```

| Layer | Current or planned responsibility |
| --- | --- |
| `main.rs`, `boot` | Receive the `BootInfo` from `bootloader_api 0.11.15`, initialize COM1, then the framebuffer, then PS/2, and run the input loop. The entry point includes the terminal panic handler. |
| `arch/x86_64` | Currently wraps I/O ports, disabling interrupts and halting the CPU. CPU tables, contexts, page tables and IRQ handlers are still to be integrated. |
| `kernel/memory` | Define the memory contracts and consistent memory snapshots, with values in bytes and an explicit "not measured" state. |
| `kernel/interrupts` | Define the events and the portable contract for receiving ticks. |
| `kernel/scheduler` | Select ready tasks according to a documented policy, with explicit edge cases and errors. |
| `kernel/executor` | Manage task states and lifetimes; ask the hardware mechanisms for context switches. |
| `kernel/telemetry` | Define the counters and assemble the snapshots meant for kernel consumers. |
| `drivers/serial`, `display`, `input`, `console.rs` | Drive COM1 and PS/2, render text into the framebuffer and hold a fixed-capacity UTF-8 line. Hardware operations stay out of the host tests. |
| `drivers/storage`, `network` | Reserved for the block storage and network card drivers. |
| `services` | Build file and network features on top of the kernel and driver interfaces. |
| `ui` | Provide the shell and the task and resource monitor. |
| `programs` | Host future programs; their format and execution model will be defined together with user space. |

## Module boundaries

The `kernel` module forbids `unsafe` code. Hardware access is reserved for the
architecture adapters and the drivers, behind interfaces whose invariants,
resource ownership and synchronization must be explicit. The `arch::x86_64`
adapters are only exposed on that architecture.

The hardware boot path is compiled only for `x86_64-unknown-none`. The
`baremetal` feature enables the executable; the library and the portable parts
remain testable on the host. The keyboard and serial port constructors require
an exclusive owner. The framebuffer is borrowed mutably from `BootInfo`, with no
global singleton.

The boot loop keeps maskable interrupts disabled and polls the keyboard. It
installs neither a timer nor a scheduler: that step will be wired in by the
kernel team. The details of this transition are in the
[hand-over interfaces](./boot.md#interfaces-for-the-next-steps).

All components currently belong to a single library. The module split organizes
responsibilities; it is neither a memory-protection boundary nor a split into
Cargo packages. The dependency rules must be kept in future implementations:

- Kernel policies and contracts do not depend on user interfaces or on register
  or device details.
- The scheduler selects a task; the executor manages its progress and asks
  `arch` for a switch. A tick, a selection and an effective switch are three
  distinct events.
- Drivers manage devices. `drivers/network` covers the network card,
  `services/network` the protocols and services. Likewise, `drivers/storage`
  provides access to the device and `services/filesystem` organizes files.
- The shell and the monitor consume the service and kernel contracts. Snapshots
  must be captured consistently before they are displayed, outside critical
  sections.

## Mapping to the historical documentation

The Greenlight documents refer to an evidence archive organized under
`foundation/kernel-core/src/`. That archive described a portable library and its
tests; it is not imported into the shared project. The table below maps its
responsibilities to the current project paths.

| Historical reference or T02/T04 block | Current location |
| --- | --- |
| `kernel-core/src/memory.rs` | `src/kernel/memory/mod.rs` |
| `kernel-core/src/interrupts.rs` | `src/kernel/interrupts/mod.rs` |
| `kernel-core/src/scheduler.rs` | `src/kernel/scheduler/mod.rs` |
| `kernel-core/src/telemetry.rs` | `src/kernel/telemetry/mod.rs` |
| Boot and drivers | `src/boot/` and `src/drivers/` |
| x86_64 adapters | `src/arch/x86_64/` |
| CPU executor | `src/kernel/executor/`, with the mechanisms in `src/arch/x86_64/cpu.rs` |
| Shell and monitoring | `src/ui/shell/` and `src/ui/monitor/` |

The [archived contracts](./greenlights/objecitf_obligatoire_2/md/contrats_noyau.md)
and their results remain references for future implementations. Their eight
tests are not tests run against the current kernel.

## Build and progressive integration

The [root README](../README.md#getting-started) contains the build commands and
the checks. Rust 1.94.0 builds the library and the kernel for the built-in
`x86_64-unknown-none` target. The standalone host program
`tools/image-builder/`, pinned to `nightly-2026-03-07`, builds the BIOS image with
`bootloader 0.11.15`. `scripts/boot.py` orchestrates the build and QEMU.
Generated files go to `target/`, which Git ignores.

The [project workflow](../.github/workflows/kernel.yml) checks formatting,
compilation, Clippy, documentation, the portable tests and booting with input
under QEMU. The hardware test criteria and their limits are described in the
[boot guide](./boot.md#checks-and-evidence).

The three PoCs, `libs/ferrum_alloc`, `research/heap-allocator/bench` and the image
builder stay excluded from the root workspace. Each keeps its own manifest and
checks. The PoCs use their nightly configurations under `POC/`; the local
configurations of the scheduler and graphics prototypes take precedence. Their
code can be integrated module by module, with the contract tests first and then
the matching hardware scenarios.

References: [technical organization](./ORGANIZATION.md),
[Rust standards](./greenlights/objecitf_obligatoire_2/md/normes_rust.md) and
[test strategy](./greenlights/objecitf_obligatoire_2/md/strategie_de_tests.md).
