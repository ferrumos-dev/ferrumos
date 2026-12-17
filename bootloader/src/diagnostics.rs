//! Optional firmware serial output. A failed port must not block the display.

use core::fmt::{self, Write};
use uefi::boot::{self, ScopedProtocol};
use uefi::proto::console::serial::Serial;

pub(super) struct Log(Option<ScopedProtocol<Serial>>);

impl Log {
    pub(super) fn open() -> Self {
        let port = boot::get_handle_for_protocol::<Serial>()
            .and_then(boot::open_protocol_exclusive::<Serial>);
        Self(port.ok())
    }

    pub(super) fn enabled(&self) -> bool {
        self.0.is_some()
    }

    pub(super) fn line(&mut self, args: fmt::Arguments<'_>) {
        if self.enabled() && write!(self, "{args}\r\n").is_err() {
            self.0 = None;
        }
    }
}

impl Write for Log {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        // Serial::write_exact retries timeouts indefinitely. Stop on the first
        // firmware error instead, even when a prefix was already transmitted.
        self.0
            .as_mut()
            .ok_or(fmt::Error)?
            .write(text.as_bytes())
            .map_err(|_| fmt::Error)
    }
}
