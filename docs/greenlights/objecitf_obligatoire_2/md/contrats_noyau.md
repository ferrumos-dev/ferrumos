# Kernel contracts

Kernel contracts define units, error cases and synchronization responsibilities at the boundary between portable logic and hardware adapters. The `ferrumos-kernel-core` signatures in `foundation/` serve as the reference for the `no_std` layer, which contains no `unsafe` code.

## Archived Rust interfaces

| Module | Interface | Results and edge cases |
| --- | --- | --- |
| `memory` | `MemorySnapshot::new(capacity, used)` and `MemoryReporter::memory_snapshot(&self)` | Values are in bytes (`u64`). The constructor returns `None` if usage exceeds capacity. The reader returns `None` if a consistent snapshot is unavailable. `heap_free_bytes()` computes `capacity - used`. `(0, 0)` is a valid snapshot. |
| `ferrum_alloc` (repository) | `Heap::init`, `allocate`, `deallocate`, `stats` and `HeapStats` | Sizes are in bytes (`usize`). If `allocate` cannot satisfy a request, it returns a null pointer without panicking and increments `failed_allocations`. In the linked-list allocator, `deallocate` rejects a block that overlaps free memory (double free or incorrect `Layout`), leaves the free list unchanged and increments `rejected_frees`. The bump and fixed-block allocators do not detect this case. `init` and `deallocate` are `unsafe`. The region must belong exclusively to the allocator, and `ptr` must come from the same heap with the same `Layout`. Callers must serialize access because none of the allocators take a lock. In the linked-list allocator, a 16-byte-aligned region of `n` bytes can satisfy requests up to `n` bytes. |
| `interrupts` | `TimerTickSink::on_timer_tick(&mut self)` | Signals one tick. Calls from an interrupt handler must do bounded, nonblocking work. The adapter handles masking, acknowledgment, operation ordering and reentrancy. |
| `scheduler` | `RoundRobin<N>::register`, `remove`, `select_next`, `runnable_count` | `TaskId(u64)` identifies a runnable task. On error, `register` returns `Duplicate` or `Full` without changing the queue. `remove` returns `false` if the ID is absent. `select_next` advances the cursor and returns `None` when the queue is empty. The executor manages state transitions and CPU contexts. |
| `telemetry` | `Counters`, `KernelSnapshot` and `KernelReporter::kernel_snapshot(&self)` | The `u64` counters saturate. `on_timer_tick` counts ticks. Call `record_context_switch` after an actual context switch. The snapshot exposes `memory`, `runnable_tasks` and `counters`. Each tick represents one event. |

## Host-side task selection example

```rust
use ferrumos_kernel_core::scheduler::{RegisterError, RoundRobin, TaskId};

fn main() {
    let mut ready = RoundRobin::<1>::new();
    assert_eq!(ready.register(TaskId(7)), Ok(()));
    assert_eq!(ready.register(TaskId(7)), Err(RegisterError::Duplicate));
    assert_eq!(ready.register(TaskId(8)), Err(RegisterError::Full));
    assert_eq!(ready.select_next(), Some(TaskId(7)));
    assert!(ready.remove(TaskId(7)));
    assert_eq!(ready.select_next(), None);
}
```

## Connecting the prototype

