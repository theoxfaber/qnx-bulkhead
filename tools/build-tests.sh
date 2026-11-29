#!/bin/bash
# Inside qnx-build (via docker/run.sh): build every test binary for
# aarch64-unknown-qnx without running it, and list them in
# target/qnx-test-bins.txt as "<name> <repo-relative path>".
set -euo pipefail
cargo test -Zbuild-std=core,alloc,std,panic_abort --target aarch64-unknown-qnx --release \
    --no-run --message-format=json 2>/dev/null \
  | python3 -c '
import json, sys, os
for line in sys.stdin:
    m = json.loads(line)
    if m.get("reason") == "compiler-artifact" and m.get("executable") and m["profile"]["test"]:
        print(m["target"]["name"], os.path.relpath(m["executable"]))
' > target/qnx-test-bins.txt
cat target/qnx-test-bins.txt
