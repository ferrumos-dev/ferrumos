"""Host checks for the FerrumBoot runner. No QEMU or Rust installation needed."""

import json
import os
from pathlib import Path
import struct
import subprocess
import tempfile
import unittest
from unittest.mock import Mock, patch

import uefi
import uefi_memory


class FirmwareTests(unittest.TestCase):
    def test_incomplete_override_does_not_fall_back_to_another_template(self):
        with patch.dict(os.environ, {"OVMF_CODE": __file__, "OVMF_VARS": ""}):
            with self.assertRaisesRegex(uefi.BootError, "both"):
                uefi.firmware("qemu")

    def test_template_cannot_be_the_code_image(self):
        with patch.dict(os.environ, {"OVMF_CODE": __file__, "OVMF_VARS": __file__}):
            with self.assertRaisesRegex(uefi.BootError, "different"):
                uefi.firmware("qemu")

    def test_automatic_detection_uses_only_a_private_copy_for_writes(self):
        with tempfile.TemporaryDirectory() as tmp, patch.dict(os.environ, OVMF_CODE="", OVMF_VARS=""):
            root = Path(tmp)
            share = root / "share"
            share.mkdir()
            (share / "edk2-x86_64-code.fd").write_bytes(b"code")
            template = share / "edk2-i386-vars.fd"
            template.write_bytes(b"template")
            cmd = uefi.qemu_command(str(root / "qemu"), root, root / "serial.log", 256)
            private = root / "vars.fd"
            self.assertEqual(private.read_bytes(), b"template")
            self.assertNotIn(template.as_posix(), " ".join(cmd))
            self.assertIn("256M", cmd)
            self.assertTrue(any("unit=0" in arg and "readonly=on" in arg for arg in cmd))
            self.assertTrue(any("unit=1" in arg and private.as_posix() in arg for arg in cmd))
            private.write_bytes(b"new state")
            self.assertEqual(template.read_bytes(), b"template")

    def test_failed_build_invalidates_old_image_and_verdict(self):
        with tempfile.TemporaryDirectory() as tmp:
            directory = Path(tmp)
            image = directory / "BOOTX64.EFI"
            image.write_bytes(b"old")
            kernel = directory / "KERNEL.ELF"
            kernel.write_bytes(b"old kernel")
            summary = directory / "summary.json"
            summary.write_text('{"status":"passed"}', encoding="utf-8")
            screenshot = directory / "screen.ppm"
            screenshot.write_bytes(b"old")
            with patch.multiple(uefi, APPLICATION=image, KERNEL=kernel, RESULTS=directory), \
                    patch("uefi.subprocess.run", side_effect=subprocess.CalledProcessError(1, "cargo")):
                with self.assertRaises(uefi.BootError):
                    uefi.test(128, 30)
            self.assertFalse(image.exists())
            self.assertFalse(kernel.exists())
            self.assertFalse(screenshot.exists())
            self.assertEqual(json.loads(summary.read_text(encoding="utf-8"))["status"], "failed")


class DiagnosticsTests(unittest.TestCase):
    LOG = """FERRUMBOOT_START version=0.3.0
FERRUMBOOT_GOP width=16 height=12 stride=24 format=BGR
FERRUMBOOT_REGION start=0x0 pages=2 kind=7 attrs=0x0 type=CONVENTIONAL
FERRUMBOOT_REGION start=0x2000 pages=1 kind=0 attrs=0x0 type=RESERVED
FERRUMBOOT_REGION start=0x3000 pages=1 kind=7 attrs=0x0 type=CONVENTIONAL
FERRUMBOOT_MAP regions=3 conventional_bytes=12288 largest_bytes=8192
FERRUMBOOT_READY
"""

    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.screen = Path(directory.name) / "screen.ppm"
        self.screen.write_bytes(b"P6\n16 12\n255\n" + b"\x0c\x13\x1e\x58\xe2\xbe\xec\xf1\xf7" * 64)

    def test_valid_frame_and_map_with_reserved_region_and_padded_stride(self):
        result = uefi.verify_diagnostics(self.LOG, self.screen, 128)
        self.assertEqual(result["conventional_bytes"], 12288)
        self.assertEqual(result["stride"], 24)

    def test_malformed_or_inconsistent_reports_fail(self):
        for old, new in (
            ("width=16", "width=14"), ("stride=24", "stride=1"),
            ("start=0x2000", "start=0x1000"), ("regions=3", "regions=4"),
            ("12288", "16384"), ("8192", "4096"), ("FERRUMBOOT_MAP", "MISSING"),
            ("FERRUMBOOT_READY", "FERRUMBOOT_RETURN"),
        ):
            with self.subTest(change=new), self.assertRaises(uefi.BootError):
                uefi.verify_diagnostics(self.LOG.replace(old, new), self.screen, 128)

    def test_unrelated_nonblank_firmware_screen_is_rejected(self):
        self.screen.write_bytes(b"P6\n16 12\n255\n" + b"\xff\xff\xff\x00\x00\x00" * 96)
        with self.assertRaisesRegex(uefi.BootError, "panel"):
            uefi.verify_diagnostics(self.LOG, self.screen, 128)


