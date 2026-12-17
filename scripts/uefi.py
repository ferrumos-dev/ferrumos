#!/usr/bin/env python3
"""Build, run or test FerrumBoot with QEMU and OVMF (Python 3.11+)."""

from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import socket
import struct
import subprocess
import sys
import tempfile
import time

import boot
from boot import BootError

SOURCE = boot.ROOT / "bootloader"
TARGET = "x86_64-unknown-uefi"
OUTPUT = boot.ROOT / "target" / "uefi"
APPLICATION = OUTPUT / "esp" / "EFI" / "BOOT" / "BOOTX64.EFI"
KERNEL = OUTPUT / "esp" / "KERNEL.ELF"
RESULTS = OUTPUT / "results"


def build() -> None:
    """Publish the EFI entry point last so a failed build cannot boot an old pair."""
    APPLICATION.parent.mkdir(parents=True, exist_ok=True)
    APPLICATION.unlink(missing_ok=True)
    KERNEL.unlink(missing_ok=True)
    environment = boot.build_environment()
    subprocess.run(boot.kernel_build_command(), cwd=boot.ROOT, env=environment, check=True)
    command = [
        "cargo", f"+{boot.toolchain(SOURCE)}", "build", "--locked", "--release",
        "--target", TARGET, "--bin", "ferrum-bootloader", "--features", "firmware",
        "--target-dir", str(SOURCE / "target"),
    ]
    subprocess.run(command, cwd=SOURCE, env=environment, check=True)
    binary = SOURCE / "target" / TARGET / "release" / "ferrum-bootloader.efi"
    if not binary.stat().st_size or not boot.KERNEL.stat().st_size:
        raise BootError("Cargo produced an empty EFI executable or kernel")
    with tempfile.TemporaryDirectory(dir=OUTPUT) as tmp:
        staged = Path(tmp) / "BOOTX64.EFI"
        staged_kernel = Path(tmp) / "KERNEL.ELF"
        shutil.copyfile(binary, staged)
        shutil.copyfile(boot.KERNEL, staged_kernel)
        staged_kernel.replace(KERNEL)
        staged.replace(APPLICATION)
    print(f"UEFI application: {APPLICATION}", flush=True)
    print(f"Kernel: {KERNEL}", flush=True)


def firmware(qemu: str) -> tuple[Path, Path]:
    """Keep each OVMF code image paired with its matching NVRAM template."""
    code, variables = os.environ.get("OVMF_CODE"), os.environ.get("OVMF_VARS")
    if code or variables:
        if not code or not variables or not Path(code).is_file() or not Path(variables).is_file():
            raise BootError("set both OVMF_CODE and OVMF_VARS to existing firmware files")
        if Path(code).samefile(variables):
            raise BootError("OVMF_CODE and OVMF_VARS must be different files")
        return Path(code).resolve(), Path(variables).resolve()
    share = Path(qemu).resolve().parent / "share"
    ovmf = Path("/usr/share/OVMF")
    pairs = [
        (share / "edk2-x86_64-code.fd", share / "edk2-i386-vars.fd"),
        (ovmf / "OVMF_CODE_4M.fd", ovmf / "OVMF_VARS_4M.fd"),
        (ovmf / "OVMF_CODE.fd", ovmf / "OVMF_VARS.fd"),
    ]
    for pair in pairs:
        if all(path.is_file() for path in pair):
            return pair
    raise BootError("OVMF not found. Install ovmf or set OVMF_CODE and OVMF_VARS")


def qemu_command(executable: str, temporary: Path, serial: Path, memory_mib: int) -> list[str]:
    code, template = firmware(executable)
    variables = temporary / "vars.fd"
    shutil.copyfile(template, variables)
    # Run in OUTPUT so the virtual FAT drive also works with Windows drive letters.
    return [
        str(Path(executable).resolve()), "-machine", "q35", "-accel", "tcg", "-m", f"{memory_mib}M", "-smp", "1",
        "-drive", f"if=pflash,unit=0,format=raw,readonly=on,file={code.as_posix().replace(',', ',,')}",
        "-drive", f"if=pflash,unit=1,format=raw,file={variables.as_posix().replace(',', ',,')}",
        "-drive", "if=none,id=esp,format=raw,readonly=on,file=fat:ro:esp",
        "-device", "virtio-blk-pci,drive=esp",
        "-vga", "std", "-nic", "none", "-serial", f"file:{serial.as_posix()}",
        "-monitor", "none", "-no-reboot",
    ]


