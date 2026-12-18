"""Read the FerrumBoot preview from physical guest RAM and walk its inactive tables."""

from pathlib import Path
import re
import struct

from boot import BootError, Qmp

PAGE = 4096
KERNEL_BASE = 0xFFFFFFFF80000000
STACK_TOP = 0xFFFFFFFF90000000
STACK_BYTES = 128 * 1024
INFO_BASE = 0xFFFFFFFFA0000000
VIDEO_BASE = 0xFFFFFFFFB0000000
MAP_PAGES = 8
NX = 1 << 63
ADDRESS = 0x000FFFFFFFFFF000
HEADER = struct.Struct("<8s23Q")
REGION = struct.Struct("<4Q")
ARTIFACTS = ("header.bin", "map.bin", "stack.bin", "tables.bin")


def descriptors(log: str) -> list[tuple[int, int, int, int]]:
    """Parse the numeric fields also carried by the boot protocol."""
    records = re.findall(
        r"^FERRUMBOOT_REGION start=(0x[0-9a-f]+) pages=(\d+) kind=(\d+) attrs=(0x[0-9a-f]+) type=.+$",
        log, re.M,
    )
    return [(int(start, 16), int(pages), int(kind), int(attrs, 16))
            for start, pages, kind, attrs in records]


def check_reserved(log: str, physical: int, size: int) -> None:
    """Only dump ranges entirely contained in EfiLoaderData."""
    if not physical or physical % PAGE or size <= 0 or not any(
        kind == 2 and start <= physical and physical + size <= start + pages * PAGE
        for start, pages, kind, _ in descriptors(log)
    ):
        raise BootError("range is outside UEFI loader data")


def walk_tables(data: bytes, root: int) -> dict[int, int]:
    """Collect every leaf and permission bit, rejecting cycles and extra mappings."""
    seen = set()
    leaves = {}

    def visit(physical: int, shift: int, prefix: int) -> None:
        offset = physical - root
        if offset < 0 or offset % PAGE or offset + PAGE > len(data) or offset in seen:
            raise BootError("invalid, shared or cyclic page table")
        seen.add(offset)
        for index, entry in enumerate(struct.unpack_from("<512Q", data, offset)):
            if not entry:
                continue
            virtual = prefix | (index << shift)
            if shift == 12:
                if virtual & (1 << 47):
                    virtual |= 0xFFFF000000000000
                leaves[virtual] = entry
            else:
                if entry & ~ADDRESS != 3:
                    raise BootError("unexpected upper-level page-table flags")
                visit(entry & ADDRESS, shift - 9, virtual)

    visit(root, 39, 0)
    for offset in range(0, len(data), PAGE):
        if offset not in seen and any(data[offset:offset + PAGE]):
            raise BootError("unreachable nonempty page table")
    return leaves


def expected_pages(elf: bytes, image: int, stack: int, header: int, regions: int,
                   video: int, video_bytes: int) -> dict[int, int]:
    """Independently derive the complete allowlist from the kernel ELF and ABI."""
    pages = {}

    def add(va: int, pa: int, size: int, flags: int) -> None:
        for offset in range(0, size, PAGE):
            if va + offset in pages:
                raise BootError("overlapping virtual pages")
            pages[va + offset] = (pa + offset) | flags

    phoff = struct.unpack_from("<Q", elf, 32)[0]
    stride, count = struct.unpack_from("<HH", elf, 54)
    for index in range(count):
        kind, flags, _, va, _, _, memsz, _ = struct.unpack_from("<II6Q", elf, phoff + stride * index)
        if kind != 1:
            continue
        if flags & 3 == 3:
            raise BootError("writable and executable kernel page")
        start = va // PAGE * PAGE
        attributes = 1 | (flags & 2) | (0 if flags & 1 else NX)
        add(KERNEL_BASE + start, image + start, memsz + va - start, attributes)
    add(STACK_TOP - STACK_BYTES, stack, STACK_BYTES, NX | 3)
    add(INFO_BASE, header, PAGE, NX | 1)
    add(INFO_BASE + PAGE, regions, MAP_PAGES * PAGE, NX | 1)
    add(VIDEO_BASE, video, video_bytes, NX | 0x1B)
    return pages