class KernelTests(unittest.TestCase):
    LOG = """FERRUMBOOT_KERNEL file_bytes=512 base=0x8000 size=4096 entry=0xffffffff80000100 segments=2 relocations=1
FERRUMBOOT_REGION start=0x7000 pages=3 kind=2 attrs=0xf type=LOADER_DATA
"""

    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        root = Path(directory.name)
        kernel = root / "KERNEL.ELF"
        paths = patch.multiple(uefi, KERNEL=kernel, RESULTS=root)
        paths.start()
        self.addCleanup(paths.stop)
        file = bytearray(512)
        file[:7] = b"\x7fELF\x02\x01\x01"
        struct.pack_into("<HHIQQ", file, 16, 3, 62, 1, 0x100, 64)
        struct.pack_into("<HHH", file, 52, 64, 56, 3)
        struct.pack_into("<II6Q", file, 64, 1, 5, 0, 0, 0, 384, 384, 4096)
        struct.pack_into("<II6Q", file, 120, 1, 6, 384, 384, 0, 128, 216, 8)
        struct.pack_into("<II6Q", file, 176, 2, 4, 288, 288, 0, 64, 64, 8)
        struct.pack_into("<6Q", file, 288, 7, 352, 8, 24, 9, 24)
        struct.pack_into("<3Q", file, 352, 448, 8, 0x100)
        kernel.write_bytes(file)
        self.ram = file + bytearray(4096 - len(file))
        struct.pack_into("<Q", self.ram, 448, 0xffffffff80000100)
        self.qmp = Mock()
        self.qmp.execute.side_effect = self.dump

    def dump(self, command, args):
        self.assertEqual(command, "pmemsave")
        self.assertEqual((args["val"], args["size"]), (0x8000, 4096))
        Path(args["filename"]).write_bytes(self.ram)

    def test_reads_the_relocated_kernel_from_the_reported_range(self):
        summary = uefi.verify_kernel(self.qmp, self.LOG)
        self.assertEqual(summary["entry"], "0xffffffff80000100")
        self.qmp.execute.assert_called_once()

    def test_detects_an_incorrect_relocation_or_nonzero_bss(self):
        for byte in (448, 550):
            self.ram[byte] ^= 1
            with self.subTest(byte=byte), self.assertRaisesRegex(uefi.BootError, "guest RAM"):
                uefi.verify_kernel(self.qmp, self.LOG)
            self.ram[byte] ^= 1

    def test_rejects_invalid_reports_before_reading_memory(self):
        for old, new in [("kind=2", "kind=7"), ("0x8000", "0x8001"),
                         ("0xffffffff80000100", "0x8100"), ("relocations=1", "relocations=0"),
                         ("file_bytes=512", "file_bytes=510"), ("size=4096", "size=8192")]:
            with self.subTest(change=new), self.assertRaises(uefi.BootError):
                uefi.verify_kernel(self.qmp, self.LOG.replace(old, new))
        self.qmp.execute.assert_not_called()


class PagingTests(unittest.TestCase):
    def setUp(self):
        self.tables = bytearray(4 * 4096)
        for level, slot in enumerate((511, 510, 0)):
            struct.pack_into("<Q", self.tables, level * 4096 + slot * 8, 0x2003 + level * 4096)
        struct.pack_into("<QQ", self.tables, 3 * 4096, 0x8001, (1 << 63) | 0x9003)

    def test_follows_higher_half_pages_and_preserves_all_flags(self):
        self.assertEqual(uefi_memory.walk_tables(self.tables, 0x1000), {
            0xffffffff80000000: 0x8001,
            0xffffffff80001000: (1 << 63) | 0x9003,
        })

    def test_rejects_cycles_out_of_pool_pages_and_bad_parent_permissions(self):
        for entry in (0x1003, 0x5003, 0x2007, 0x2083):
            with self.subTest(entry=entry), self.assertRaises(uefi.BootError):
                struct.pack_into("<Q", self.tables, 511 * 8, entry)
                uefi_memory.walk_tables(self.tables, 0x1000)

    def test_expected_stack_has_no_guard_mapping_and_header_cannot_execute(self):
        elf = bytes(64)
        pages = uefi_memory.expected_pages(elf, 0x1000, 0x2000, 0x30000, 0x31000, 0x80000000, 4096)
        bottom = uefi_memory.STACK_TOP - 128 * 1024
        self.assertNotIn(bottom - 4096, pages)
        self.assertNotIn(uefi_memory.STACK_TOP, pages)
        self.assertEqual(pages[bottom], (1 << 63) | 0x2003)
        self.assertEqual(pages[uefi_memory.INFO_BASE], (1 << 63) | 0x30001)


if __name__ == "__main__":
    unittest.main()
