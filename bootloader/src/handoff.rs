//! Own the prospective kernel address space until the firmware regains control.
//! All buffers are allocated before taking the memory map. None may outlive
//! UEFI boot services in this version.

use crate::kernel::LoadedKernel;
use crate::memory::{self, MapError, Summary};
use crate::paging::{Access, PageTables};
use alloc::vec::Vec;
use elf::abi::{PF_W, PF_X};
use ferrum_boot_protocol::{
    BootInfo, Framebuffer, Region, INFO_BASE, KERNEL_BASE, MAGIC, MAP_BASE, PAGE_BYTES, PREVIEW,
    STACK_BYTES, STACK_TOP, VERSION,
};
use uefi::boot::{MemoryDescriptor, MemoryType};

const MAP_PAGES: usize = 8;
const REGIONS_PER_PAGE: usize = PAGE_BYTES as usize / size_of::<Region>();
const MAX_VIDEO_BYTES: u64 = 64 * 1024 * 1024;
const TABLE_SPAN: u64 = 512 * PAGE_BYTES;

/// Reason the preview cannot safely be exposed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PrepareError {
    /// Failed to reserve a loader-owned buffer.
    Allocation,
    /// Misaligned, noncanonical or overflowing address.
    Address,
    /// Two mappings request the same virtual page.
    Overlap,
    /// The page-table arena cannot describe the requested layout.
    TableCapacity,
    /// The firmware did not provide a suitable direct pixel buffer.
    Framebuffer,
    /// The firmware's memory descriptors are inconsistent.
    MemoryMap(MapError),
    /// The snapshot would not fit in the read-only map buffer.
    MapCapacity,
    /// The firmware did not reserve every live buffer as loader data.
    Ownership,
}

// The UEFI allocator uses AllocatePages for these aligned, whole-page layouts.
#[derive(Clone)]
#[repr(C, align(4096))]
struct StackPage([u8; 4096]);

#[derive(Clone)]
#[repr(C, align(4096))]
struct HeaderPage {
    info: BootInfo,
    reserved: [u8; 4096 - size_of::<BootInfo>()],
}

#[derive(Clone)]
#[repr(C, align(4096))]
struct RegionPage([Region; REGIONS_PER_PAGE]);

fn pages<T: Clone>(count: usize, initial: T) -> Result<Vec<T>, PrepareError> {
    let mut data = Vec::new();
    data.try_reserve_exact(count)
        .map_err(|_| PrepareError::Allocation)?;
    data.resize(count, initial);
    Ok(data)
}

/// All physical allocations referenced by the preview are kept alive together.
pub struct PreparedBoot {
    kernel: LoadedKernel,
    tables: PageTables,
    stack: Vec<StackPage>,
    header: Vec<HeaderPage>,
    regions: Vec<RegionPage>,
}

impl PreparedBoot {
    /// Allocate and populate the inactive mappings, with a guard below the stack.
    /// Returns an error on unsupported video, resource failure or page conflicts.
    pub fn new(kernel: LoadedKernel, framebuffer: Framebuffer) -> Result<Self, PrepareError> {
        if !framebuffer.is_valid() || framebuffer.bytes > MAX_VIDEO_BYTES {
            return Err(PrepareError::Framebuffer);
        }
        let image_bytes = kernel.image().len() as u64;
        // All windows share one upper 1 GiB directory. Two additional leaf
        // tables cover the stack and the combined header/descriptor window.
        let count =
            3 + 2 + image_bytes.div_ceil(TABLE_SPAN) + framebuffer.bytes.div_ceil(TABLE_SPAN);
        let mut tables = PageTables::new(count as usize)?;
        for segment in &kernel.loads {
            let access = match segment.p_flags & (PF_X | PF_W) {
                PF_X => Access::Code,
                PF_W => Access::Data,
                0 => Access::ReadOnly,
                _ => return Err(PrepareError::Overlap),
            };
            let offset = segment.p_vaddr & !(PAGE_BYTES - 1);
            let bytes = segment.p_vaddr - offset + segment.p_memsz;
            tables.map_range(KERNEL_BASE + offset, kernel.base() + offset, bytes, access)?;
        }

        let stack = pages((STACK_BYTES / PAGE_BYTES) as usize, StackPage([0; 4096]))?;
        let regions = pages(MAP_PAGES, RegionPage([Region::default(); REGIONS_PER_PAGE]))?;
        let info = BootInfo {
            magic: MAGIC,
            version: VERSION,
            header_bytes: size_of::<BootInfo>() as u64,
            state: PREVIEW,
            root: tables.root(),
            table_pages: tables.pages(),
            kernel_physical: kernel.base(),
            kernel_bytes: image_bytes,
            kernel_virtual: KERNEL_BASE,
            entry: kernel.entry(),
            stack_physical: stack.as_ptr() as u64,
            stack_bytes: STACK_BYTES,
            stack_top: STACK_TOP,
            map_physical: regions.as_ptr() as u64,
            map_virtual: MAP_BASE,
            region_count: 0,
            region_bytes: size_of::<Region>() as u64,
            framebuffer,
        };
        let header = pages(
            1,
            HeaderPage {
                info,
                reserved: [0; 4096 - size_of::<BootInfo>()],
            },
        )?;
        tables.map_range(
            STACK_TOP - STACK_BYTES,
            info.stack_physical,
            STACK_BYTES,
            Access::Data,
        )?;
        tables.map(INFO_BASE, header.as_ptr() as u64, Access::ReadOnly)?;
        tables.map_range(
            MAP_BASE,
            info.map_physical,
            MAP_PAGES as u64 * PAGE_BYTES,
            Access::ReadOnly,
        )?;
        tables.map_range(
            framebuffer.address,
            framebuffer.physical,
            framebuffer.bytes,
            Access::Device,
        )?;
        let plan = Self {
            kernel,
            tables,
            stack,
            header,
            regions,
        };
        if plan.allocations().iter().any(|&(start, bytes)| {
            start < framebuffer.physical + framebuffer.bytes && framebuffer.physical < start + bytes
        }) {
            return Err(PrepareError::Overlap);
        }
        Ok(plan)
    }