def verify_diagnostics(log: str, screenshot: Path, memory_mib: int) -> dict:
    """Cross-check GOP against visible pixels and totals against individual ranges."""
    if "FERRUMBOOT_START version=" not in log or "FERRUMBOOT_RETURN" in log:
        raise BootError("unexpected UEFI application state before Esc")
    gop = re.search(r"^FERRUMBOOT_GOP width=(\d+) height=(\d+) stride=(\d+) format=(\w+)$", log, re.M)
    summary = re.search(
        r"^FERRUMBOOT_MAP regions=(\d+) conventional_bytes=(\d+) largest_bytes=(\d+)$", log, re.M
    )
    if not gop or not summary:
        raise BootError("missing or malformed GOP or memory map diagnostics")
    width, height, stride = map(int, gop.groups()[:3])
    if stride < width or boot.verify_screenshot(screenshot) != (width, height):
        raise BootError("GOP mode does not match the captured framebuffer")
    # A firmware splash screen also passes a non-blank check. Require the
    # FerrumBoot panel's background, accent and text colors in the RGB dump.
    pixels = screenshot.read_bytes()
    for color in (b"\x0c\x13\x1e", b"\x58\xe2\xbe", b"\xec\xf1\xf7"):
        if pixels.count(color) < 64:
            raise BootError("FerrumBoot panel missing from the captured framebuffer")

    regions = re.findall(r"^FERRUMBOOT_REGION start=(0x[0-9a-f]+) pages=(\d+) type=(.+)$", log, re.M)
    previous_end = 0
    conventional = []
    for address, pages, kind in regions:
        start, size = int(address, 16), int(pages) * 4096
        if start % 4096 or start < previous_end or not size:
            raise BootError("invalid physical memory range in serial diagnostics")
        previous_end = start + size
        if kind == "CONVENTIONAL":
            conventional.append(size)
    counts = tuple(map(int, summary.groups()))
    if not conventional or sum(conventional) > memory_mib * 1024**2:
        raise BootError("implausible conventional memory for this VM")
    if counts != (len(regions), sum(conventional), max(conventional)):
        raise BootError("memory summary does not match the descriptor log")
    return {
        "framebuffer": [width, height], "stride": stride, "pixel_format": gop[4],
        "regions": counts[0], "conventional_bytes": counts[1], "largest_bytes": counts[2],
    }


def expected_image(file: bytes, base: int, size: int) -> tuple[bytearray, int, int, int]:
    """Independently reconstruct Cargo's ELF from program headers for the VM check."""
    if file[:6] != b"\x7fELF\x02\x01" or struct.unpack_from("<HH", file, 16) != (3, 62):
        raise BootError("expected a little-endian x86_64 PIE kernel")
    entry, phoff = struct.unpack_from("<QQ", file, 24)
    stride, count = struct.unpack_from("<HH", file, 54)
    image = bytearray(size)
    segments = 0
    highest = 0
    dynamic = b""
    for i in range(count):
        kind, _, offset, vaddr, _, filesz, memsz, _ = struct.unpack_from("<II6Q", file, phoff + i * stride)
        if kind == 1:  # PT_LOAD
            if filesz > memsz or offset + filesz > len(file) or vaddr + memsz > size:
                raise BootError("invalid kernel segment size")
            image[vaddr:vaddr + filesz] = file[offset:offset + filesz]
            highest = max(highest, vaddr + memsz)
            segments += 1
        elif kind == 2:  # PT_DYNAMIC
            dynamic = file[offset:offset + filesz]
    if not dynamic or (highest + 4095) // 4096 * 4096 != size:
        raise BootError("wrong loaded kernel size or missing dynamic table")
    tags = {}
    for tag, value in struct.iter_unpack("<qQ", dynamic):
        if tag == 0:
            break
        tags[tag] = value
    # DT_RELA gives an image-relative address. This check reads the copied
    # image, independently of the loader's conversion to a file offset.
    start, length = tags.get(7, 0), tags.get(8, 0)
    if start + length > size or (length and tags.get(9) != 24):
        raise BootError("invalid kernel relocation table")
    for target, info, addend in struct.iter_unpack("<QQq", image[start:start + length]):
        if info != 8 or target + 8 > size:
            raise BootError("unexpected x86_64 relocation")
        struct.pack_into("<Q", image, target, base + addend)
    return image, base + entry, segments, length // 24


def verify_kernel(qmp: boot.Qmp, log: str) -> dict:
    """Read only the kernel range from guest RAM while the loader owns it."""
    record = re.search(
        r"^FERRUMBOOT_KERNEL file_bytes=(\d+) base=(0x[0-9a-f]+) size=(\d+) "
        r"entry=(0x[0-9a-f]+) segments=(\d+) relocations=(\d+)$", log, re.M,
    )
    if not record:
        raise BootError("missing kernel load report")
    file_size, base, size, entry, segments, relocations = (int(s, 0) for s in record.groups())
    file = KERNEL.read_bytes()
    if file_size != len(file) or not 0 < size <= 32 * 1024**2 or base % 4096:
        raise BootError("invalid kernel load range or file size")
    ranges = re.findall(r"^FERRUMBOOT_REGION start=(0x[0-9a-f]+) pages=(\d+) type=LOADER_DATA$", log, re.M)
    if not any(int(start, 16) <= base and base + size <= int(start, 16) + int(pages) * 4096
               for start, pages in ranges):
        raise BootError("kernel is outside UEFI loader data")
    try:
        expected, address, loads, fixes = expected_image(file, base, size)
    except struct.error as error:
        raise BootError(f"malformed kernel ELF: {error}") from error
    if (entry, segments, relocations) != (address, loads, fixes):
        raise BootError("entry point, segment or relocation count differs from the ELF")
    dump = RESULTS / "kernel.bin"
    qmp.execute("pmemsave", {"val": base, "size": size, "filename": dump.as_posix()})
    if dump.read_bytes() != expected:
        raise BootError("guest RAM differs from the relocated kernel image")
    return {"base": hex(base), "entry": hex(entry), "bytes": size, "segments": segments,
            "relocations": relocations, "image_sha256": hashlib.sha256(expected).hexdigest()}


