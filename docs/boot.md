# Booting and checking FerrumOS

The root project's kernel boots in QEMU, shows a text console in the framebuffer
and receives keystrokes from a PS/2 keyboard. The code that runs comes from
`src/`; no PoC executable is used to build this image.

After boot, the console starts the `src/ui/shell` shell behind the `ferrum> `
prompt. It edits the typed line and runs the `help`, `version`, `clear` and
`stats` commands. With no telemetry wired in, `stats` reports that statistics are
unavailable. The milestone covered here is boot, display, diagnostics, input and
running the shell commands.

## Set up the tools

Install `rustup`, Python **3.11 or newer** and QEMU x86_64. From the repository
root, install the pinned toolchains:

```sh
rustup toolchain install 1.94.0 --profile minimal --component rustfmt,clippy --target x86_64-unknown-none
rustup toolchain install nightly-2026-03-07 --profile minimal --component rust-src,llvm-tools-preview,rustfmt,clippy
```

The first build also downloads the dependencies locked in the two `Cargo.lock`
files, so it needs network access. The versions have distinct roles:

| Component | Toolchain and dependencies |
| --- | --- |
| Library and kernel in `src/` | Rust `1.94.0`, built-in target `x86_64-unknown-none` |
| Kernel boot interface | `bootloader_api = 0.11.15` |
| Host image builder in `tools/image-builder/` | `nightly-2026-03-07`, `bootloader = 0.11.15`, BIOS support only |
| Display and keyboard decoding | `font8x8 = 0.3.1`, `pc-keyboard = 0.7.0` |

The image builder has its own manifest, lockfile and Rust toolchain file. It is
excluded from the root workspace, like the PoCs, `libs/ferrum_alloc` and the
`research/heap-allocator/bench` benchmark. The launcher commands explicitly select
the expected toolchain for each step; a toolchain inherited from the terminal does
not replace the kernel's or the builder's.

On Linux, install your distribution's `qemu-system-x86` package. On Windows, the
launcher looks for `qemu-system-x86_64` in `PATH`, then at
`%ProgramFiles%\qemu\qemu-system-x86_64.exe`. For a different installation, set
the `QEMU` variable to the path of the executable, without arguments:

```powershell
$env:QEMU = 'D:\Tools\qemu\qemu-system-x86_64.exe'
```

On a POSIX system:

```sh
export QEMU=/path/to/qemu-system-x86_64
```

## Build and run

From the repository root:

```sh
python scripts/boot.py build
python scripts/boot.py run
```

Use `python3` if that is the name of Python 3 on your machine. `build` builds the
kernel, then the image `target/boot/ferrumos-bios.img`. `run` also rebuilds the
image before starting QEMU. A failing step stops the command; the launcher does
not reuse an old image after a build error.

The window shows the FerrumOS version and a `>` prompt. Click inside it to type
text. `Ctrl+Alt` releases QEMU's keyboard/mouse capture.

| Input | Behavior |
| --- | --- |
| Letters and symbols | **French AZERTY** layout, printable UTF-8 characters, Shift, Caps Lock and AltGr |
| Backspace | Removes the last whole character, including an accented character |
| Escape | Clears the current line |
| Enter | Ends the line, writes its content to the serial log and shows a new prompt |
| Full line | Extra characters are ignored; the characters already typed stay intact |

A line holds at most **128 UTF-8 bytes**, so possibly fewer than 128 characters.
Navigation keys, control shortcuts and function keys are not interpreted as
commands. The console does not handle dead keys or compose sequences. Tab does
not insert a character into the line. The US layout exists in the driver API;
boot selects AZERTY. The font covers ASCII and Latin-1. Any other character, such
as the euro sign, appears as `?` on screen while staying intact in the UTF-8 line
and in the serial log.

## Boot path

```text
scripts/boot.py
  -> kernel ELF: src/main.rs, built with Rust 1.94.0
  -> BIOS image: tools/image-builder, built with the pinned nightly
  -> QEMU -> bootloader 0.11.15 -> BootInfo -> boot::run
  -> COM1 -> framebuffer -> PS/2 keyboard -> line-editing loop
```

The bootloader provides the initial context, the stack, the memory map and the
framebuffer. `src/main.rs` declares the ABI expected by `bootloader_api`, as well
as the terminal panic handler. `src/boot/runtime.rs` owns the drivers for the
whole input loop and passes each keyboard event to the shell (character,
Backspace, Enter; Escape clears the line). The shell writes to the framebuffer and
to COM1 through the same console; `clear` only clears the screen, the serial log
keeps the whole session.

- COM1 transmits at **115200 baud, 8 data bits, no parity, 1 stop bit**. Hardware
  waits are bounded and serial line endings use CRLF.
- The framebuffer console validates format, dimensions, stride and length before
  writing. It supports RGB, BGR and 8-bit grayscale, with scrolling and erasing
  the previous character.
