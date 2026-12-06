#!/usr/bin/env python3
"""Keep three handovers on the board and file older blocks beside it."""

from collections import defaultdict
from datetime import date
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[2]
BOARD = ROOT / "Audits/Build/Progress.md"
POINTER = b"Older blocks are in the monthly files beside this board, named `Progress \xe2\x80\x94 YYYY-MM.md`.\n\n"
HANDOVER = (b"**HANDOVER, 2026-", b"> **HANDOVER, 2026-")
DATE = re.compile(rb"\b\d{4}-\d{2}-\d{2}\b")


def archive_header(month):
    return (f"# Build board, {month}\n"
            "Older blocks moved word for word from Progress.md by File the board.py.\n\n").encode()


def split(source):
    header = bytearray()
    blocks = []
    for line in source.splitlines(keepends=True):
        date_match = DATE.search(line) if line.startswith((*HANDOVER, b"## ")) else None
        if date_match:
            try:
                month = date.fromisoformat(date_match[0].decode()).isoformat()[:7]
            except ValueError:
                date_match = None
        if date_match:
            blocks.append((month, line.startswith(HANDOVER), bytearray()))
        target = blocks[-1][2] if blocks else header
        target.extend(line)
    return bytes(header), [(month, handover, bytes(body)) for month, handover, body in blocks]


def filing(source, archives):
    header, blocks = split(source)
    keep = []
    moved = defaultdict(list)
    index = []
    handovers = 0
    for month, handover, body in blocks:
        if handover:
            handovers += 1
        if handovers <= 3:
            index.append(("", len(keep)))
            keep.append(body)
        else:
            index.append((month, len(moved[month])))
            moved[month].append(body)

    archives_to_write = {}
    for month, bodies in moved.items():
        preamble = archive_header(month)
        prior = archives.get(month, preamble)
        if not prior.startswith(preamble):
            raise ValueError(f"{month}: monthly file has an unexpected header")
        archives_to_write[month] = preamble + b"".join(bodies) + prior[len(preamble):]

    anchor = b"## What this file is\n\n"
    if header.count(anchor) != 1:
        raise ValueError("the board header needs one 'What this file is' heading")
    new_header = header if POINTER in header else header.replace(anchor, anchor + POINTER)
    new_board = new_header + b"".join(keep)

    # Recover the original order even when entries for two months interleave.
    checked_header, checked_keep = split(new_board)
    if checked_header != new_header or [body for _, _, body in checked_keep] != keep:
        raise ValueError("the kept blocks could not be recovered")
    checked_months = {}
    for month, data in archives_to_write.items():
        preamble = archive_header(month)
        prior = archives.get(month, preamble)
        expected_end = prior[len(preamble):]
        body = data[len(preamble):len(data) - len(expected_end)]
        if data[len(preamble) + len(body):] != expected_end:
            raise ValueError(f"{month}: previously filed bytes changed")
        parts = [block for _, _, block in split(body)[1]]
        if b"".join(parts) != body or parts != moved[month]:
            raise ValueError(f"{month}: the filed blocks could not be recovered")
        checked_months[month] = parts

    reconstructed = header + b"".join(
        checked_months[month][i] if month else checked_keep[i][2] for month, i in index
    )
    if reconstructed != source:
        raise ValueError("the kept board and monthly blocks do not reproduce the original bytes")
    return new_board, archives_to_write


def main():
    source = BOARD.read_bytes()
    archive_paths = {
        path.stem.rsplit(" ", 1)[-1]: path
        for path in BOARD.parent.glob("Progress — ????-??.md")
    }
    archives = {month: path.read_bytes() for month, path in archive_paths.items()}
    try:
        new_board, to_write = filing(source, archives)
    except ValueError as error:
        sys.exit(f"Board filing stopped: {error}")
    for month, data in to_write.items():
        BOARD.with_name(f"Progress — {month}.md").write_bytes(data)
    if new_board != source:
        BOARD.write_bytes(new_board)
    print(f"Board bytes checked. {len(to_write)} monthly files updated.")


if __name__ == "__main__":
    main()
