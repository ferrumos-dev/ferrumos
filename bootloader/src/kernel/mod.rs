//! Load the static, position-independent ELF64 produced by the FerrumOS build.
//!
//! Only the program headers describe the runtime image. All writes target an
//! owned byte slice. No address supplied by the file is used as a pointer.

mod relocations;
#[cfg(test)]
pub(crate) mod tests;

use alloc::vec::Vec;
use elf::abi;
use elf::endian::LittleEndian;
use elf::file::Class;
use elf::segment::ProgramHeader;
use elf::ElfBytes;
use ferrum_boot_protocol::KERNEL_BASE;
use uefi::boot::PAGE_SIZE;

/// Maximum on-disk kernel size in bytes, checked before reading the file.
pub const MAX_FILE_BYTES: usize = 16 * 1024 * 1024;
/// Maximum resident image size including gaps and zero-filled data, in bytes.
pub const MAX_IMAGE_BYTES: usize = 32 * 1024 * 1024;
const MAX_HEADERS: usize = 64;

/// An unsupported kernel or a resource failure. No partial image is returned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadError {
    /// Malformed ELF header or program header table.
    Header,
    /// Unsupported architecture, executable type or runtime requirement.
    Unsupported,
    /// File size, image span or table count exceeds the loader's budget.
    Limit,
    /// Invalid file range, placement, permissions or alignment.
    Segment,
    /// The entry point is outside executable file-backed bytes.
    Entry,
    /// The dynamic table is missing, inconsistent or unsupported.
    Dynamic,
    /// A relocation has an unsupported operation, target or addend.
    Relocation,
    /// The allocator could not reserve a buffer.
    Allocation,
}

/// Owns the resident kernel until it is dropped, while boot services are active.
/// Moving this value keeps the allocation and relocated addresses stable.
pub struct LoadedKernel {
    storage: Vec<u8>,
    offset: usize,
    size: usize,
    entry_offset: u64,
    pub(crate) loads: Vec<ProgramHeader>,
    relocations: usize,
}

impl LoadedKernel {
    /// Copy loadable segments, zero gaps and BSS, and apply relative relocations.
    ///
    /// Returns [`LoadError`] for invalid input, unsupported PIE layouts or
    /// failed allocations. This prepares data only and never calls the entry.
    pub fn load(file: &[u8]) -> Result<Self, LoadError> {
        if file.len() > MAX_FILE_BYTES {
            return Err(LoadError::Limit);
        }
        let elf = ElfBytes::<LittleEndian>::minimal_parse(file).map_err(|_| LoadError::Header)?;
        let header = elf.ehdr;
        if header.class != Class::ELF64
            || header.e_machine != abi::EM_X86_64
            || header.e_type != abi::ET_DYN
            || header.version != 1
            || header.e_ehsize != 64
            || header.e_phentsize != 56
        {
            return Err(LoadError::Unsupported);
        }
        let headers = elf.segments().ok_or(LoadError::Header)?;
        if headers.len() > MAX_HEADERS {
            return Err(LoadError::Limit);
        }
        let mut loads = Vec::new();
        loads
            .try_reserve_exact(headers.len())
            .map_err(|_| LoadError::Allocation)?;
        let mut dynamic = None;
        let mut end = 0;
        let mut executable_entry = false;
        for index in 0..headers.len() {
            let ph = headers.get(index).map_err(|_| LoadError::Header)?;
            match ph.p_type {
                abi::PT_INTERP | abi::PT_TLS => return Err(LoadError::Unsupported),
                abi::PT_DYNAMIC => {
                    if dynamic.replace(ph).is_some() {
                        return Err(LoadError::Dynamic);
                    }
                }
                abi::PT_LOAD => {
                    end = validate_segment(&ph, end, file.len())?;
                    if ph.p_flags & abi::PF_X != 0
                        && (ph.p_vaddr..ph.p_vaddr + ph.p_filesz).contains(&header.e_entry)
                    {
                        executable_entry = true;
                    }
                    loads.push(ph);
                }
                _ => {}
            }
        }
        if !executable_entry {
            return Err(LoadError::Entry);
        }
        let dynamic = dynamic.ok_or(LoadError::Dynamic)?;

        // Retain the original allocation for deallocation. An extra page minus
        // one byte guarantees room for a page-aligned interior slice.
        let size = (end as usize).next_multiple_of(PAGE_SIZE);
        let capacity = size + PAGE_SIZE - 1;
        let mut storage = Vec::new();
        storage
            .try_reserve_exact(capacity)
            .map_err(|_| LoadError::Allocation)?;
        storage.resize(capacity, 0u8);
        let offset = storage.as_ptr().align_offset(PAGE_SIZE);
        let image = &mut storage[offset..offset + size];
        for ph in &loads {
            let data = elf.segment_data(ph).map_err(|_| LoadError::Segment)?;
            let start = ph.p_vaddr as usize;
            image[start..start + data.len()].copy_from_slice(data);
        }
        let relocations = relocations::apply(file, &dynamic, &loads, image, KERNEL_BASE)?;
        Ok(Self {
            storage,
            offset,
            size,
            entry_offset: header.e_entry,
            loads,
            relocations,
        })
    }

    /// Page-aligned, relocated image, including zero-filled tails and holes.
    pub fn image(&self) -> &[u8] {
        &self.storage[self.offset..self.offset + self.size]
    }

    /// Physical placement under the firmware's identity mapping.
    pub fn base(&self) -> u64 {
        self.image().as_ptr() as u64
    }

    /// Virtual entry in the prepared kernel address space.
    pub fn entry(&self) -> u64 {
        KERNEL_BASE + self.entry_offset
    }

    /// Number of loaded PT_LOAD segments.
    pub fn segments(&self) -> usize {
        self.loads.len()
    }

    /// Number of applied R_X86_64_RELATIVE relocations.
    pub fn relocations(&self) -> usize {
        self.relocations
    }
}

fn validate_segment(
    ph: &ProgramHeader,
    previous_end: u64,
    file_len: usize,
) -> Result<u64, LoadError> {
    let end = ph
        .p_vaddr
        .checked_add(ph.p_memsz)
        .ok_or(LoadError::Segment)?;
    if end > MAX_IMAGE_BYTES as u64 {
        return Err(LoadError::Limit);
    }
    let align = ph.p_align.max(1);
    if ph.p_memsz == 0
        || ph.p_filesz > ph.p_memsz
        || ph
            .p_offset
            .checked_add(ph.p_filesz)
            .is_none_or(|n| n > file_len as u64)
        || ph.p_vaddr < previous_end
        || (previous_end == 0 && ph.p_vaddr != 0)
        || !align.is_power_of_two()
        || align > PAGE_SIZE as u64
        || ph.p_vaddr % align != ph.p_offset % align
        || (ph.p_flags & abi::PF_W != 0 && ph.p_flags & abi::PF_X != 0)
    {
        return Err(LoadError::Segment);
    }
    Ok(end)
}
