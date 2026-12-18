//! Checked accounting for a snapshot taken while UEFI boot services are live.

use uefi::boot::{MemoryDescriptor, MemoryType, PAGE_SIZE};

/// Statistics for one memory map. Counts exclude any later firmware allocations.
#[derive(Debug, Default, Eq, PartialEq)]
pub struct Summary {
    /// Number of descriptors, including firmware reservations and MMIO.
    pub regions: usize,
    /// Bytes marked EfiConventionalMemory, excluding all other memory types.
    pub conventional_bytes: u64,
    /// Size in bytes of the largest individual conventional descriptor.
    pub largest_bytes: u64,
}

/// Reason a snapshot cannot be used for diagnostics.
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum MapError {
    /// The firmware supplied no descriptors.
    Empty,
    /// A range is empty or its physical start is not page-aligned.
    InvalidRange,
    /// A range overlaps its predecessor or the map is unsorted.
    OutOfOrder,
    /// A byte count or physical end address does not fit in 64 bits.
    Overflow,
}

/// Validate a map sorted by physical start, then report conventional memory.
///
/// Returns a [`MapError`] on malformed input. Gaps and unknown memory types
/// are allowed. Callers must acquire a fresh map before leaving boot services.
pub fn summarize<'a>(
    entries: impl IntoIterator<Item = &'a MemoryDescriptor>,
) -> Result<Summary, MapError> {
    let mut summary = Summary::default();
    let mut previous_end = 0;
    for entry in entries {
        let page_size = PAGE_SIZE as u64;
        if entry.page_count == 0 || !entry.phys_start.is_multiple_of(page_size) {
            return Err(MapError::InvalidRange);
        }
        if entry.phys_start < previous_end {
            return Err(MapError::OutOfOrder);
        }
        let bytes = entry
            .page_count
            .checked_mul(page_size)
            .ok_or(MapError::Overflow)?;
        previous_end = entry
            .phys_start
            .checked_add(bytes)
            .ok_or(MapError::Overflow)?;
        summary.regions += 1;
        if entry.ty == MemoryType::CONVENTIONAL {
            summary.conventional_bytes = summary
                .conventional_bytes
                .checked_add(bytes)
                .ok_or(MapError::Overflow)?;
            summary.largest_bytes = summary.largest_bytes.max(bytes);
        }
    }
    if summary.regions == 0 {
        return Err(MapError::Empty);
    }
    Ok(summary)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn region(ty: MemoryType, start: u64, pages: u64) -> MemoryDescriptor {
        MemoryDescriptor {
            ty,
            phys_start: start,
            page_count: pages,
            ..Default::default()
        }
    }

    #[test]
    fn separates_conventional_memory_from_firmware_and_devices() {
        let map = [
            region(MemoryType::CONVENTIONAL, 0, 2),
            region(MemoryType::BOOT_SERVICES_DATA, 0x2000, 1),
            region(MemoryType::LOADER_DATA, 0x3000, 1),
            region(MemoryType::CONVENTIONAL, 0x8000, 3),
            region(MemoryType::MMIO, 0xf0000000, 4096),
        ];
        assert_eq!(
            summarize(&map),
            Ok(Summary {
                regions: 5,
                conventional_bytes: 5 * 4096,
                largest_bytes: 3 * 4096,
            })
        );
    }

    #[test]
    fn a_reserved_only_map_is_distinct_from_an_empty_map() {
        assert_eq!(summarize(&[]), Err(MapError::Empty));
        let map = [region(MemoryType::RESERVED, 0, 1)];
        assert_eq!(summarize(&map).unwrap().conventional_bytes, 0);
    }

    #[test]
    fn rejects_empty_and_unaligned_ranges() {
        for (start, pages) in [(0, 0), (1, 2)] {
            let map = [region(MemoryType::CONVENTIONAL, start, pages)];
            assert_eq!(summarize(&map), Err(MapError::InvalidRange));
        }
    }

    #[test]
    fn never_double_counts_overlapping_pages() {
        let map = [
            region(MemoryType::RESERVED, 0, 2),
            region(MemoryType::CONVENTIONAL, 4096, 2),
        ];
        assert_eq!(summarize(&map), Err(MapError::OutOfOrder));
    }

    #[test]
    fn rejects_page_and_physical_address_overflow() {
        for (start, pages) in [(0, u64::MAX), (u64::MAX - 4095, 2)] {
            let map = [region(MemoryType::CONVENTIONAL, start, pages)];
            assert_eq!(summarize(&map), Err(MapError::Overflow));
        }
    }
}
