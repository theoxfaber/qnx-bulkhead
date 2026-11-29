"""Build the results table in compare/FAULTS.md from fault-study-output.txt.

Nothing is hand-edited: each case's verdict is derived from its RESULT line,
and the server's own stderr for that case is quoted as evidence.

Verdicts (first that applies):
  server lost      the server process died; the path is gone for every client
  hung             the faulting client was still blocked after 5 s
  contained        client got an error, server alive, second client served
  undetected       client was told success; the server kept running. The
                   quoted server line shows what it actually computed.
Usage: python3 compare/fault_table.py <output.txt> <FAULTS.md>
"""
import re
import sys

src, dst = sys.argv[1], sys.argv[2]
cases, order, current = {}, [], None
pat = re.compile(r"RESULT variant=(\S+) fault=(\S+) \| client: (.*) \| server: (\S+) \| "
                 r"path: (.*) \| second client: (.*)$")
for line in open(src):
    line = line.rstrip("\n")
    m = pat.match(line)
    if m:
        variant, fault, client, server, path, second = m.groups()
        if fault not in order:
            order.append(fault)
        current = cases[(fault, variant)] = {
            "client": client, "server": server, "path": path, "second": second, "evidence": []}
        continue
    s = re.match(r"\s+stderr:(.*)", line)
    if s and current is not None:
        text = s.group(1).strip()
        if (not text or "serving" in text or text.startswith("note:") or " write \"" in text
                or text.startswith("fault_device: write")):
            continue
        current["evidence"].append(text)


def verdict(c):
    if c["server"] == "dead":
        return "server lost"
    if c["client"].startswith("blocked"):
        return "hung"
    if "errno" in c["client"] and c["second"].startswith("read: ok"):
        return "contained"
    if c["client"].startswith("write: ok"):
        return "undetected"
    return "other"


variants = [("c", "C (`c_fault.c`)"), ("rust", "Rust (`fault_device`)"),
            ("rust-abort", "Rust, `panic = \"abort\"`")]


def cell(c):
    ev = "; ".join(f"`{e}`" for e in c["evidence"][:2]) or "–"
    return (f"**{verdict(c)}**<br>client: `{c['client']}`<br>2nd client: `{c['second']}`"
            f"<br>server says: {ev}")


rows = ["| Fault | " + " | ".join(v[1] for v in variants) + " |",
        "| :--- | " + " | ".join(":---" for _ in variants) + " |"]
for f in order:
    rows.append(f"| `{f}` | " + " | ".join(
        cell(cases[(f, v)]) if (f, v) in cases else "not run" for v, _ in variants) + " |")

counts = []
for v, label in variants:
    tally = {}
    for f in order:
        if (f, v) in cases:
            k = verdict(cases[(f, v)])
            tally[k] = tally.get(k, 0) + 1
    parts = ", ".join(f"{n} {k}" for k, n in sorted(tally.items()))
    counts.append(f"- {label}: {parts}")
table = "\n".join(rows) + "\n\nTotals (of " + str(len(order)) + " faults):\n\n" + "\n".join(counts) + "\n"

try:
    doc = open(dst).read()
except FileNotFoundError:
    doc = "<!-- table:begin -->\n<!-- table:end -->\n"
begin, end = "<!-- table:begin -->", "<!-- table:end -->"
a, b = doc.index(begin) + len(begin), doc.index(end)
open(dst, "w").write(doc[:a] + "\n" + table + doc[b:])
print("\n".join(counts))
