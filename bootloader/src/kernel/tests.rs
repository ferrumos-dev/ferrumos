//! Minimal sectionless PIE with distinct file and virtual addresses for data.

use super::*;
use alloc::vec;

const TEXT: usize = 64;
const DATA: usize = TEXT + 56;
const DYNAMIC: usize = DATA + 56;
const TAGS: usize = 0x200;
const RELA: usize = 0x260;

fn put(file: &mut [u8], offset: usize, value: u64) {
    file[offset..offset + 8].copy_from_slice(&value.to_le_bytes());
}

pub(crate) fn fixture() -> Vec<u8> {
    let mut file = vec![0; 0x2c0];
    file[..7].copy_from_slice(b"\x7fELF\x02\x01\x01");
    file[16..18].copy_from_slice(&abi::ET_DYN.to_le_bytes());
    file[18..20].copy_from_slice(&abi::EM_X86_64.to_le_bytes());
    file[20] = 1;
    put(&mut file, 24, 0x100);
    put(&mut file, 32, TEXT as u64);
    file[52] = 64;
    file[54] = 56;
    file[56] = 3;
    for (at, kind, flags, offset, address, bytes, memory, alignment) in [
        (
            TEXT,
            abi::PT_LOAD,
            abi::PF_R | abi::PF_X,
            0,
            0,
            0x200,
            0x200,
            0x1000,
        ),
        (
            DATA,
            abi::PT_LOAD,
            abi::PF_R | abi::PF_W,
            0x200,
            0x1000,
            0xc0,
            0x300,
            0x100,
        ),
        (
            DYNAMIC,
            abi::PT_DYNAMIC,
            abi::PF_R | abi::PF_W,
            0x200,
            0x1000,
            64,
            64,
            8,
        ),
    ] {
        file[at..at + 4].copy_from_slice(&kind.to_le_bytes());
        file[at + 4..at + 8].copy_from_slice(&flags.to_le_bytes());
        put(&mut file, at + 8, offset);
        put(&mut file, at + 16, address);
        put(&mut file, at + 32, bytes);
        put(&mut file, at + 40, memory);
        put(&mut file, at + 48, alignment);
    }
    file[0x100] = 0xc3;
    for (index, (tag, value)) in [
        (abi::DT_RELA, 0x1060),
        (abi::DT_RELASZ, 24),
        (abi::DT_RELAENT, 24),
    ]
    .into_iter()
    .enumerate()
    {
        put(&mut file, TAGS + index * 16, tag as u64);
        put(&mut file, TAGS + index * 16 + 8, value);
    }
    put(&mut file, RELA, 0x10a0);
    put(&mut file, RELA + 8, u64::from(abi::R_X86_64_RELATIVE));
    put(&mut file, RELA + 16, 0x100);
    file[0x2bf] = 0x5a;
    file
}

#[test]
fn loads_the_same_pie_at_two_bases_and_zeroes_gaps_bss_and_padding() {
    let file = fixture();
    let first = LoadedKernel::load(&file).unwrap();
    let second = LoadedKernel::load(&file).unwrap();
    assert_ne!(first.base(), second.base());
    assert_eq!(first.image(), second.image());
    for kernel in [first, second] {
        let image = kernel.image();
        assert_eq!(kernel.base() % 4096, 0);
        assert_eq!(kernel.entry(), KERNEL_BASE + 0x100);
        assert_eq!((kernel.segments(), kernel.relocations()), (2, 1));
        assert_eq!(image.len(), 8192);
        assert_eq!(&image[..0x200], &file[..0x200]);
        assert!(image[0x200..0x1000].iter().all(|&b| b == 0));
        assert_eq!(&image[0x10a0..0x10a8], &kernel.entry().to_le_bytes());
        assert_eq!(image[0x10bf], 0x5a);
        assert!(image[0x10c0..].iter().all(|&b| b == 0));
    }
}

#[test]
fn rejects_every_truncated_prefix() {
    let file = fixture();
    for n in 0..file.len() {
        assert!(
            LoadedKernel::load(&file[..n]).is_err(),
            "accepted {n} bytes"
        );
    }
}

#[test]
fn rejects_bad_magic_class_endian_machine_type_or_interpreter() {
    for (at, byte) in [(0, 0), (4, 1), (5, 2), (18, 3), (16, 2), (DATA, 3)] {
        let mut file = fixture();
        file[at] = byte;
        assert!(
            LoadedKernel::load(&file).is_err(),
            "accepted change at {at}"
        );
    }
}

fn reject(at: usize, value: u64, expected: LoadError) {
    let mut file = fixture();
    put(&mut file, at, value);
    assert_eq!(
        LoadedKernel::load(&file).err(),
        Some(expected),
        "at {at:#x}"
    );
}

#[test]
fn checks_file_and_memory_bounds_overlap_alignment_and_image_budget() {
    for (at, value) in [
        (DATA + 8, u64::MAX),
        (DATA + 16, u64::MAX),
        (DATA + 16, 0x100),
        (DATA + 16, 0x1001),
        (DATA + 48, 3),
        (DATA + 40, 1),
    ] {
        reject(at, value, LoadError::Segment);
    }
    reject(DATA + 40, MAX_IMAGE_BYTES as u64, LoadError::Limit);
    let mut file = fixture();
    file[TEXT + 4] |= abi::PF_W as u8;
    assert_eq!(LoadedKernel::load(&file).err(), Some(LoadError::Segment));
}

#[test]
fn entry_must_point_to_executable_file_bytes() {
    for entry in [0x200, 0x1000, 0x1100, u64::MAX] {
        reject(24, entry, LoadError::Entry);
    }
}

#[test]
fn checks_dynamic_range_terminator_dependencies_and_rela_shape() {
    for (at, value) in [
        (DYNAMIC + 8, 0),
        (DYNAMIC + 16, u64::MAX),
        (TAGS, abi::DT_NEEDED as u64),
        (TAGS + 8, 0x10c0),
        (TAGS + 24, 25),
        (TAGS + 40, 8),
        (TAGS + 48, abi::DT_DEBUG as u64),
    ] {
        reject(at, value, LoadError::Dynamic);
    }
}

#[test]
fn rejects_non_relative_symbols_text_writes_and_invalid_pointers() {
    for (at, value) in [
        (RELA, 0x100),
        (RELA, 0x12fc),
        (RELA, u64::MAX),
        (RELA + 8, 1),
        (RELA + 8, (1 << 32) | 8),
        (RELA + 16, 0x600),
        (RELA + 16, u64::MAX),
    ] {
        reject(at, value, LoadError::Relocation);
    }
}
