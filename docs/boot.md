# Booting and verifying FerrumOS

The kernel in the root project boots in QEMU, displays a text console in the
framebuffer and reads a PS/2 keyboard. The image uses the code in `src/`.
The build uses no executables from the proofs of concept (PoCs).

The console echoes typed characters and lets you edit a line. The boot sequence
also initializes the reusable heap and periodic timer. The shell command parser
still needs to be integrated.

## Set up the tools

Install `rustup`, Python **3.11 or later** and QEMU for x86_64. From the
repository root, install the pinned toolchains.

```sh
rustup toolchain install 1.94.0 --profile minimal --component rustfmt,clippy --target x86_64-unknown-none
rustup toolchain install nightly-2026-03-07 --profile minimal --component rust-src,llvm-tools-preview,rustfmt,clippy
```

The first build needs network access to download the dependencies pinned in
both `Cargo.lock` files. Each toolchain has a specific role.

| Component | Toolchain and dependencies |
| --- | --- |
| Library and kernel in `src/` | Rust `1.94.0`, built-in target `x86_64-unknown-none` |
| Kernel boot interface | `bootloader_api = 0.11.15` |
| Host image builder in `tools/image-builder/` | `nightly-2026-03-07`, `bootloader = 0.11.15`, BIOS support only |
| Display and keyboard decoding | `font8x8 = 0.3.1`, `pc-keyboard = 0.7.0` |
| Heap pages and critical sections | `x86_64 = 0.15.5`, `spin = 0.12.3`, local `ferrum_alloc` crate |

The image builder has its own manifest, lockfile and Rust toolchain file. The
root workspace excludes the builder, the PoCs, `libs/ferrum_alloc` and the
benchmark in `research/heap-allocator/bench`. The launcher selects the required
toolchain at each step. A toolchain inherited from the shell cannot override
the kernel or builder toolchain.

On Linux, install your distribution's `qemu-system-x86` package. On Windows,
the launcher looks for `qemu-system-x86_64` in `PATH`, then checks
`%ProgramFiles%\qemu\qemu-system-x86_64.exe`. If you installed QEMU elsewhere,
set `QEMU` to the path of the executable without any arguments.

```powershell
$env:QEMU = 'D:\Tools\qemu\qemu-system-x86_64.exe'
```

On POSIX systems, use `export`.

```sh
export QEMU=/path/to/qemu-system-x86_64
```

## Build and run

Run these commands from the repository root.

```sh
python scripts/boot.py build
python scripts/boot.py run
```

Use `python3` if that is the name of the Python 3 executable on your system.
`build` builds the kernel and then writes the image to
`target/boot/ferrumos-bios.img`. The `run` command also rebuilds the image
before starting QEMU. If any step fails, the launcher stops. It never falls
back to an older image after a compilation error.

The QEMU window shows the FerrumOS version and a `>` prompt. Click inside the
window to type. Press `Ctrl+Alt` to release the keyboard and mouse from QEMU.

| Input | Behavior |
| --- | --- |
| Letters and symbols | **French AZERTY** layout, printable UTF-8 characters, Shift, Caps Lock and AltGr |
| Backspace | Removes the last complete character, including an accented character |
| Escape | Clears the current line |
| Enter | Finishes the line, writes its contents to the serial log and displays a new prompt |
| Full line | Ignores further characters and preserves the text already entered |

The line holds up to **128 UTF-8 bytes**, which can be fewer than 128
characters. The console does not interpret navigation keys, control shortcuts
or function keys as commands. It does not handle dead keys or character
composition. Tab inserts no character. The driver API also supports a US layout,
but the boot sequence selects AZERTY. The font covers ASCII and Latin-1.
Other characters, such as the euro sign, appear as `?` on screen and remain
intact in the UTF-8 line and serial log.

## Boot sequence

```text
scripts/boot.py
  -> ELF kernel from src/main.rs, built with Rust 1.94.0
  -> BIOS image from tools/image-builder, built with the pinned nightly
  -> QEMU -> bootloader 0.11.15 -> BootInfo -> boot::run
  -> COM1 -> physical memory map -> heap pages -> allocate/free check
  -> framebuffer -> PS/2 keyboard -> cooperative executor -> IDT and PIC/PIT
  -> enable IF -> input and diagnostic tasks -> wait for the timer
```

