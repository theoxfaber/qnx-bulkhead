"""Count code lines: non-blank, not comment-only. Handles //, /* */ and Rust
doc comments; does not try to parse strings (none of the counted files put
comment markers inside strings). Test modules (#[cfg(test)] to EOF) excluded."""
import re, sys

def count(path):
    src = open(path).read()
    src = re.split(r"\n#\[cfg\(test\)\]", src)[0]
    src = re.sub(r"/\*.*?\*/", "", src, flags=re.S)
    n = 0
    for line in src.splitlines():
        s = line.strip()
        if s and not s.startswith("//"):
            n += 1
    return n

for p in sys.argv[1:]:
    print(f"{count(p):5}  {p}")
