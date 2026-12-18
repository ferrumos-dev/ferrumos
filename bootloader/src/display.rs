//! Render directly through GOP. Only one scaled glyph lives on the stack.

use core::fmt::{self, Write};
use ferrum_bootloader::handoff::PreparedBoot;
use ferrum_bootloader::memory::Summary;
use font8x8::{UnicodeFonts, BASIC_FONTS};
use uefi::proto::console::gop::{BltOp, BltPixel, BltRegion, GraphicsOutput, PixelFormat};
use uefi::{Result, Status};

const BACKGROUND: BltPixel = BltPixel::new(12, 19, 30);
const TEXT: BltPixel = BltPixel::new(236, 241, 247);
const SUBTLE: BltPixel = BltPixel::new(150, 173, 198);
const ACCENT: BltPixel = BltPixel::new(88, 226, 190);
const DIVIDER: BltPixel = BltPixel::new(45, 64, 85);
const WIDTH: usize = 304;
const HEIGHT: usize = 244;
const MAX_SCALE: usize = 4;

pub(super) fn format_name(format: PixelFormat) -> &'static str {
    match format {
        PixelFormat::Bgr => "BGR",
        PixelFormat::Rgb => "RGB",
        PixelFormat::Bitmask => "Bitmask",
        PixelFormat::BltOnly => "BltOnly",
    }
}

/// The layout uses logical pixels. Leave at least eight pixels around the panel.
struct Panel<'a> {
    gop: &'a mut GraphicsOutput,
    origin: (usize, usize),
    scale: usize,
}

impl Panel<'_> {
    fn position(&self, x: usize, y: usize) -> (usize, usize) {
        (
            self.origin.0 + x * self.scale,
            self.origin.1 + y * self.scale,
        )
    }

    fn fill(&mut self, x: usize, y: usize, w: usize, h: usize, color: BltPixel) -> Result {
        self.gop.blt(BltOp::VideoFill {
            color,
            dest: self.position(x, y),
            dims: (w * self.scale, h * self.scale),
        })
    }

    fn text(&mut self, x: usize, y: usize, color: BltPixel, args: fmt::Arguments<'_>) -> Result {
        let mut line = Line {
            panel: self,
            x,
            y,
            color,
            error: Status::BAD_BUFFER_SIZE,
        };
        line.write_fmt(args).map_err(|_| line.error.into())
    }

    fn row(&mut self, y: usize, label: &str, value: fmt::Arguments<'_>) -> Result {
        self.text(0, y, SUBTLE, format_args!("{label}"))?;
        self.text(112, y, TEXT, value)
    }
}

struct Line<'a, 'b> {
    panel: &'a mut Panel<'b>,
    x: usize,
    y: usize,
    color: BltPixel,
    error: Status,
}

impl Write for Line<'_, '_> {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        let scale = self.panel.scale;
        let side = 8 * scale;
        let mut pixels = [BACKGROUND; 64 * MAX_SCALE * MAX_SCALE];
        for ch in text.chars() {
            if self.x + 8 > WIDTH || self.y + 8 > HEIGHT {
                return Err(fmt::Error);
            }
            let glyph = BASIC_FONTS.get(ch).ok_or(fmt::Error)?;
            for row in 0..side {
                for col in 0..side {
                    let set = glyph[row / scale] & (1 << (col / scale)) != 0;
                    pixels[row * side + col] = if set { self.color } else { BACKGROUND };
                }
            }
            let dest = self.panel.position(self.x, self.y);
            self.panel
                .gop
                .blt(BltOp::BufferToVideo {
                    buffer: &pixels[..side * side],
                    src: BltRegion::Full,
                    dest,
                    dims: (side, side),
                })
                .map_err(|e| {
                    self.error = e.status();
                    fmt::Error
                })?;
            self.x += 8;
        }
        Ok(())
    }
}

pub(super) fn render(
    gop: &mut GraphicsOutput,
    summary: &Summary,
    plan: &PreparedBoot,
    serial: bool,
) -> Result {
    let kernel = plan.kernel();
    let info = plan.info();
    let mode = gop.current_mode_info();
    let (width, height) = mode.resolution();
    let scale = (width / (WIDTH + 16))
        .min(height / (HEIGHT + 16))
        .min(MAX_SCALE);
    if scale == 0 {
        return Err(Status::UNSUPPORTED.into());
    }
    gop.blt(BltOp::VideoFill {
        color: BACKGROUND,
        dest: (0, 0),
        dims: (width, height),
    })?;
    let mut panel = Panel {
        gop,
        origin: ((width - WIDTH * scale) / 2, (height - HEIGHT * scale) / 2),
        scale,
    };
    panel.fill(0, 0, 12, 3, ACCENT)?;
    panel.fill(0, 5, 9, 3, ACCENT)?;
    panel.fill(0, 8, 3, 5, ACCENT)?;
    panel.text(20, 3, TEXT, format_args!("FerrumBoot"))?;
    panel.text(
        256,
        3,
        SUBTLE,
        format_args!("v{}", env!("CARGO_PKG_VERSION")),
    )?;
    panel.fill(0, 22, WIDTH, 1, DIVIDER)?;

    panel.text(0, 34, ACCENT, format_args!("UEFI / x86_64"))?;
    let format = format_name(mode.pixel_format());
    panel.row(48, "Display", format_args!("{width} x {height}  {format}"))?;
    let log_state = if serial { "Enabled" } else { "Unavailable" };
    panel.row(60, "Serial log", format_args!("{log_state}"))?;

    panel.text(0, 80, ACCENT, format_args!("MEMORY MAP"))?;
    panel.row(94, "Regions", format_args!("{}", summary.regions))?;
    panel.row(
        106,
        "Conventional",
        format_args!("{} KiB", summary.conventional_bytes / 1024),
    )?;
    panel.row(
        118,
        "Largest",
        format_args!("{} KiB", summary.largest_bytes / 1024),
    )?;
    panel.text(
        0,
        138,
        ACCENT,
        format_args!("KERNEL.ELF / LOADED, NOT STARTED"),
    )?;
    panel.row(
        152,
        "ELF64",
        format_args!(
            "{} segments, {} RELA",
            kernel.segments(),
            kernel.relocations()
        ),
    )?;
    panel.row(164, "Entry", format_args!("{:#x}", kernel.entry()))?;
    panel.text(0, 184, ACCENT, format_args!("HANDOFF PREVIEW / INACTIVE"))?;
    panel.row(
        198,
        "Paging",
        format_args!("4 levels, {} tables", info.table_pages),
    )?;
    panel.row(
        210,
        "Stack",
        format_args!("{} KiB + guard page", info.stack_bytes / 1024),
    )?;
    panel.fill(0, 226, WIDTH, 1, DIVIDER)?;
    panel.text(0, 236, ACCENT, format_args!("[Esc] Return to firmware"))
}