The bootloader supplies the initial execution context, stack, memory map,
physical memory mapping requested in `BootloaderConfig` and framebuffer.
`src/main.rs` declares the ABI that `bootloader_api` expects and defines the
panic handler that halts execution. `src/boot/runtime.rs` owns the drivers
throughout the input loop.

- COM1 transmits at **115200 baud, 8 data bits, no parity, 1 stop bit**.
  Hardware waits are bounded. Serial lines end in CRLF.
- The framebuffer console validates the format, dimensions, stride and buffer
  length before writing. It supports RGB, BGR and 8-bit grayscale, scrolling
  and erasing the previous character.
- The PS/2 driver configures translation to scan code set 1, disables keyboard
  and mouse IRQs and the mouse port, then enables keyboard input. Both hardware
  waits and command retries are bounded.
- The heap maps 1 MiB at `0x4444_4444_0000` using whole usable frames.
  `LinkedListHeap` reuses and coalesces freed blocks. Each allocation is an
  RAII handle. Dropping it returns the block to the allocator and leaves the
  heap mapped. The same lock protects allocations and consistent snapshots.
  If initialization fails partway through, reboot before trying again.
- The IDT routes IRQ0 from the master PIC to the PIT handler. IRQ0 is the only
  unmasked IRQ. The PIT uses divisor `11_932` with a `1_193_182` Hz input.
  The handler records one tick and acknowledges the PIC. Boot enables the
  interrupt flag (IF) after this setup. Each loop iteration then uses
  `sti; hlt` to wait for a wakeup.

The architecture code in `src/arch/x86_64/` and the drivers encapsulate
privileged operations and document their `SAFETY` preconditions. The portable
`kernel` module continues to forbid `unsafe` code.

## Checks and evidence

The hardware test uses the actual image from the same build.

```sh
python scripts/boot.py test --timeout 30
```

The 30-second timeout starts after the build and covers execution and all
verification exchanges with QEMU. The test runs QEMU without a window.

1. Wait for `FERRUMOS_BOOT_OK`, `MEMORY_MAP_READY`, `HEAP_READY`,
   `HEAP_ALLOC_FREE_OK`, `DISPLAY_READY`, `KEYBOARD_READY`, `TIMER_READY`,
   `HEAP_IRQ_SAFE_OK`, `INPUT_TASK_READY` and `KERNEL_PRIORITY_OK`. Check the
   physical memory totals for the 128 MiB machine, the `FRAME_USAGE` report
   and `HEAP_SAMPLE capacity=1048576 used=0 free=1048576`. The kernel allocates
   two blocks, writes and reads their contents, checks that they are independent,
   then frees and reuses one block. It requests an oversized allocation to verify
   that the allocator rejects it and checks that all heap capacity is available
   again. It repeats the check with IRQs enabled and verifies that the locks
   restored the caller's IF state before reporting `HEAP_IRQ_SAFE_OK`.
2. Require two `TIMER_SAMPLE` lines with strictly increasing ticks and
   milliseconds. Each conversion must match the PIT frequency ratio. A single
   IRQ or a stalled counter fails this check.
3. Inject the physical keys `t`, `e`, `s`, `x`, Backspace, `t` and Enter through
   the QMP monitor.
4. Wait for the exact acknowledgment `INPUT_LINE: test` from the PS/2 keyboard
   and the kernel's cooperative line editor task.
5. Capture the framebuffer. Check its dimensions, confirm the image is complete
   and verify that it contains multiple colors.
6. Shut down QEMU cleanly and record the result.

The test requires exactly one complete `FRAME_USAGE` line. The heap frame count
multiplied by 4,096 must match the heap capacity in bytes. Heap frames, page
table frames and remaining frames must add up to the usable frame count from
`MEMORY_USABLE`. The launcher writes these counts to `boot_frames.heap_frames`,
`boot_frames.page_table_frames` and `boot_frames.remaining_frames` in
`summary.json`.

One local QEMU run reported **30,923 usable frames**. The heap used 256 frames
and its page tables used 3, leaving 30,664 frames. The serial log recorded
`FRAME_USAGE heap=256 tables=3 remaining=30664`. These counts depend on the
boot memory map. Dropping all allocated blocks restored the full 1 MiB of
free heap space while the physical frames remained mapped.

A panic, a missing marker, a uniform image, an early QEMU exit or a timeout
fails the command. The image check detects a blank screen. It does not
recognize text or verify that every glyph is legible.

