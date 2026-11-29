"""Check that every quoted output line in PROOF.md is verbatim.

For each table row, the output file is named in the section's column header
(e.g. "Output (`phase2/demo-output.txt`)"). Each `L<n> `text`` must equal
line n of that file (or, if elided with '…', contain its pieces in order);
an L<a>–<b> range must contain it; quotes in the comparison row must appear
somewhere in the named file.
Run: python3 tools/check-proof.py
"""
import re, sys

def matches(quote, line):
    """Exact match, or for quotes elided with '…', every piece appears in order."""
    if "…" not in quote:
        return quote == line
    pos = 0
    for piece in (p.strip() for p in quote.split("…")):
        if piece:
            pos = line.find(piece, pos)
            if pos < 0:
                return False
            pos += len(piece)
    return True


proof = open("PROOF.md").read()
fail = 0
checked = 0
current = None
for line in proof.splitlines():
    m = re.search(r"Output \(`([^`]+)`\)", line)
    if m:
        current = m.group(1)
        continue
    if not line.startswith("|") or current is None:
        continue
    # Split on unescaped pipes only; quotes may contain escaped "\|".
    out_cell = re.split(r"(?<!\\)\|", line.rstrip().rstrip("|"))[-1]
    lines = open(current).read().splitlines()
    for ref, text in re.findall(r"(L[\d–/L]+)\s+`([^`]+)`", out_cell):
        text = text.replace("\\|", "|")
        nums = [int(n) for n in re.findall(r"\d+", ref)]
        if "–" in ref:
            nums = list(range(nums[0], nums[1] + 1))
        candidates = [lines[n - 1] for n in nums if 0 < n <= len(lines)]
        ok = any(matches(text, c) for c in candidates)
        checked += 1
        if not ok:
            fail += 1
            print(f"MISMATCH {current} {ref}: `{text}`\n   file has: {candidates}")
    # comparison row: quotes after a `file`: prefix
    for f, rest in re.findall(r"`([\w/.-]+-output\.txt)`:\s*(.*)", out_cell):
        body_lines = open(f).read().splitlines()
        for text in re.findall(r"`([^`]+)`", rest):
            text = text.replace("\\|", "|")
            checked += 1
            if not any(text in line or matches(text, line) for line in body_lines):
                fail += 1
                print(f"MISSING in {f}: `{text}`")
print(f"{checked} quotes checked, {fail} problems")
sys.exit(1 if fail else 0)