def smoke_test(command: list[str], summary: dict) -> None:
    """Keep the command and exit code in the report, including on failure."""
    with socket.socket() as reservation:
        reservation.bind(("127.0.0.1", 0))
        port = reservation.getsockname()[1]
    command = [*command, "-display", "none", "-qmp", f"tcp:127.0.0.1:{port},server=on,wait=off"]
    summary["command"] = command
    serial = RESULTS / "serial.log"
    screenshot = RESULTS / "screen.ppm"
    deadline = time.monotonic() + summary["timeout_seconds"]
    with (RESULTS / "qemu.stderr.log").open("wb") as errors:
        process = subprocess.Popen(
            command, cwd=OUTPUT, stdin=subprocess.DEVNULL, stdout=errors, stderr=subprocess.STDOUT,
            creationflags=subprocess.CREATE_NO_WINDOW if os.name == "nt" else 0,
        )
        try:
            with boot.connect_qmp(process, port, deadline) as connection:
                qmp = boot.Qmp(connection, deadline)
                log = boot.wait_for_serial(process, serial, ("FERRUMBOOT_READY",), deadline)
                qmp.execute("screendump", {"filename": screenshot.as_posix()})
                summary.update(verify_diagnostics(log, screenshot, summary["memory_mib"]))
                summary["kernel"] = verify_kernel(qmp, log)
                qmp.execute("send-key", {"keys": [{"type": "qcode", "data": "esc"}]})
                boot.wait_for_serial(process, serial, ("FERRUMBOOT_RETURN",), deadline)
                qmp.quit()
            process.wait(timeout=max(0.1, deadline - time.monotonic()))
            if process.returncode:
                raise BootError(f"QEMU exited with code {process.returncode}")
        finally:
            boot.stop_process(process)
            summary["qemu_exit_code"] = process.returncode


def test(memory_mib: int, timeout: float) -> None:
    RESULTS.mkdir(parents=True, exist_ok=True)
    for name in ("serial.log", "screen.ppm", "kernel.bin", "qemu.stderr.log", "summary.json"):
        (RESULTS / name).unlink(missing_ok=True)
    summary = {"status": "failed", "memory_mib": memory_mib, "timeout_seconds": timeout}
    started = time.monotonic()
    try:
        build()
        summary["efi_sha256"] = hashlib.sha256(APPLICATION.read_bytes()).hexdigest()
        summary["kernel_sha256"] = hashlib.sha256(KERNEL.read_bytes()).hexdigest()
        with tempfile.TemporaryDirectory(dir=OUTPUT) as tmp:
            command = qemu_command(boot.find_qemu(), Path(tmp), RESULTS / "serial.log", memory_mib)
            smoke_test(command, summary)
        summary["status"] = "passed"
    except (OSError, ValueError, subprocess.SubprocessError, BootError) as error:
        summary["error"] = str(error)
        raise BootError(f"UEFI test failed: {error}. See {RESULTS}") from error
    finally:
        summary["duration_seconds"] = round(time.monotonic() - started, 3)
        (RESULTS / "summary.json").write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")
    print(f"PASS: UEFI, relocated kernel in RAM, GOP panel, memory map and Esc. Diagnostics: {RESULTS}")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("command", choices=("build", "run", "test"))
    parser.add_argument("--timeout", type=float, default=30, help="QEMU test timeout in seconds")
    parser.add_argument("--memory-mib", type=int, default=128, help="VM RAM in MiB (default: 128)")
    args = parser.parse_args()
    if not 0 < args.timeout <= 300 or not 128 <= args.memory_mib <= 4096:
        parser.error("expected a timeout in (0, 300] seconds and 128 to 4096 MiB of RAM")
    try:
        if args.command == "test":
            test(args.memory_mib, args.timeout)
        else:
            build()
            if args.command == "run":
                with tempfile.TemporaryDirectory(dir=OUTPUT) as tmp:
                    cmd = qemu_command(boot.find_qemu(), Path(tmp), OUTPUT / "serial.log", args.memory_mib)
                    print("Starting FerrumBoot. Esc returns to UEFI. Close QEMU to quit.", flush=True)
                    subprocess.run(cmd, cwd=OUTPUT, check=True)
        return 0
    except (OSError, subprocess.SubprocessError, BootError) as error:
        print(f"ERROR: {error}", file=sys.stderr)
        return 1
    except KeyboardInterrupt:
        return 130


if __name__ == "__main__":
    raise SystemExit(main())