def verify_preview(qmp: Qmp, log: str, directory: Path, elf: bytes, report: dict) -> dict:
    """Cross-check ABI v1, all live allocations and all four paging levels."""
    match = re.search(
        r"^FERRUMBOOT_PREVIEW header=(0x[0-9a-f]+) root=(0x[0-9a-f]+) tables=(\d+) "
        r"stack=(0x[0-9a-f]+) framebuffer=(0x[0-9a-f]+)$", log, re.M,
    )
    if not match:
        raise BootError("missing boot preview")
    header, root, count, stack, video = (int(s, 0) for s in match.groups())
    kernel = report["kernel"]
    image = int(kernel["base"], 16)
    allocations = [(image, image + kernel["bytes"])]

    def read(name: str, physical: int, size: int) -> bytes:
        check_reserved(log, physical, size)
        end = physical + size
        if any(physical < b and a < end for a, b in allocations):
            raise BootError("overlapping boot allocations")
        allocations.append((physical, end))
        path = directory / name
        qmp.execute("pmemsave", {"val": physical, "size": size, "filename": path.as_posix()})
        raw = path.read_bytes()
        if len(raw) != size:
            raise BootError(f"incomplete {name} dump")
        return raw

    raw = read("header.bin", header, PAGE)
    fields = HEADER.unpack_from(raw)
    if fields[:4] != (b"FERRUM01", 1, HEADER.size, 1) or any(raw[HEADER.size:]):
        raise BootError("invalid boot header version, state or reserved bytes")
    if not 1 <= count <= 64 or fields[4:13] != (
        root, count, image, kernel["bytes"], KERNEL_BASE, int(kernel["entry"], 16),
        stack, STACK_BYTES, STACK_TOP,
    ):
        raise BootError("boot header does not match the kernel, stack or tables")
    regions, map_va, length, stride = fields[13:17]
    if (map_va, length, stride) != (INFO_BASE + PAGE, report["regions"], REGION.size):
        raise BootError("invalid memory map layout")
    width, height = report["framebuffer"]
    fmt = {"RGB": 1, "BGR": 2}.get(report["pixel_format"])
    video_bytes = fields[19]
    if fields[17:] != (video, VIDEO_BASE, video_bytes, width, height, report["stride"], fmt) or not (
        video and video % PAGE == 0 and report["stride"] * height * 4 <= video_bytes <= 64 * 1024**2
    ):
        raise BootError("framebuffer descriptor disagrees with GOP")
    records = b"".join(REGION.pack(*row) for row in descriptors(log))
    if read("map.bin", regions, MAP_PAGES * PAGE) != records.ljust(MAP_PAGES * PAGE, b"\0"):
        raise BootError("memory map differs from firmware diagnostics")
    if any(read("stack.bin", stack, STACK_BYTES)):
        raise BootError("kernel stack is not zeroed")
    tables = read("tables.bin", root, count * PAGE)
    if any(video < b and a < video + video_bytes for a, b in allocations):
        raise BootError("video memory overlaps loader data")
    actual = walk_tables(tables, root)
    if STACK_TOP - STACK_BYTES - PAGE in actual:
        raise BootError("stack guard is mapped")
    if actual != expected_pages(elf, image, stack, header, regions, video, video_bytes):
        raise BootError("unexpected page mapping or access permissions")
    return {"version": 1, "state": "preview", "root": hex(root), "table_pages": count,
            "mapped_pages": len(actual), "stack_bytes": STACK_BYTES, "guard_unmapped": True,
            "header": hex(header), "framebuffer_physical": hex(video)}
