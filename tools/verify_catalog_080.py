"""Verify the 0.8.0 host's catalog ownership contract and live membership log."""
import argparse
from collections import Counter
import hashlib
from pathlib import Path
import re
import struct

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("exe", type=Path)
parser.add_argument("log", type=Path)
args = parser.parse_args()
game = args.exe.read_bytes()
digest = hashlib.sha256(game).hexdigest()
assert digest == "7aa5b1308f7527b7de09196ef351a5552546084d93130f5af46eb0f6f779c794"
pe = struct.unpack_from("<I", game, 60)[0]
optional = pe + 24
table = optional + struct.unpack_from("<H", game, pe + 20)[0]
sections = [struct.unpack_from("<IIII", game, table + i * 40 + 8)
            for i in range(struct.unpack_from("<H", game, pe + 6)[0])]


def at(rva, length):
    for virtual_size, start, size, raw in sections:
        if start <= rva and rva + length <= start + min(size, virtual_size):
            offset = raw + rva - start
            return game[offset:offset + length]
    raise ValueError(hex(rva))


def calls(rva, target):
    op, distance = struct.unpack("<Bi", at(rva, 5))
    assert op == 0xe8 and rva + 5 + distance == target


# The same stack local is passed as the builder output and later as the only
# argument to drop_entries. The caller separately releases the outer buffer.
for call, target in [(0x23d6b6a, 0x20fa140), (0x23d6bbd, 0x171cf0), (0x23d6c25, 0x171cf0)]:
    assert at(call - 4, 4) == bytes.fromhex("48 8d 4d d0")
    calls(call, target)
pdata, length = struct.unpack_from("<II", game, optional + 136)
functions = {start: end for start, end, _ in struct.iter_unpack("<III", at(pdata, length))}
assert functions[0x171cf0] == 0x171db0
fingerprint = 0xcbf29ce484222325
for byte in at(0x171cf0, 192):
    fingerprint = ((fingerprint ^ byte) * 0x100000001b3) & 0xffffffffffffffff
assert fingerprint == 0xc0e3fa872d378585
root = Path(__file__).resolve().parents[1]
source = (root / "src/tactics/vanilla_removal.rs").read_text()
names = (root / "src/item_catalog.rs").read_text().split("const GAME_ITEM_NAMES:", 1)[1].split("];", 1)[0]
classic = set(re.findall(r'\("[^"]+", "([^"]+)"\)', names))
classic.remove("iron_blade")
classic.add("ironsword")
extra = set(re.findall(r'"([a-z_]+)"', source.split("const DATA_ITEMS:", 1)[1].split("];", 1)[0]))
assert len(classic) == 30 and len(extra) == 12
log = args.log.read_text()
def snapshot(label):
    line = next(line for line in log.splitlines() if line.startswith("vanilla." + label + ":"))
    assert "None" not in line
    return re.findall(r'Some\("([^"]+)"\)', line)

before, after = snapshot("before"), snapshot("after")
assert set(before[:30]) == classic
assert Counter(before) - Counter(after) == Counter(classic | extra)
assert after == [key for i, key in enumerate(before) if i >= 30 and key not in extra]
print(f"PASS: TFM2 0.8.0 {digest}; host destructor and both call sites verified.")
print(f"PASS: {len(before)} -> {len(after)} entries; 30 classic and 12 data items removed; retained order verified.")
