#!/usr/bin/env python3
"""Set the UF2 family ID to RP2350 Arm-secure.

elf2uf2-rs writes the RP2040 family ID (0xe48bff56) by default. The RP2350
bootloader silently ignores those blocks: the copy looks successful, but the
board stays in BOOTSEL mode. This script changes only the family ID in each
block to 0xe48bff59 (RP2350 Arm-secure) and checks the UF2 structure.

Usage: python3 tools/uf2_family.py pico-chess.uf2
"""

import pathlib
import struct
import sys

BLOCK_SIZE = 512
MAGIC_START0 = 0x0A324655
MAGIC_START1 = 0x9E5D5157
MAGIC_END = 0x0AB16F30
FLAG_FAMILY_ID_PRESENT = 0x00002000
RP2040_FAMILY = 0xE48BFF56
RP2350_ARM_S_FAMILY = 0xE48BFF59


def main() -> int:
    if len(sys.argv) != 2:
        print(__doc__.strip())
        return 2

    path = pathlib.Path(sys.argv[1])
    data = bytearray(path.read_bytes())
    if not data or len(data) % BLOCK_SIZE != 0:
        print(f"{path}: not a UF2 file (size {len(data)} is not a multiple of 512)")
        return 1

    blocks = len(data) // BLOCK_SIZE
    for index in range(blocks):
        offset = index * BLOCK_SIZE
        magic0, magic1, flags = struct.unpack_from("<3I", data, offset)
        magic_end = struct.unpack_from("<I", data, offset + 508)[0]
        if magic0 != MAGIC_START0 or magic1 != MAGIC_START1 or magic_end != MAGIC_END:
            print(f"{path}: block {index} has bad UF2 magic")
            return 1
        if not flags & FLAG_FAMILY_ID_PRESENT:
            print(f"{path}: block {index} has no family ID")
            return 1
        family = struct.unpack_from("<I", data, offset + 28)[0]
        if family not in (RP2040_FAMILY, RP2350_ARM_S_FAMILY):
            print(f"{path}: block {index} has unexpected family ID {family:#010x}")
            return 1
        struct.pack_into("<I", data, offset + 28, RP2350_ARM_S_FAMILY)

    if data != path.read_bytes():
        path.write_bytes(data)
    print(f"{path}: {blocks} blocks, family ID {RP2350_ARM_S_FAMILY:#010x} (RP2350 Arm-secure)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
