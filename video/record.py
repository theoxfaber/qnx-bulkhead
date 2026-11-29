"""Record the terminal scenes of video/scenes.py for real.

Each command runs (on the QNX target via phase0/qnx-ssh.sh, or on the Mac) in a
pseudo-terminal; every output chunk is stored with its real time offset in
video/casts/<scene>.json. Nothing is edited; render.py may shorten idle gaps
but never changes text.
Usage (repo root, VM booted): python3 -I video/record.py
"""
import json, os, pty, select, shlex, subprocess, sys, time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from scenes import SCENES, SETUP  # noqa: E402


def run_pty(argv):
    master, slave = pty.openpty()
    t0 = time.monotonic()
    p = subprocess.Popen(argv, stdin=subprocess.DEVNULL, stdout=slave, stderr=slave, close_fds=True)
    os.close(slave)
    chunks = []
    while True:
        r, _, _ = select.select([master], [], [], 0.1)
        if r:
            try:
                data = os.read(master, 4096)
            except OSError:
                data = b""
            if not data:
                break
            chunks.append([round(time.monotonic() - t0, 3), data.decode("utf-8", "replace")])
        elif p.poll() is not None:
            # drain anything left
            try:
                while True:
                    data = os.read(master, 4096)
                    if not data:
                        break
                    chunks.append([round(time.monotonic() - t0, 3), data.decode("utf-8", "replace")])
            except OSError:
                pass
            break
    os.close(master)
    return p.wait(), round(time.monotonic() - t0, 3), chunks


def setup():
    for cmd in SETUP:
        subprocess.run(cmd, shell=True, check=True, stdout=subprocess.DEVNULL)


for scene in SCENES:
    if scene["kind"] != "term":
        continue
    if scene["id"] == "rustecho":
        setup()  # after the boot scene: a reboot empties the target's /tmp
    steps = []
    for c in scene["cmds"]:
        if c["on"] == "qnx":
            argv = ["phase0/qnx-ssh.sh", c["cmd"]]
        else:
            argv = ["bash", "-c", c["cmd"]]
        code, dur, chunks = run_pty(argv)
        steps.append({"on": c["on"], "cmd": c["cmd"], "show": c.get("show", c["cmd"]),
                      "exit": code, "seconds": dur, "output": chunks})
        print(f"[{scene['id']}] exit={code} {dur:6.2f}s  {c.get('show', c['cmd'])}")
    rec = {"scene": scene["id"], "recorded_utc": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
           "steps": steps}
    with open(f"video/casts/{scene['id']}.json", "w") as f:
        json.dump(rec, f, indent=1)
