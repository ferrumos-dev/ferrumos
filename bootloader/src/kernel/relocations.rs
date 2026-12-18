//! Resolve the static PIE's DT_RELA table using file-backed virtual ranges.

use super::LoadError;
use elf::abi;
use elf::dynamic::DynamicTable;
use elf::endian::LittleEndian;
use elf::file::Class;
use elf::relocation::RelaIterator;
use elf::segment::ProgramHeader;

const DYNAMIC_SIZE: u64 = 16;
const RELA_SIZE: u64 = 24;
const MAX_RELOCATIONS: u64 = 65_536;

/// Convert a virtual range to a file offset only if one previously validated
/// PT_LOAD supplies every byte. p_offset and p_vaddr generally differ.
fn file_offset(loads: &[ProgramHeader], address: u64, size: u64) -> Result<usize, LoadError> {
    let end = address.checked_add(size).ok_or(LoadError::Dynamic)?;
    let ph = loads
        .iter()
        .find(|ph| ph.p_vaddr <= address && end <= ph.p_vaddr + ph.p_filesz)
        .ok_or(LoadError::Dynamic)?;
    Ok((ph.p_offset + (address - ph.p_vaddr)) as usize)
}

fn table<'a>(
    file: &'a [u8],
    dynamic: &ProgramHeader,
    loads: &[ProgramHeader],
) -> Result<&'a [u8], LoadError> {
    let size = dynamic.p_filesz;
    let offset = file_offset(loads, dynamic.p_vaddr, size)?;
    if size == 0
        || size > DYNAMIC_SIZE * 256
        || !size.is_multiple_of(DYNAMIC_SIZE)
        || size > dynamic.p_memsz
        || offset as u64 != dynamic.p_offset
    {
        return Err(LoadError::Dynamic);
    }
    let entries = DynamicTable::new(
        LittleEndian,
        Class::ELF64,
        &file[offset..offset + size as usize],
    );
    let (mut address, mut length, mut stride, mut count) = (None, None, None, None);
    let mut terminated = false;
    for item in entries.iter() {
        let value = item.d_val();
        match item.d_tag {
            abi::DT_NULL => {
                terminated = true;
                break;
            }
            abi::DT_RELA if address.is_none() => address = Some(value),
            abi::DT_RELASZ if length.is_none() => length = Some(value),
            abi::DT_RELAENT if stride.is_none() => stride = Some(value),
            abi::DT_RELACOUNT if count.is_none() => count = Some(value),
            abi::DT_FLAGS if value & !(abi::DF_BIND_NOW as u64) == 0 => {}
            abi::DT_FLAGS_1 if value & !((abi::DF_1_PIE | abi::DF_1_NOW) as u64) == 0 => {}
            abi::DT_DEBUG
            | abi::DT_SYMTAB
            | abi::DT_SYMENT
            | abi::DT_STRTAB
            | abi::DT_STRSZ
            | abi::DT_GNU_HASH
            | abi::DT_HASH => {}
            // In particular, reject dependencies, text relocations, REL, RELR
            // and PLT tables instead of silently skipping work at load time.
            _ => return Err(LoadError::Dynamic),
        }
    }
    if !terminated {
        return Err(LoadError::Dynamic);
    }
    match (address, length, stride) {
        (None, None, None) if count.is_none() => Ok(&[]),
        (Some(address), Some(len), Some(RELA_SIZE))
            if len.is_multiple_of(RELA_SIZE)
                && len / RELA_SIZE <= MAX_RELOCATIONS
                && count.unwrap_or(0) <= len / RELA_SIZE =>
        {
            let start = file_offset(loads, address, len)?;
            Ok(&file[start..start + len as usize])
        }
        _ => Err(LoadError::Dynamic),
    }
}

pub(super) fn apply(
    file: &[u8],
    dynamic: &ProgramHeader,
    loads: &[ProgramHeader],
    image: &mut [u8],
    virtual_base: u64,
) -> Result<usize, LoadError> {
    // Keep metadata in the original file, separate from relocation writes.
    let bytes = table(file, dynamic, loads)?;
    let mut previous_end = 0;
    let mut applied = 0;
    for rela in RelaIterator::new(LittleEndian, Class::ELF64, bytes) {
        let start = rela.r_offset;
        let end = start.checked_add(8).ok_or(LoadError::Relocation)?;
        let addend = u64::try_from(rela.r_addend).map_err(|_| LoadError::Relocation)?;
        if rela.r_type != abi::R_X86_64_RELATIVE
            || rela.r_sym != 0
            || start < previous_end
            || !loads.iter().any(|ph| {
                ph.p_flags & abi::PF_W != 0 && start >= ph.p_vaddr && end <= ph.p_vaddr + ph.p_memsz
            })
            || !loads
                .iter()
                .any(|ph| (ph.p_vaddr..ph.p_vaddr + ph.p_memsz).contains(&addend))
        {
            return Err(LoadError::Relocation);
        }
        let value = virtual_base
            .checked_add(addend)
            .ok_or(LoadError::Relocation)?;
        image[start as usize..end as usize].copy_from_slice(&value.to_le_bytes());
        previous_end = end;
        applied += 1;
    }
    if applied != bytes.len() / RELA_SIZE as usize {
        return Err(LoadError::Relocation);
    }
    Ok(applied)
}