Rust host tests cover framebuffer bounds, scrolling, erasure, keyboard layouts
and modifiers, PS/2 errors and the UTF-8 line buffer. They also cover memory
map errors, snapshot invariants, priorities, FIFO ordering, task blocking and
wakeup, and counters. Host heap tests use an owned region to check allocation,
zero-initialization, release, reuse, exhaustion and rejection of a second
initialization. Clock conversion tests cover invalid parameters and arithmetic
limits. Python tests cover the launcher and its failure paths. See the
[README](../README.md#quality-checks) for the commands.

The [root workflow](../.github/workflows/kernel.yml) runs these checks on Linux
and retains the diagnostic files. The historical heap and scheduler PoC checks
keep their [separate workflow](../.github/workflows/kernel-tests.yml).

## Diagnostics

Generated files stay under `target/`, which Git ignores.

| File | Contents |
| --- | --- |
| `target/boot/build.log` | Kernel and image build commands and output |
| `target/boot/ferrumos-bios.img` | Bootable BIOS image, published only after a successful build |
| `target/boot/serial.log` | Serial log from an interactive `run` session |
| `target/boot/results/serial.log` | Serial log from the automated test |
| `target/boot/results/qemu.stderr.log` | QEMU output and errors during the test |
| `target/boot/results/screen.ppm` | Framebuffer capture used for verification |
| `target/boot/results/summary.json` | Result, image SHA-256 digest, QEMU command, timeout, duration, physical memory, `boot_frames` counts, heap sample, two timer observations and framebuffer dimensions |

For a pull request, attach diagnostics from the tested revision or link to the
CI artifact. A successful build alone cannot establish that the drivers work.
After changing boot code or drivers, run the test again. Logs from an older
image cannot substitute for a fresh run.

## Integration interfaces

| Owner | Integration point |
| --- | --- |
| Benjamin | `src/boot/` controls initialization order. `TextConsole`, `SerialPort` and `Ps2Keyboard` own their resources. Port access goes through `arch::x86_64::io`. |
| Elias | Use `InputEvent` and `InputLine<N>` for the future shell and `core::fmt::Write` for output. The parser must never read keyboard ports directly. |
| Memory and timer | `arch::x86_64::memory::heap()` returns the initialized heap. Allocations are owned and released on `drop`. The timer adapter owns the IDT and PIC/PIT. Define who owns and acknowledges each additional IRQ before enabling it. |
| Monitoring | Import `kernel::memory::MemoryReporter` and read `heap.memory_snapshot()`. `heap.stats()` also reports live requested bytes, allocations and failures. Read `heap.boot_frame_usage()` for the physical frames used at boot. Capture `arch::x86_64::interrupts::clock_snapshot()` once and add its total to the snapshot with `executor.counters().with_timer_ticks(clock.ticks())`. Use the input frequency and divisor from that same sample to display elapsed time outside the IRQ handler and after releasing the lock. |

`Ps2Keyboard::poll_event` consumes at most one available byte per call and
produces typed events. The keyboard decoder and `InputLine` can be reused
without hardware access. `TextConsole` implements `core::fmt::Write` through a
mutable borrow of the framebuffer. Pass that borrow or an explicit output
interface to consumers to avoid creating a second global owner.

## Current scope

The reference configuration uses **BIOS, QEMU machine `pc`, TCG acceleration,
one CPU, 128 MiB of RAM and `std` video**. Cooperative tasks poll the keyboard
while the timer wakes the idle CPU. Critical sections preserve the previous
IF state. Allocation, locking and console output stay in normal execution
outside the timer handler.

The kernel runs task functions on a shared stack. The heap has a fixed capacity
of 1 MiB. Its `used` measurement includes rounding and alignment, while
`HeapStats::live_bytes` tracks requested bytes in live allocations. Timer
duration derives from delivered IRQs and rounds down to whole milliseconds.
Preemption, independent task stacks, a command shell, file and network
services, UEFI, multiprocessing and real hardware all require additional
test scenarios.

Technical references include the [boot API](https://docs.rs/bootloader_api/0.11.15/bootloader_api/),
[BIOS builder](https://docs.rs/bootloader/0.11.15/bootloader/),
[PS/2 decoder](https://docs.rs/pc-keyboard/0.7.0/pc_keyboard/)
and [project architecture](./architecture.md).
