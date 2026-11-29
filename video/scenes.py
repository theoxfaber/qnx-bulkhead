"""Terminal clips recorded for the demo video (video/record.py).

Every command is executed for real. Target ("qnx") commands run on the QNX
8.0 aarch64le VM over ssh, from /tmp/qb with /tmp/qb on PATH (the demo
binaries and the two helpers in video/target/ are copied there first);
"mac" commands run on the Mac in the repo root. The recordings keep real
output and real timings; the edit (video/edit/) places them.
"""

QB_PREFIX = "cd /tmp/qb && PATH=/tmp/qb:$PATH && "

SETUP = [
    "phase0/qnx-ssh.sh 'slay -f rustecho c_fault fault_device >/dev/null 2>&1; sleep 1; "
    "cd /tmp && rm -rf qb rustecho fault_device c_fault fault-probe qb-start qb-alive; mkdir /tmp/qb'",
    "phase0/qnx-ssh.sh --put target/aarch64-unknown-qnx/release/examples/rustecho "
    "target/aarch64-unknown-qnx/release/examples/fault_device phase0/out/c_fault "
    "phase0/out/fault-probe video/target/qb-start video/target/qb-alive",
    "phase0/qnx-ssh.sh 'cd /tmp && mv rustecho fault_device c_fault fault-probe qb-start qb-alive /tmp/qb/'",
]

SCENES = [
    {"id": "echo", "kind": "term", "cmds": [
        {"on": "qnx", "cmd": "uname -sm"},
        {"on": "qnx", "cmd": "qb-start rustecho"},
        {"on": "qnx", "cmd": "echo 'hello from rust' > /dev/rustecho"},
        {"on": "qnx", "cmd": "echo 'second line' >> /dev/rustecho"},
        {"on": "qnx", "cmd": "cat /dev/rustecho"},
        {"on": "qnx", "cmd": "on -u qnxuser sh -c 'echo intruder > /dev/rustecho'"},
    ]},
    {"id": "c", "kind": "term", "cmds": [
        {"on": "qnx", "cmd": "qb-start c_fault /dev/fault_c"},
        {"on": "qnx", "cmd": "fault-probe write /dev/fault_c panic"},
        {"on": "qnx", "cmd": "qb-alive c_fault"},
        {"on": "qnx", "cmd": "fault-probe read /dev/fault_c"},
    ]},
    {"id": "rust", "kind": "term", "cmds": [
        {"on": "qnx", "cmd": "qb-start fault_device /dev/fault_rs"},
        {"on": "qnx", "cmd": "fault-probe write /dev/fault_rs panic"},
        {"on": "qnx", "cmd": "qb-alive fault_device"},
        {"on": "qnx", "cmd": "fault-probe read /dev/fault_rs"},
    ]},
    {"id": "stack", "kind": "term", "cmds": [
        {"on": "qnx", "cmd": "fault-probe write /dev/fault_rs stack_overflow"},
        {"on": "qnx", "cmd": "qb-alive fault_device"},
    ]},
    {"id": "pi4", "kind": "term", "cmds": [
        {"on": "mac", "cmd": "pi4/boot-and-run.sh 2>/dev/null | grep -E 'RaspberryPi4B|test result|panic now|server (alive|dead)'"},
    ]},
    {"id": "proof", "kind": "term", "cmds": [
        {"on": "mac", "cmd": "tools/test-on-target.sh 2>&1 | grep -E 'test result|overall'"},
        {"on": "mac", "cmd": "python3 -I tools/check-proof.py"},
    ]},
]
