//! Versioned x86_64 boot data shared by the UEFI loader and the kernel.
//!
//! All fields are little-endian u64 values. No references, Rust enums or
//! firmware-owned pointers cross the boundary. The preview is never executable.

#![no_std]
#![forbid(unsafe_code)]

/// Protocol signature in memory.
pub const MAGIC: u64 = u64::from_le_bytes(*b"FERRUM01");
/// Layout version, independent of the loader release.
pub const VERSION: u64 = 1;
/// Boot services still own memory. Never give this state to a running kernel.
pub const PREVIEW: u64 = 1;
/// Size of a hardware page and a UEFI memory page in bytes.
pub const PAGE_BYTES: u64 = 4096;
/// Initial kernel stack size shared with the BIOS configuration.
pub const STACK_BYTES: u64 = 128 * 1024;
/// Link-time offset zero of the relocated kernel in the new address space.
pub const KERNEL_BASE: u64 = 0xffff_ffff_8000_0000;
/// Exclusive upper end of the downward-growing kernel stack.
pub const STACK_TOP: u64 = 0xffff_ffff_9000_0000;
/// Address of the read-only header in the prepared mappings.
pub const INFO_BASE: u64 = 0xffff_ffff_a000_0000;
/// The memory descriptors follow the header page.
pub const MAP_BASE: u64 = INFO_BASE + PAGE_BYTES;
/// Address of the GOP pixel buffer in the prepared mappings.
pub const FRAMEBUFFER_BASE: u64 = 0xffff_ffff_b000_0000;
/// Red, green, blue, reserved, in increasing byte order.
pub const RGB: u64 = 1;
/// Blue, green, red, reserved, in increasing byte order.
pub const BGR: u64 = 2;

/// One physical memory range. Unknown types must remain reserved.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Region {
    /// First physical byte, page-aligned.
    pub start: u64,
    /// Length in 4096-byte pages.
    pub pages: u64,
    /// Numeric UEFI memory type, including firmware-specific values.
    pub kind: u64,
    /// Unmodified EFI_MEMORY_ATTRIBUTE bits.
    pub attributes: u64,
}

/// Descriptor for a directly accessible 32-bit pixel buffer.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Framebuffer {
    /// Physical address reported by GOP.
    pub physical: u64,
    /// Virtual address of the first pixel.
    pub address: u64,
    /// Firmware-reported buffer length in bytes.
    pub bytes: u64,
    /// Visible pixels per row.
    pub width: u64,
    /// Visible rows.
    pub height: u64,
    /// Pixels per scan line including padding.
    pub stride: u64,
    /// Either [`RGB`] or [`BGR`].
    pub format: u64,
}

impl Framebuffer {
    /// Whether whole scan lines fit a page-aligned RGB or BGR buffer.
    pub fn is_valid(&self) -> bool {
        self.physical != 0
            && self.physical.is_multiple_of(PAGE_BYTES)
            && self.physical.checked_add(self.bytes).is_some()
            && self.address == FRAMEBUFFER_BASE
            && matches!(self.format, RGB | BGR)
            && self.width > 0
            && self.height > 0
            && self.stride >= self.width
            && self
                .stride
                .checked_mul(self.height)
                .and_then(|n| n.checked_mul(4))
                .is_some_and(|n| n <= self.bytes)
    }
}

/// Header at [`INFO_BASE`]. Physical ranges remain reserved for the loader.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct BootInfo {
    /// Must equal [`MAGIC`].
    pub magic: u64,
    /// Must equal [`VERSION`].
    pub version: u64,
    /// Size of this header in bytes.
    pub header_bytes: u64,
    /// Only [`PREVIEW`] is defined in this version.
    pub state: u64,
    /// Physical address of the PML4, first page of the table allocation.
    pub root: u64,
    /// Size of the table allocation in pages.
    pub table_pages: u64,
    /// Physical address of the relocated kernel.
    pub kernel_physical: u64,
    /// Reserved image span in bytes, including holes.
    pub kernel_bytes: u64,
    /// Virtual base used for ELF relocations.
    pub kernel_virtual: u64,
    /// Virtual entry point, never a firmware function pointer.
    pub entry: u64,
    /// Physical address of the first stack page.
    pub stack_physical: u64,
    /// Size in bytes, excluding the unmapped guard.
    pub stack_bytes: u64,
    /// Exclusive virtual end, before setting up a call frame.
    pub stack_top: u64,
    /// Physical start of the descriptor buffer.
    pub map_physical: u64,
    /// Read-only virtual address of the first descriptor.
    pub map_virtual: u64,
    /// Number of populated [`Region`] records.
    pub region_count: u64,
    /// Size of one record in bytes.
    pub region_bytes: u64,
    /// Graphics mode and address information.
    pub framebuffer: Framebuffer,
}

impl BootInfo {
    /// Check the format before interpreting any addresses. This does not
    /// validate the mappings or grant permission to reclaim firmware memory.
    pub fn is_preview(&self) -> bool {
        self.magic == MAGIC
            && self.version == VERSION
            && self.state == PREVIEW
            && self.header_bytes == size_of::<Self>() as u64
            && self.region_bytes == size_of::<Region>() as u64
    }
}

const _: () = assert!(size_of::<BootInfo>() == 192 && size_of::<Region>() == 32);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_matches_the_v1_offsets_in_both_builds() {
        assert_eq!(core::mem::offset_of!(BootInfo, root), 32);
        assert_eq!(core::mem::offset_of!(BootInfo, entry), 72);
        assert_eq!(core::mem::offset_of!(BootInfo, stack_top), 96);
        assert_eq!(core::mem::offset_of!(BootInfo, map_physical), 104);
        assert_eq!(core::mem::offset_of!(BootInfo, framebuffer), 136);
        assert_eq!(core::mem::offset_of!(Region, attributes), 24);
    }

    #[test]
    fn scan_lines_include_padding_and_never_wrap() {
        let fb = Framebuffer {
            physical: 0x8000_0000,
            address: FRAMEBUFFER_BASE,
            bytes: 1024 * 600 * 4,
            width: 800,
            height: 600,
            stride: 1024,
            format: BGR,
        };
        assert!(fb.is_valid());
        for invalid in [
            Framebuffer {
                bytes: fb.bytes - 1,
                ..fb
            },
            Framebuffer { stride: 799, ..fb },
            Framebuffer {
                height: u64::MAX,
                ..fb
            },
            Framebuffer {
                physical: u64::MAX - 4095,
                ..fb
            },
            Framebuffer { format: 0, ..fb },
        ] {
            assert!(!invalid.is_valid());
        }
    }
}
