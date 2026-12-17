//! Read the kernel from the same filesystem that supplied BOOTX64.EFI.

use alloc::vec::Vec;
use ferrum_bootloader::kernel::MAX_FILE_BYTES;
use uefi::boot;
use uefi::proto::media::file::{File, FileAttribute, FileMode, RegularFile};
use uefi::{cstr16, Result, Status};

pub(super) fn read_kernel() -> Result<Vec<u8>> {
    let mut fs = boot::get_image_file_system(boot::image_handle())?;
    let mut root = fs.open_volume()?;
    let mut file = root
        .open(
            cstr16!(r"\KERNEL.ELF"),
            FileMode::Read,
            FileAttribute::empty(),
        )?
        .into_regular_file()
        .ok_or(Status::UNSUPPORTED)?;
    file.set_position(RegularFile::END_OF_FILE)?;
    let length = file.get_position()?;
    if length == 0 || length > MAX_FILE_BYTES as u64 {
        return Err(Status::BAD_BUFFER_SIZE.into());
    }
    file.set_position(0)?;
    let mut data = Vec::new();
    data.try_reserve_exact(length as usize)
        .map_err(|_| Status::OUT_OF_RESOURCES)?;
    data.resize(length as usize, 0);
    let mut filled = 0;
    while filled < data.len() {
        let read = file.read(&mut data[filled..])?;
        if read == 0 {
            return Err(Status::END_OF_FILE.into());
        }
        filled += read;
    }
    Ok(data)
}
