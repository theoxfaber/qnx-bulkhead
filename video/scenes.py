"""Scenes of the demo video. Each terminal scene is a list of real commands
that record.py executes and records; render.py turns the recordings into
frames. `on: "qnx"` commands run on the QNX target (QEMU virt, over ssh) and
are shown with a `qnx#` prompt; `on: "mac"` commands run on the Mac.
Captions say only what the recorded output shows.
"""

# Setup run before recording (not shown): copy demo binaries to the target.
SETUP = [
    "phase0/qnx-ssh.sh --put target/aarch64-unknown-qnx/release/examples/rustecho "
    "target/aarch64-unknown-qnx/release/examples/fault_device phase0/out/c_fault "
    "phase0/out/fault-probe phase0/out/client-check",
    "phase0/qnx-ssh.sh 'slay -f rustecho c_fault fault_device 2>/dev/null; true'",
]

SCENES = [
    {"id": "title", "kind": "card", "seconds": 10,
     "title": "qnx-bulkhead: safe Rust services for QNX OS 8.0 on ARM",
     "lines": ["In a car or a factory controller, one bug in device code",
               "should not take the whole service down.",
               "QNX already runs each driver as its own process.",
               "Can Rust also keep one bad request from killing that service?"]},

    {"id": "boot", "kind": "term",
     "caption": "QNX OS 8.0, aarch64le, booting in QEMU on a MacBook Air M2",
     "highlight": [r"Startup complete", r"aarch64le"],
     "cmds": [
         {"on": "mac", "cmd": "phase0/boot-qemu.sh 2>/dev/null | grep '^QNX'"},
         {"on": "qnx", "cmd": "uname -a"},
     ]},

    {"id": "rustecho", "kind": "term",
     "caption": "A resource manager written in Rust: ordinary shell commands become QNX messages",
     "highlight": [r"Permission denied", r"hello from rust", r"appended"],
     "cmds": [
         {"on": "qnx", "cmd": "cd /tmp && sh -c './rustecho 2>/tmp/re.log </dev/null >/dev/null &' && sleep 1 && echo started"},
         {"on": "qnx", "cmd": "ls -l /dev/rustecho"},
         {"on": "qnx", "cmd": "echo 'hello from rust' > /dev/rustecho && cat /dev/rustecho"},
         {"on": "qnx", "cmd": "echo 'appended line' >> /dev/rustecho && cat /dev/rustecho"},
         {"on": "qnx", "cmd": "on -u qnxuser sh -c 'echo intruder > /dev/rustecho'"},
     ]},

    {"id": "fault-c", "kind": "term",
     "caption": "The same device bug in C: an assertion fails while handling one write; then a second client tries to read",
     "highlight": [r"errno 3", r"is gone", r"No such file"],
     "cmds": [
         {"on": "qnx", "cmd": "cd /tmp && sh -c './c_fault /dev/fault_c 2>/dev/null </dev/null >/dev/null & echo $! > /tmp/c_fault.pid' && sleep 1 && echo \"started, pid $(cat /tmp/c_fault.pid)\""},
         {"on": "qnx", "cmd": "/tmp/fault-probe write /dev/fault_c panic"},
         {"on": "qnx", "cmd": "sleep 1; kill -0 $(cat /tmp/c_fault.pid) 2>/dev/null && echo 'c_fault: still running' || echo 'c_fault: server is gone'"},
         {"on": "qnx", "cmd": "/tmp/fault-probe read /dev/fault_c"},
     ]},

    {"id": "fault-rust", "kind": "term",
     "caption": "In Rust: that client gets EIO, the server is still running, and a second client is served",
     "highlight": [r"errno 5", r"still running", r"read: ok"],
     "cmds": [
         {"on": "qnx", "cmd": "cd /tmp && sh -c './fault_device /dev/fault_rs 2>/dev/null </dev/null >/dev/null & echo $! > /tmp/fault_device.pid' && sleep 1 && echo \"started, pid $(cat /tmp/fault_device.pid)\""},
         {"on": "qnx", "cmd": "/tmp/fault-probe write /dev/fault_rs panic"},
         {"on": "qnx", "cmd": "sleep 1; kill -0 $(cat /tmp/fault_device.pid) 2>/dev/null && echo 'fault_device: still running' || echo 'fault_device: server is gone'"},
         {"on": "qnx", "cmd": "/tmp/fault-probe read /dev/fault_rs"},
     ]},

    {"id": "fault-limits", "kind": "term",
     "caption": "Rust does not contain everything: a stack overflow still kills the service",
     "highlight": [r"errno 3", r"is gone"],
     "cmds": [
         {"on": "qnx", "cmd": "/tmp/fault-probe write /dev/fault_rs stack_overflow"},
         {"on": "qnx", "cmd": "sleep 1; kill -0 $(cat /tmp/fault_device.pid) 2>/dev/null && echo 'fault_device: still running' || echo 'fault_device: server is gone'"},
     ]},

    {"id": "faults", "kind": "card", "seconds": 16,
     "title": "Fault study: 9 bugs x 3 builds, on the target",
     "lines": ["Rust contains 4 of 9: panic, out-of-bounds, unwrap(None), divide by zero",
               "C: the same 4 crash the service or silently return wrong values",
               "Not contained in Rust: stack overflow, infinite loop, unsafe NULL,",
               "overflow in release builds, out of memory (C's malloc check does better)",
               "With panic = \"abort\": 0 of 9 contained",
               "Two runs, 27 of 27 cases identical  -  compare/FAULTS.md"]},

    {"id": "pi4", "kind": "term",
     "caption": "Same tests on QEMU's Raspberry Pi 4 board model (raspi4b, Cortex-A72), QNX Pi 4 BSP startup",
     "highlight": [r"RaspberryPi4B", r"test result: ok", r"errno 5", r"server alive", r"server dead"],
     "cmds": [
         {"on": "mac", "cmd": "pi4/boot-and-run.sh 2>/dev/null | grep -E 'RaspberryPi4B|test result|panic now|server (alive|dead)|QB-PI4 END'"},
     ]},

    {"id": "proof", "kind": "term",
     "caption": "Every claim maps to code and a verbatim output line; a script checks every quote",
     "highlight": [r"overall: PASS", r"0 problems", r"17 passed"],
     "cmds": [
         {"on": "mac", "cmd": "tools/test-on-target.sh 2>&1 | grep -E 'test result|binaries run|overall'"},
         {"on": "mac", "cmd": "python3 -I tools/check-proof.py"},
     ]},

    {"id": "end", "kind": "card", "seconds": 8,
     "title": "qnx-bulkhead",
     "lines": ["MIT licensed  -  verified on QNX OS 8.0 aarch64le under QEMU only",
               "Limits are listed in the README and compare/FAULTS.md",
               "PROOF.md maps every claim to code and on-target output"]},
]
