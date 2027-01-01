"""Write binary polygon replay inputs from the generated reference table.

Usage: python3 -I cobol/gen_polygon.py OUT
Each record is two vertex counts, two tables of 192 doubles, tolerance and F12.
Counts are vertices; workspace lengths at the C boundary are triples.
"""

import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def cases(path: Path) -> int:
    """Pack every polygon reference row without changing its values."""
    total = 0
    with path.open("wb") as out:
        for line in (ROOT / "tests/fixtures/polygon.tsv").read_text().splitlines():
            if line.startswith(("#", "function\t")):
                continue
            fields = line.split("\t")
            a, b = ([float(x) for x in field.split()] for field in fields[3:5])
            if any(len(p) % 3 or len(p) > 192 for p in (a, b)):
                message = "polygon replay buffer cannot hold the reference vertices"
                raise ValueError(message)
            out.write(struct.pack("<2Q386d", len(a) // 3, len(b) // 3,
                                  *a, *([0.0] * (192 - len(a))),
                                  *b, *([0.0] * (192 - len(b))),
                                  float(fields[2]), float(fields[5])))
            total += 1
    return total


if __name__ == "__main__":
    print(cases(Path(sys.argv[1])), "polygon cases")
