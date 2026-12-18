//! Build inactive x86_64 four-level tables in a pinned-size, page-aligned arena.
//! No firmware page tables or control registers are modified.

use crate::handoff::PrepareError;
use alloc::vec::Vec;
use ferrum_boot_protocol::PAGE_BYTES;

const PRESENT: u64 = 1;
const WRITE: u64 = 1 << 1;
const WRITE_THROUGH: u64 = 1 << 3;
const CACHE_DISABLE: u64 = 1 << 4;
const NX: u64 = 1 << 63;
const ADDRESS: u64 = 0x000f_ffff_ffff_f000;

#[derive(Clone, Copy)]
pub(crate) enum Access {
    Code,
    ReadOnly,
    Data,
    Device,
}

impl Access {
    fn flags(self) -> u64 {
        match self {
            Self::Code => PRESENT,
            Self::ReadOnly => PRESENT | NX,
            Self::Data => PRESENT | WRITE | NX,
            Self::Device => PRESENT | WRITE | NX | CACHE_DISABLE | WRITE_THROUGH,
        }
    }
}

#[derive(Clone)]
#[repr(C, align(4096))]
struct Table([u64; 512]);

pub(crate) struct PageTables {
    frames: Vec<Table>,
    used: usize,
}

impl PageTables {
    pub(crate) fn new(count: usize) -> Result<Self, PrepareError> {
        let mut frames = Vec::new();
        frames
            .try_reserve_exact(count)
            .map_err(|_| PrepareError::Allocation)?;
        frames.resize(count, Table([0; 512]));
        let tables = Self { frames, used: 1 };
        if count == 0
            || tables.root() == 0
            || tables.root() + (count - 1) as u64 * PAGE_BYTES > ADDRESS
        {
            return Err(PrepareError::Address);
        }
        Ok(tables)
    }

    pub(crate) fn root(&self) -> u64 {
        self.frames.as_ptr() as u64
    }

    pub(crate) fn pages(&self) -> u64 {
        self.frames.len() as u64
    }

    fn child(&mut self, parent: usize, slot: usize) -> Result<usize, PrepareError> {
        let entry = self.frames[parent].0[slot];
        if entry != 0 {
            // Every parent entry was written here, into this same allocation.
            return Ok((((entry & ADDRESS) - self.root()) / PAGE_BYTES) as usize);
        }
        if self.used == self.frames.len() {
            return Err(PrepareError::TableCapacity);
        }
        let index = self.used;
        self.used += 1;
        let address = self.root() + index as u64 * PAGE_BYTES;
        self.frames[parent].0[slot] = address | PRESENT | WRITE;
        Ok(index)
    }

    /// Only canonical higher-half pages are valid in this preview. A second
    /// segment must never silently overwrite an earlier page's permissions.
    pub(crate) fn map(
        &mut self,
        virtual_page: u64,
        physical_page: u64,
        access: Access,
    ) -> Result<(), PrepareError> {
        if virtual_page < 0xffff_8000_0000_0000
            || !virtual_page.is_multiple_of(PAGE_BYTES)
            || physical_page == 0
            || physical_page & !ADDRESS != 0
        {
            return Err(PrepareError::Address);
        }
        let slot = |shift: u32| ((virtual_page >> shift) & 511) as usize;
        let mut table = 0;
        for shift in [39, 30, 21] {
            table = self.child(table, slot(shift))?;
        }
        let leaf = &mut self.frames[table].0[slot(12)];
        if *leaf != 0 {
            return Err(PrepareError::Overlap);
        }
        *leaf = physical_page | access.flags();
        Ok(())
    }

    pub(crate) fn map_range(
        &mut self,
        address: u64,
        physical: u64,
        bytes: u64,
        access: Access,
    ) -> Result<(), PrepareError> {
        if bytes == 0
            || address.checked_add(bytes - 1).is_none()
            || physical.checked_add(bytes - 1).is_none()
        {
            return Err(PrepareError::Address);
        }
        for page in 0..bytes.div_ceil(PAGE_BYTES) {
            let offset = page * PAGE_BYTES;
            self.map(address + offset, physical + offset, access)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ferrum_boot_protocol::KERNEL_BASE;

    #[test]
    fn crosses_a_leaf_table_boundary_without_exposing_user_pages() {
        let mut tables = PageTables::new(5).unwrap();
        tables
            .map_range(KERNEL_BASE + 0x1ff000, 0x8000, 8192, Access::Data)
            .unwrap();
        assert_eq!(tables.used, 5);
        assert_eq!(tables.frames[0].0[511], (tables.root() + 4096) | 3);
        assert_eq!(tables.frames[3].0[511], 0x8000 | PRESENT | WRITE | NX);
        assert_eq!(tables.frames[4].0[0], 0x9000 | PRESENT | WRITE | NX);
        assert_eq!(tables.frames[4].0[1], 0);
    }

    #[test]
    fn rejects_aliasing_permissions_and_exhaustion_without_growing_the_arena() {
        let mut tables = PageTables::new(4).unwrap();
        let root = tables.root();
        tables.map(KERNEL_BASE, 0x4000, Access::Code).unwrap();
        assert_eq!(
            tables.map(KERNEL_BASE, 0x4000, Access::Data),
            Err(PrepareError::Overlap)
        );
        assert_eq!(tables.frames[3].0[0], 0x4001);
        assert_eq!(
            tables.map(KERNEL_BASE + 0x200000, 0x5000, Access::ReadOnly),
            Err(PrepareError::TableCapacity)
        );
        assert_eq!(root, tables.root());
    }

    #[test]
    fn refuses_invalid_addresses_before_allocating_children() {
        let mut tables = PageTables::new(4).unwrap();
        for (va, pa) in [
            (0, 0x1000),
            (0x8000_0000_0000, 0x1000),
            (KERNEL_BASE + 1, 4096),
            (KERNEL_BASE, 1),
            (KERNEL_BASE, 1 << 52),
        ] {
            assert_eq!(tables.map(va, pa, Access::Code), Err(PrepareError::Address));
        }
        assert_eq!(
            tables.map_range(u64::MAX - 4095, 4096, 8192, Access::Data),
            Err(PrepareError::Address)
        );
        assert_eq!(tables.used, 1);
    }
}
