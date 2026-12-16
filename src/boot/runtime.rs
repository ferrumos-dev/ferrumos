use core::fmt::{self, Write};

use bootloader_api::BootInfo;

use crate::arch::x86_64::cpu;
use crate::drivers::display::TextConsole;
use crate::drivers::input::{InputEvent, KeyboardLayout, Ps2Keyboard};
use crate::drivers::serial::SerialPort;
use crate::ui::shell::{self, Shell};

struct Console<'a> {
    display: TextConsole<'a>,
    serial: SerialPort,
    serial_enabled: bool,
}

impl Write for Console<'_> {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        self.display.write_str(text)?;
        // A failed diagnostic port must not truncate formatted screen output.
        if self.serial_enabled && self.serial.write_str(text).is_err() {
            self.serial_enabled = false;
        }
        Ok(())
    }
}

impl shell::Console for Console<'_> {
    /// Clears the framebuffer only: COM1 keeps the full session as a log.
    fn clear(&mut self) -> fmt::Result {
        self.display.clear();
        Ok(())
    }

    fn backspace(&mut self) -> fmt::Result {
        self.display.write_char('\u{8}');
        if self.serial_enabled && self.serial.write_str("\u{8} \u{8}").is_err() {
            self.serial_enabled = false;
        }
        Ok(())
    }
}

/// Initialize the boot console and run the shell on polled keyboard input.
///
/// Called once from the bootloader entry point with exclusive boot information.
/// Keyboard events are fed to [`Shell`] one character at a time; the shell
/// writes to the framebuffer and COM1 through the same console.
/// The framebuffer, COM1 and PS/2 controller stay owned by this function. No
/// interrupt handler or other CPU may use these devices during this phase.
pub fn run(boot_info: &'static mut BootInfo) -> ! {
    cpu::disable_interrupts();
    // SAFETY: this is the first entry on the only active CPU. Interrupts are
    // disabled and no other driver owns COM1 for the lifetime of the boot loop.
    let mut serial = match unsafe { SerialPort::initialize() } {
        Ok(serial) => serial,
        Err(_) => cpu::halt_forever(),
    };
    let _ = serial.write_str("FERRUMOS_BOOT_OK\n");

    let Some(framebuffer) = boot_info.framebuffer.as_mut() else {
        let _ = serial.write_str("BOOT_FAILED: framebuffer unavailable\n");
        cpu::halt_forever();
    };
    let info = framebuffer.info();
    let display = match TextConsole::new(framebuffer.buffer_mut(), info) {
        Ok(display) => display,
        Err(error) => {
            let _ = writeln!(serial, "BOOT_FAILED: framebuffer {error:?}");
            cpu::halt_forever();
        }
    };
    let _ = serial.write_str("DISPLAY_READY\n");
    let _ = writeln!(serial, "FRAMEBUFFER {}x{}", info.width, info.height);
    let mut console = Console {
        display,
        serial,
        serial_enabled: true,
    };
    // SAFETY: the boot CPU exclusively owns i8042; maskable interrupts remain
    // disabled and the polling driver disables keyboard/mouse IRQ generation.
    let mut keyboard = match unsafe { Ps2Keyboard::initialize(KeyboardLayout::Azerty) } {
        Ok(keyboard) => keyboard,
        Err(error) => {
            let _ = writeln!(console, "BOOT_FAILED: keyboard {error:?}");
            cpu::halt_forever();
        }
    };
    let _ = console.serial.write_str("KEYBOARD_READY\n");
    let mut shell = Shell::new();
    // Console errors are not fatal: the display never fails and a failing
    // COM1 is disabled inside `Console`, so the shell keeps running.
    let _ = writeln!(console, "Keyboard: French AZERTY. Esc clears the line.");
    let _ = shell.start(&mut console);
    let mut input_error_reported = false;
    loop {
        match keyboard.poll_event() {
            Ok(Some(InputEvent::Character(character))) => {
                let _ = shell.handle_char(character, &mut console);
            }
            Ok(Some(InputEvent::Backspace)) => {
                let _ = shell.handle_char('\u{8}', &mut console);
            }
            Ok(Some(InputEvent::Enter)) => {
                // A stable serial acknowledgement makes hardware-input checks
                // independent of terminal control characters and display pixels.
                if console.serial_enabled {
                    let _ = writeln!(console.serial, "\nINPUT_LINE: {}", shell.line());
                }
                let _ = shell.handle_char('\n', &mut console);
            }
            Ok(Some(InputEvent::Escape)) => {
                let _ = shell.cancel_line(&mut console);
            }
            Ok(None) => {}
            Err(error) => {
                // Keep malformed input observable without flooding the console
                // or interpreting corrupted scancodes as user characters.
                if !input_error_reported {
                    let _ = writeln!(console.serial, "INPUT_WARNING: {error:?}");
                    input_error_reported = true;
                }
            }
        }
        core::hint::spin_loop();
    }
}
