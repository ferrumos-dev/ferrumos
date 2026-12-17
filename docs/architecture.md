# FerrumOS source architecture

FerrumOS uses a modular monolithic kernel, as proposed in the
[T02/T04 diagrams](./greenlights/objecitf_obligatoire_2/pdf/02_FerrumOS_Architecture_T02_T04.pdf).
The root Cargo package, `ferrumos`, contains a `no_std` library and a boot
executable. Both share the repository's `src/` directory. The build configuration
and Rust toolchain files also live at the repository root.

These modules support BIOS boot, framebuffer output, serial diagnostics and
keyboard input. The boot code maps a reusable heap, installs the interrupt
descriptor table (IDT) and configures the programmable interval timer (PIT).
The boot loop assigns input to a high-priority cooperative task. A normal-priority
diagnostic task finishes after its first invocation. The console supports line
editing and echoes input. User space, system calls and isolation still need
design and validation. The [boot guide](./boot.md) describes the tested setup.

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
│       ├── memory/       frames.rs, paging.rs and heap.rs
│       ├── interrupts.rs
│       └── interrupts/   hardware.rs and entry.S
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
│   ├── shell/             mod.rs, command.rs, line.rs and parser.rs
│   └── monitor/mod.rs
└── programs/mod.rs
```

| Layer | Current or planned responsibilities |
| --- | --- |
| `main.rs`, `boot` | Request a physical memory mapping from the bootloader, receive `BootInfo`, initialize COM1, the heap, framebuffer, PS/2 and timer, then run cooperative tasks. The entry point also handles panics that halt the kernel. |
| `arch/x86_64` | Validate physical memory regions, allocate whole 4 KiB frames and map the heap. Protect the allocator, install the IDT, configure the PICs and PIT, acknowledge IRQ0, preserve the interrupt flag (IF) across critical sections and wait for an interrupt with `sti; hlt`. |
| `kernel/memory` | `MemorySnapshot` validates capacity and usage in bytes. `MemoryReporter` returns a consistent snapshot or `None` when a reading is unavailable. |
| `kernel/interrupts` | `TimerTickSink` defines how to receive events directly, including in simulations. `TickSnapshot` converts a tick count and a rational timer frequency to an integer duration. |
| `kernel/scheduler` | `PriorityScheduler<N>` selects `High`, then `Normal`, then `Low`. Within a priority level, yielding or waking changes FIFO order. Duplicate and over-capacity registrations leave the queue unchanged. |
| `kernel/executor` | `CooperativeExecutor<C, N>` stores task functions and their state. Each step borrows the context, runs on the calling CPU's stack and returns `Yield`, `Blocked` or `Complete`. |
| `kernel/telemetry` | Count task invocations, delivered timer interrupts and CPU context switches separately. A provider assembles a `KernelSnapshot` from copied observations. |
| `drivers/serial`, `display`, `input`, `console.rs` | Drive COM1 and PS/2, render text to the framebuffer and maintain a fixed-capacity UTF-8 input line. Host tests exclude hardware operations. |
| `drivers/storage`, `network` | Reserve space for block storage and network interface drivers. |
| `services` | Build file and network services on top of kernel and driver interfaces. |
| `ui` | Provide the shell and the task and resource monitor. |
| `programs` | Host future programs. Their format and execution model will be defined alongside user space. |

## Module boundaries

The `kernel` module forbids `unsafe` code. Only architecture adapters and
drivers access hardware. Their interfaces must make invariants, resource
ownership and synchronization explicit. The `arch::x86_64` adapters are
available only on x86_64.

The hardware boot path builds only for `x86_64-unknown-none`. The `baremetal`
feature enables the executable. The library and portable components remain
testable on the host. The keyboard and serial port constructors each require
exclusive ownership of their device. Boot code borrows the framebuffer mutably
from `BootInfo` without using a global singleton.

Boot code keeps IF clear while initializing shared resources. It then installs
the IDT, reprograms the programmable interrupt controllers (PICs) and PIT,
unmasks only IRQ0 and enables interrupts. The timer handler increments a
saturating atomic counter and acknowledges the primary PIC. Allocation, locking
and display updates happen in normal execution. The input task continues to poll
the keyboard. After each cooperative round, `sti; hlt` waits for the next
hardware wake-up.

The components share one library. Module boundaries organize responsibilities
within the same Cargo package and memory protection domain. Preserve these
dependency rules as the implementation grows.

- Kernel policies and contracts stay independent of user interfaces, register
  layouts and device details.
- The scheduler selects a task. The executor manages its progress and will
  request a context switch from `arch` when that mechanism is available.
  A tick, a selection and an actual context switch are separate events.
- Drivers manage devices. `drivers/network` controls the network interface,
  while `services/network` handles protocols and services. Likewise,
  `drivers/storage` provides device access and `services/filesystem` organizes files.
- The shell and monitor consume service and kernel contracts. Capture consistent
  snapshots under the appropriate synchronization, then display them outside
  the critical section.

## Mapping the archived documentation to the current code

The Greenlight documents refer to an evidence archive organized under
`foundation/kernel-core/src/`. It describes a portable library and its tests.
The shared project does not import that archive. The table maps the original
responsibilities to the current source tree.

| Historical reference or T02/T04 component | Current location |
| --- | --- |
| `kernel-core/src/memory.rs` | `src/kernel/memory/mod.rs` |
| `kernel-core/src/interrupts.rs` | `src/kernel/interrupts/mod.rs` |
| `kernel-core/src/scheduler.rs` | `src/kernel/scheduler/mod.rs` |
| `kernel-core/src/telemetry.rs` | `src/kernel/telemetry/mod.rs` |
| Boot and drivers | `src/boot/` and `src/drivers/` |
| x86_64 adapters | `src/arch/x86_64/` |
| CPU executor | `src/kernel/executor/`, with CPU mechanisms in `src/arch/x86_64/cpu.rs` |
| Shell and monitoring | `src/ui/shell/` and `src/ui/monitor/` |

The [archived contracts](./greenlights/objecitf_obligatoire_2/md/contrats_noyau.md)
define the reference units for memory and other observations. The root package
contains tests for the `src/kernel/` modules. The shared kernel uses fixed
priorities.

## Cooperative task lifecycle

The executor registers each task with an ID, a priority and a function of type
`fn(&mut C) -> TaskStatus`. It selects a ready ID and calls its function.
`Yield` moves the task to the tail of its priority queue. `Blocked` removes the
task from the ready queue but keeps its function registered. `wake` puts it
back at the tail. `Complete` releases the ID and the registry slot.

Each function must return control after a bounded amount of work. A high-priority
task that stays ready can delay lower-priority tasks. The boot loop wakes the
keyboard task at the start of each polling round and limits the number of
dispatches per round. The timer wakes the CPU between rounds. Each function
call increments `dispatches`. Tick and CPU context-switch counts change only
when their respective events occur.

## Physical frames and heap mapping at boot

The bootloader supplies physical memory regions through `BootInfo`.
`BootMemorySummary` checks their bounds and rejects overlaps before reporting
initial usable bytes and whole 4 KiB frames. It counts whole frames separately
for each region, so two partial frames in adjacent regions never form a usable
frame.

`OffsetPageTable` accesses the active page tables through CR3 and the
bootloader's direct physical mapping. The mapper checks that the requested
virtual range is free, then maps a 1 MiB heap at `0x4444_4444_0000`. Its pages
are present, writable and non-executable. Heap data pages and new page tables
draw from one frame cursor. It hands out each usable frame at most once.
A partial mapping failure reserves the frames and mappings already claimed and
prevents another initialization attempt until reboot.

After successful mapping, `KernelHeap::boot_frame_usage()` returns an
`Option<BootFrameUsage>`. The kernel publishes the report with the initialized
heap. A failed mapping never exposes a partial report. Each count refers to
whole 4 KiB frames at the end of boot mapping.

| Reading | Meaning | Example from a 128 MiB QEMU run |
| --- | --- | --- |
| `BootMemorySummary::usable_frames()` | Initial usable frames | 30,923 |
| `heap_frames()` | Frames backing heap data | 256 |
| `page_table_frames()` | New page-table frames needed to map the heap | 3 |
| `remaining_frames()` | Usable frames still unclaimed after mapping | 30,664 |

That run produced these serial lines.

```text
MEMORY_USABLE bytes=126663680 frames=30923
FRAME_USAGE heap=256 tables=3 remaining=30664
HEAP_SAMPLE capacity=1048576 used=0 free=1048576
```

The [boot checks](./boot.md#checks-and-evidence) require a single `FRAME_USAGE`
report. The three counts must add up to the initial usable frame count, and
`heap_frames() * 4096` must equal the heap capacity in bytes. The memory map and
existing page tables can affect the counts. Freeing a heap block returns bytes
to the allocator while its backing pages stay mapped.

A future physical allocator must resume from the existing allocation state or
explicitly exclude all frames claimed by the heap and its new page tables.
Tracking current free physical RAM requires accounting for subsequent physical
allocations as well. The boot snapshot stays fixed, and the live heap snapshot
covers only the mapped 1 MiB region.

## Using the heap and clock

`arch::x86_64::memory::heap()` provides access to the shared heap after
initialization. On success, `KernelHeap::allocate(Layout)` returns a zero-filled
`HeapBlock`. Calling `as_mut_slice()` requires a mutable borrow of the handle.
`Drop` returns the original pointer and layout to `ferrum_alloc::LinkedListHeap`.
Multiple handles can coexist. Each heap lock temporarily disables interrupts
and restores the caller's IF on release.

`MemoryReporter::memory_snapshot()` uses capacity and usage captured under the
heap lock to report free space. Usage includes allocator rounding and alignment
padding. `KernelHeap::stats()` returns `Option<HeapStats>`. Its `live_bytes` field
separately totals the requested sizes of live allocations. Capture the values,
release the lock, then format the report. Keep the units and scope of the initial
physical memory summary distinct from those of the live heap reading.

`arch::x86_64::interrupts::clock_snapshot()` captures the delivered tick count
and PIT settings in a `TickSnapshot`. The exact frequency is
`1_193_182 / 11_932` Hz, close to 100 Hz. `uptime_millis()` uses this fraction
and rounds down. Hardware events can be lost when IF stays clear for a long
time. The timer-derived duration therefore depends on IRQ delivery.

The IRQ0 handler's atomic counter, exposed by `tick_count()`, is the integrated
kernel's sole source of ticks. A `stats` provider should read `clock_snapshot()`
once and build the counters for `KernelSnapshot` with
`executor.counters().with_timer_ticks(clock.ticks())`. This copies the observed
tick total while preserving the execution counters. The boot loop uses the
same operation for its timer samples. The provider captures the data under
its own synchronization. The monitor can then format the copy outside the
critical section, using the input frequency and divisor from the same
`TickSnapshot` to display the duration corresponding to the sampled ticks.
Zero is a valid count when the timer is configured but has yet to deliver an IRQ.

## Building and integrating components

The [root README](../README.md#getting-started) lists build commands and
checks. Rust 1.94.0 builds the library and kernel for the built-in
`x86_64-unknown-none` target. The separate host tool in `tools/image-builder/`
uses `nightly-2026-03-07` and `bootloader 0.11.15` to create the BIOS image.
`scripts/boot.py` coordinates the build and QEMU run. Generated files go in
`target/`, which Git ignores.

The [kernel workflow](../.github/workflows/kernel.yml) checks formatting,
compilation, Clippy, documentation, portable tests and boot with keyboard input
in QEMU. The [boot guide](./boot.md#checks-and-evidence) describes the hardware
test criteria and limitations.

The three PoCs, `libs/ferrum_alloc`, `research/heap-allocator/bench` and the
image builder remain outside the root workspace. Each retains its own manifest
and checks. The PoCs use their nightly configurations under `POC/`. Local
settings for the scheduler and graphics prototypes take precedence. Integrate
their code one module at a time, testing each contract before running the
corresponding hardware scenarios.

See the [technical organization](./ORGANIZATION.md),
[Rust standards](./greenlights/objecitf_obligatoire_2/md/normes_rust.md) and
[test strategy](./greenlights/objecitf_obligatoire_2/md/strategie_de_tests.md).