- The PS/2 driver configures translation to scan code set 1, disables the
  keyboard/mouse IRQs and the mouse port, then enables keyboard input. Its waits
  and command retries are bounded.

Privileged operations are wrapped in `src/arch/x86_64/` and the drivers, with
their `SAFETY` preconditions. The portable `kernel` module keeps its ban on
`unsafe` code.

## Checks and evidence

The hardware test uses the real image produced by the same build:

```sh
python scripts/boot.py test --timeout 30
```

The 30-second timeout covers execution and the verification exchanges with QEMU,
after the build. The test starts QEMU without a window and:

1. waits for the serial lines `FERRUMOS_BOOT_OK`, `DISPLAY_READY` and `KEYBOARD_READY`;
2. injects the physical keys `h`, `e`, `l`, `x`, Backspace, `p`, Enter through the
   QMP monitor;
3. waits for the exact acknowledgement `INPUT_LINE: help`, produced by the PS/2
   keyboard and the shell's line editing, then the line `Available commands:`
   produced by the `help` command running in the kernel;
4. captures the framebuffer and checks its dimensions, its completeness and the
   presence of several colors;
5. shuts QEMU down cleanly and writes the verdict.

A panic, a missing marker, a uniform image, QEMU exiting early or an exceeded
timeout make the command fail. The image check detects a blank screen; it is not
text recognition and does not validate that every glyph is readable.

The host Rust tests cover framebuffer limits, scrolling, erasing, keyboard layouts
and modifiers, PS/2 errors and the UTF-8 line. The Python tests check, among other
things, the launcher and its failure paths. The commands are listed in the
[README](../README.md#quality-checks).

The [root workflow](../.github/workflows/kernel.yml) runs these checks on Linux and
keeps the diagnostic files. The historical heap and scheduler-PoC checks keep their
[separate workflow](../.github/workflows/kernel-tests.yml).

## Diagnostics

Generated files stay in `target/`, which Git ignores.

| File | Content |
| --- | --- |
| `target/boot/build.log` | Commands and output of the kernel and image builds |
| `target/boot/ferrumos-bios.img` | BIOS image to run, published only after a successful build |
| `target/boot/serial.log` | Serial log of an interactive `run` session |
| `target/boot/results/serial.log` | Serial log of the automated test |
| `target/boot/results/qemu.stderr.log` | QEMU output and errors during the test |
| `target/boot/results/screen.ppm` | Framebuffer capture used for the check |
| `target/boot/results/summary.json` | Verdict, QEMU command, timeout, duration, SHA-256 hash of the image and observed result |

For a PR, attach the diagnostics of the tested revision or the link to the CI
artifact. A successful build alone does not prove that the drivers work. Logs from
an old image do not replace a new run after a change to boot or to the drivers.

## Interfaces for the next steps

| Owner | Integration point |
| --- | --- |
| Benjamin | `src/boot/` keeps the initialization order; `TextConsole`, `SerialPort` and `Ps2Keyboard` own their resources. Port access goes through `arch::x86_64::io`. |
| Elias | The shell receives the `InputEvent`s translated into characters by `src/boot/runtime.rs` and writes through `ui::shell::Console`. It never reads the keyboard ports. Wire in a `StatsProvider` once telemetry exists. |
| Mathias | Wire in memory, heap and IRQs after defining their invariants. To replace polling, establish the IDT, routing, acknowledgement and controller ownership before enabling interrupts. |
| Rayan | Connect the future telemetry snapshots and the monitor to the kernel interfaces and the text output, outside critical sections. This console publishes no synthetic memory snapshot. |

`Ps2Keyboard::poll_event` consumes at most one available byte per call and produces
typed events. Keyboard decoding and `InputLine` can be reused without hardware
access. `TextConsole` implements `core::fmt::Write` on a mutable borrow of the
framebuffer; pass that borrow or an explicit output interface to consumers rather
than creating a second global owner.

## Current scope

The reference configuration is **BIOS, QEMU `pc` machine, TCG acceleration, one
CPU, 128 MiB of RAM and `std` display**. Boot keeps maskable interrupts disabled
and polls for keystrokes, which keeps the CPU busy. Blocking waits with hardware
wake-up will depend on IRQ integration.

The current kernel does not yet initialize a heap, FerrumOS-owned paging, a timer
or a scheduler, so the shell has no memory snapshot or uptime to display.
File/network services, UEFI, multiprocessor boot and real hardware are not
validated by this scenario.

Technical references: [boot API](https://docs.rs/bootloader_api/0.11.15/bootloader_api/),
[BIOS builder](https://docs.rs/bootloader/0.11.15/bootloader/),
[PS/2 decoding](https://docs.rs/pc-keyboard/0.7.0/pc_keyboard/)
and [project architecture](./architecture.md).