- `allocator::init_heap` initializes the PoC heap and reports mapping errors, including `FrameAllocationFailed` if no frame is available. A Cargo feature selects an allocator from `libs/ferrum_alloc` at compile time (`heap-linked-list` by default, `heap-fixed-block` or `heap-bump`). `allocator::try_alloc` reports exhaustion through `Result<NonNull<u8>, AllocError>`. `allocator::stats()` returns `HeapStats`, which exposes live memory and fragmentation. The memory adapter must capture a consistent snapshot under the allocator's protection and pass it to the shell and monitoring code for read-only access.
- In the PoC, the timer handler in `interrupts.rs` calls `scheduler::tick()` and acknowledges the PIC. The shell and welcome screen also call `tick()` to advance the simulation. In the integrated kernel, the atomic IRQ0 counter supplies the ticks. The telemetry provider copies its total via `clock_snapshot()` and `Counters::with_timer_ticks`. Separate counters track task selection, cooperative execution and actual context switches. See [reading the clock in the integrated kernel](../../../architecture.md#using-the-heap-and-clock).
- For `KernelReporter`, serialize shared access and capture memory, the runnable task count and the counters in a single consistent snapshot. The shell or UI reads the snapshot after leaving the critical section.

## Proposed priority contract

The adaptive PoC simulates three priority levels. For the shared kernel, verify priority ordering, tie-breaking, full-queue behavior and progress for waiting tasks. Keep round robin as a baseline for comparison. Document transitions and their tests before stabilizing the interface.

Sources include the FerrumOS archive (`foundation/kernel-core/src/`), the FerrumOS repository (`POC/ferrum_Poc_adaptative_sheduller/src/`) and the Technical Track Student Guide, Tech 4, pp. 8-11.

[T02/T04 diagrams](../pdf/02_FerrumOS_Architecture_T02_T04.pdf) · [Test strategy](./strategie_de_tests.md)

## Implementing the contracts

In a working copy of `foundation/` from the evidence directory, save the following example as `kernel-core/examples/reporter_probe.rs`. It creates a synthetic memory snapshot, counts one tick and selects a task ID using the archived Rust interfaces. Use it as a starting point for a host-side telemetry adapter.

```rust
use ferrumos_kernel_core::interrupts::TimerTickSink;
use ferrumos_kernel_core::memory::{MemoryReporter, MemorySnapshot};
use ferrumos_kernel_core::scheduler::{RoundRobin, TaskId};
use ferrumos_kernel_core::telemetry::{Counters, KernelReporter, KernelSnapshot};

struct Probe {
    ready: RoundRobin<2>,
    counters: Counters,
}

impl MemoryReporter for Probe {
    fn memory_snapshot(&self) -> Option<MemorySnapshot> {
        MemorySnapshot::new(16, 6)
    }
}

impl KernelReporter for Probe {
    fn kernel_snapshot(&self) -> KernelSnapshot {
        KernelSnapshot {
            memory: self.memory_snapshot(),
            runnable_tasks: self.ready.runnable_count(),
            counters: self.counters,
        }
    }
}

fn main() {
    let mut probe = Probe {
        ready: RoundRobin::new(),
        counters: Counters::default(),
    };
    probe.ready.register(TaskId(7)).unwrap();
    probe.counters.on_timer_tick();
    assert_eq!(probe.ready.select_next(), Some(TaskId(7)));

    let snapshot = probe.kernel_snapshot();
    assert_eq!(snapshot.memory.map(MemorySnapshot::heap_free_bytes), Some(10));
    assert_eq!(snapshot.runnable_tasks, 1);
    assert_eq!(snapshot.counters.timer_ticks(), 1);
    assert_eq!(snapshot.counters.context_switches(), 0);
}
```

Run these commands from the working copy of `foundation/` with Rust 1.90.0, rustfmt and Clippy installed.

```sh
cargo +1.90.0 fmt --all -- --check
cargo +1.90.0 clippy --workspace --all-targets --offline --locked -- -D warnings
cargo +1.90.0 run --locked --offline --example reporter_probe
```

The `assert_eq!` calls document expected values. The example uses `unwrap()` only for fixed input. In the real adapter, handle `Duplicate`, `Full` and missing snapshots explicitly. Publish `Some(MemorySnapshot)` only after capturing consistent capacity and usage values. The shell then displays either a value or an “unavailable” status.

### Integration points for the shared image

To connect the scheduler prototype, use the entry points in `POC/ferrum_Poc_adaptative_sheduller/src/`. Capture memory snapshots under the allocator's protection near `init_heap` in `allocator.rs`. Keep PIC acknowledgment in the timer path in `interrupts.rs`. Define one tick source per scenario, especially when `shell.rs` or `ui.rs` advances a simulation. Call `record_context_switch()` after an actual context switch.

After heap mapping, `KernelHeap::boot_frame_usage() -> Option<BootFrameUsage>` reports counts of whole usable 4 KiB frames. Read `heap_frames()`, `page_table_frames()` and `remaining_frames()` for the heap, page tables and unused frames respectively. One boot with 30,923 usable frames reported `FRAME_USAGE heap=256 tables=3 remaining=30664`. These counts describe that run and can vary with the memory map.

Apply the Rust standards to the change. Keep `no_std` and `#![forbid(unsafe_code)]` in the portable scheduling policy. Justify each remaining `unsafe` block in the hardware adapter with a `SAFETY` comment describing its invariants. Bound the work done in an IRQ and keep display operations outside the critical section. Review units, errors and locking responsibilities with the shell and metrics maintainers.

See `foundation/kernel-core/src/` in the archive, the PoC paths above and the [bare-metal Rust target](https://doc.rust-lang.org/rustc/platform-support/x86_64-unknown-none.html).