    /// Copy the sorted UEFI snapshot without allocating. Reject invalid ranges,
    /// truncated maps and unreserved loader memory. The count is published last.
    pub fn snapshot<'a>(
        &mut self,
        entries: impl Iterator<Item = &'a MemoryDescriptor> + Clone,
    ) -> Result<Summary, PrepareError> {
        let summary = memory::summarize(entries.clone()).map_err(PrepareError::MemoryMap)?;
        if summary.regions > self.regions.len() * self.regions[0].0.len() {
            return Err(PrepareError::MapCapacity);
        }
        for (start, bytes) in self.allocations() {
            if !entries.clone().any(|d| {
                d.ty == MemoryType::LOADER_DATA
                    && d.phys_start <= start
                    && start + bytes <= d.phys_start + d.page_count * PAGE_BYTES
            }) {
                return Err(PrepareError::Ownership);
            }
        }
        let mut slots = self.regions.iter_mut().flat_map(|page| &mut page.0);
        for (d, slot) in entries.zip(slots.by_ref()) {
            *slot = Region {
                start: d.phys_start,
                pages: d.page_count,
                kind: u64::from(d.ty.0),
                attributes: d.att.bits(),
            };
        }
        // Clear the unused tail if a later snapshot contains fewer records.
        slots.for_each(|slot| *slot = Region::default());
        self.header[0].info.region_count = summary.regions as u64;
        Ok(summary)
    }

    fn allocations(&self) -> [(u64, u64); 5] {
        [
            (self.kernel.base(), self.kernel.image().len() as u64),
            (self.tables.root(), self.tables.pages() * PAGE_BYTES),
            (self.stack.as_ptr() as u64, STACK_BYTES),
            (self.header_address(), PAGE_BYTES),
            (self.regions.as_ptr() as u64, MAP_PAGES as u64 * PAGE_BYTES),
        ]
    }

    /// Physical address of the page containing the preview header.
    pub fn header_address(&self) -> u64 {
        self.header.as_ptr() as u64
    }

    /// Read-only header. The region count is zero until a snapshot succeeds.
    pub fn info(&self) -> &BootInfo {
        &self.header[0].info
    }

    /// Resident, relocated kernel retained for this preview.
    pub fn kernel(&self) -> &LoadedKernel {
        &self.kernel
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kernel::tests::fixture;
    use ferrum_boot_protocol::{BGR, FRAMEBUFFER_BASE};

    fn display() -> Framebuffer {
        Framebuffer {
            physical: 0x8000_0000,
            address: FRAMEBUFFER_BASE,
            bytes: 1280 * 800 * 4,
            width: 1280,
            height: 800,
            stride: 1280,
            format: BGR,
        }
    }

    fn preview() -> PreparedBoot {
        PreparedBoot::new(LoadedKernel::load(&fixture()).unwrap(), display()).unwrap()
    }

    #[test]
    fn preview_reserves_all_live_ranges_and_rejects_reclaimable_stack() {
        let mut plan = preview();
        let mut descriptors = plan.allocations().map(|(addr, len)| MemoryDescriptor {
            phys_start: addr,
            page_count: len / PAGE_BYTES,
            ty: MemoryType::LOADER_DATA,
            ..Default::default()
        });
        descriptors.sort_by_key(|d| d.phys_start);
        let index = descriptors
            .iter()
            .position(|d| d.phys_start == plan.info().stack_physical)
            .unwrap();
        descriptors[index].ty = MemoryType::CONVENTIONAL;
        assert_eq!(
            plan.snapshot(descriptors.iter()),
            Err(PrepareError::Ownership)
        );
        assert_eq!(plan.info().region_count, 0);
        descriptors[index].ty = MemoryType::LOADER_DATA;
        plan.snapshot(descriptors.iter()).unwrap();
        assert!(plan.info().is_preview());
        assert_eq!(plan.info().region_count, 5);
        assert_eq!(plan.header_address() % PAGE_BYTES, 0);
        let mut invalid = *plan.info();
        invalid.version += 1;
        assert!(!invalid.is_preview());
        let mut invalid = *plan.info();
        invalid.state = 0;
        assert!(!invalid.is_preview());
    }

    #[test]
    fn too_many_descriptors_cannot_silently_truncate_the_map() {
        let mut plan = preview();
        let descriptors: Vec<_> = (0..=MAP_PAGES * REGIONS_PER_PAGE)
            .map(|i| MemoryDescriptor {
                phys_start: (i as u64) * PAGE_BYTES,
                page_count: 1,
                ..Default::default()
            })
            .collect();
        assert_eq!(
            plan.snapshot(descriptors.iter()),
            Err(PrepareError::MapCapacity)
        );
        assert_eq!(plan.info().region_count, 0);
    }

    #[test]
    fn framebuffer_must_not_alias_the_loaded_kernel() {
        let kernel = LoadedKernel::load(&fixture()).unwrap();
        let fb = Framebuffer {
            physical: kernel.base(),
            ..display()
        };
        assert!(matches!(
            PreparedBoot::new(kernel, fb),
            Err(PrepareError::Overlap)
        ));
    }
}
