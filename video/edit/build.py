"""Build the demo edit (video/edit/demo.tsrct) with Tesseract.

Footage: the real terminal recordings rendered by video/term_clip.py
(video/assets/clips/*.mp4); cut points come from their *.events.json.
Graphics: native rect/text layers; fault-study values are exactly those in
compare/FAULTS.md. Sound: procedural accents (tesseract_sound.py) and an
original procedural bed (video/assets/bed.py). Run from video/edit/:
    python3 -I build.py
"""
import json, os, subprocess

TSRCT = os.path.expanduser("~/Library/Application Support/Tesseract/bin/tsrct")
PROJ = "demo.tsrct"
W, H = 1920, 1080
CLIPS = "../assets/clips"
EV = {c: json.load(open(f"{CLIPS}/{c}.events.json")) for c in ["echo", "c", "rust", "stack", "pi4", "proof"]}


def ev(clip, text, kind="out"):
    """Clip time (ms) at which a line starting with `text` first appears."""
    for t, k, x in EV[clip]["events"]:
        if k == kind and x.startswith(text):
            return int(t * 1000)
    raise KeyError((clip, text))


def run(*args):
    r = subprocess.run([TSRCT, *args], capture_output=True, text=True)
    if r.returncode:
        raise SystemExit(f"tsrct {' '.join(args)} failed:\n{r.stdout}\n{r.stderr}")
    return r.stdout


# ---------------------------------------------------------------- palette / type
BG = [0.043, 0.059, 0.078, 1]
PANEL = [0.082, 0.102, 0.133, 1]
LINE = [0.20, 0.24, 0.30, 1]
WHITE = [0.96, 0.97, 0.98, 1]
MUTED = [0.60, 0.65, 0.72, 1]
GREEN = [0.37, 0.82, 0.59, 1]
RED = [1.0, 0.38, 0.38, 1]
AMBER = [1.0, 0.81, 0.33, 1]
BLUE = [0.54, 0.64, 1.0, 1]
DARK_ON = [0.05, 0.06, 0.08, 1]
# Only faces whose family is plain "Inter" resolve correctly in tsrct 0.1.0:
# "Inter ExtraBold"/"Inter SemiBold" silently fell back to Inter Regular.
F_XB = ("Inter", "Bold")
F_B = ("Inter", "Bold")
F_SB = ("Inter", "Bold")
F_R = ("Inter", "Regular")
F_MONO = ("JetBrains Mono", "Regular")  # the Bold face reported missing_fonts

# ---------------------------------------------------------------- layer helpers
_next = [1]
actions = []  # keyframe actions applied after commit


def nid():
    _next[0] += 1
    return _next[0]


def tr(x, y, s=100, op=100):
    return {"anchorPoint": [0, 0], "position": [x, y], "scale": [s, s], "rotation": 0, "opacity": op}


def rect(name, start, dur, x, y, w, h, color, radius=0.0):
    return {"type": "Rect", "id": nid(), "name": name, "blendMode": "normal",
            "activeRange": {"start": start, "duration": dur}, "transform": tr(x, y),
            "rect": {"size": [w, h], "fillColor": color, "roundness": radius}}


def text(name, start, dur, x, y, w, h, s, font, size, color, just="left", valign="top", tracking=0):
    return {"type": "Text", "id": nid(), "name": name, "blendMode": "normal",
            "activeRange": {"start": start, "duration": dur}, "transform": tr(x, y),
            "sourceText": {"text": s, "fontFamily": font[0], "fontStyle": font[1], "fontSize": size,
                           "fillColor": color, "strokeWidth": 0, "justification": just,
                           "boxText": True, "boxPosition": [0, 0], "boxSize": [w, h],
                           "verticalAlign": valign, "tracking": tracking}}


def video(name, clip, start, dur, src, x, y, scale=100):
    return {"type": "Video", "id": nid(), "name": name, "blendMode": "normal",
            "activeRange": {"start": start, "duration": dur},
            "sourceRange": {"start": src, "duration": dur},
            "sourceIntrinsicDuration": int(EV[clip]["duration"] * 1000) - 34,
            "volume": None, "cornerRadius": 0.03, "transform": tr(x, y, scale),
            "source": {"assetId": f"clip-{clip}", "fit": "none"}}


def group(name, start, dur, layers):
    """`layers` are listed back-to-front (later = in front); Tesseract's
    layers[0] is frontmost, so the list is reversed here."""
    for l in layers:
        l["parent"] = None
    return {"type": "Group", "id": nid(), "name": name, "blendMode": "normal",
            "activeRange": {"start": start, "duration": dur}, "transform": tr(0, 0),
            "layers": list(reversed(layers))}


def audio(name, asset, start, dur, volume, src=0, intrinsic=None):
    return {"type": "Audio", "id": nid(), "name": name, "windowMs": dur,
            "activeRange": {"start": start, "duration": dur},
            "sourceRange": {"start": src, "duration": dur},
            "sourceIntrinsicDuration": intrinsic or dur, "source": {"assetId": asset},
            "volume": volume, "captionsEnabled": False}


def reveal(layer, dist=24, ms=320):
    """Fade in and rise `dist` px over `ms` at the layer's own start."""
    lid, y = layer["id"], layer["transform"]["position"][1]
    ease = {"type": "cubicBezier", "x1": 0.2, "y1": 0, "x2": 0.2, "y2": 1}
    actions.append({"type": "setFxPropertyKeyframes", "compositionId": "main",
                    "property": {"layerId": lid, "propertyType": "opacity"},
                    "keyframes": [
                        {"id": f"op-in-{lid}", "layerTime": 0, "value": {"type": "float", "value": 0}, "easing": {"type": "linear"}},
                        {"id": f"op-on-{lid}", "layerTime": ms, "value": {"type": "float", "value": 100}, "easing": ease}]})
    if dist:
        actions.append({"type": "setFxPropertyKeyframes", "compositionId": "main",
                        "property": {"layerId": lid, "propertyType": "positionY"},
                        "keyframes": [
                            {"id": f"py-in-{lid}", "layerTime": 0, "value": {"type": "float", "value": y + dist}, "easing": {"type": "linear"}},
                            {"id": f"py-on-{lid}", "layerTime": ms, "value": {"type": "float", "value": y}, "easing": ease}]})
    return layer


def grow_x(layer, ms=450):
    """Animate a rect's width from 0 to its size (a line drawing on)."""
    lid, (w, h) = layer["id"], layer["rect"]["size"]
    ease = {"type": "cubicBezier", "x1": 0.3, "y1": 0, "x2": 0.2, "y2": 1}
    actions.append({"type": "setFxPropertyKeyframes", "compositionId": "main",
                    "property": {"layerId": lid, "propertyType": "rectSize"},
                    "keyframes": [
                        {"id": f"rs-in-{lid}", "layerTime": 0, "value": {"type": "vector2", "value": [0, h]}, "easing": {"type": "linear"}},
                        {"id": f"rs-on-{lid}", "layerTime": ms, "value": {"type": "vector2", "value": [w, h]}, "easing": ease}]})
    return layer


def kicker(s, dur, x=96, y=72):
    return reveal(text("Kicker", 0, dur, x, y, 1700, 40, s.upper(), F_SB, 24, GREEN, tracking=120), dist=12)


def headline(s, dur, x=96, y=112, w=1728, size=58, start=150, color=WHITE):
    return reveal(text("Headline", start, dur - start, x, y, w, 160, s, F_XB, size, color))


def footnote(dur, s="Real terminal recording on the QNX target. Long waits shortened."):
    return text("Footnote", 0, dur, 96, 1030, 1728, 30, s, F_R, 20, MUTED)


def chip(name, start, dur, x, y, w, h, s, fill, fg=DARK_ON, size=30, font=F_B):
    r = reveal(rect(name + " bg", start, dur, x, y, w, h, fill, 12), dist=0, ms=220)
    # verticalAlign "center" sits a little high for single short lines; nudge by ~10% of the size
    t = reveal(text(name, start, dur, x, y + round(size * 0.12), w, h, s, font, size, fg, just="center", valign="center"), dist=0, ms=220)
    return [r, t]  # back-to-front: background, then label


# ---------------------------------------------------------------- scenes
scenes, sfx = [], []
T = 0

# 1 - HOOK: the result first. Same bug, C vs Rust, both clips aligned on the faulting write.
d = 7200
c_in, r_in = ev("c", "fault-probe write", "cmd") - 250, ev("rust", "fault-probe write", "cmd") - 250
c_gone = ev("c", "c_fault: server is gone") - c_in
r_alive = ev("rust", "fault_device: still running") - r_in
L = [
    headline("Same bug in the device code. One write triggers it.", d, y=70, size=52, start=0),
    text("C label", 0, d, 96, 200, 828, 40, "C  (c_fault.c)", F_SB, 28, RED),
    text("Rust label", 0, d, 996, 200, 828, 40, "Rust  (qnx-bulkhead)", F_SB, 28, GREEN),
    video("C footage", "c", 0, d, c_in, 96, 250, 92),
    video("Rust footage", "rust", 0, d, r_in, 996, 250, 92),
    *chip("C verdict", c_gone + 150, d - c_gone - 150, 96, 790, 828, 76, "Service gone. Every client loses it.", RED),
    *chip("Rust verdict", r_alive + 150, d - r_alive - 150, 996, 790, 828, 76, "One request fails. Service keeps serving.", GREEN),
    reveal(text("Hook line", 5600, d - 5600, 96, 912, 1728, 60, "Can a QNX service survive a bug in its device code?", F_SB, 36, WHITE, just="center")),
    footnote(d),
]
scenes.append(group("01 Hook", T, d, L))
sfx += [("soft-impact", T + c_gone - 60, 0.55), ("soft-pop", T + r_alive + 150, 0.35)]
T += d

# 2 - THE PROBLEM: clients -> one QNX service -> device code; a bug takes the service away.
d = 12500
bug_t, down_t = 4200, 5000
L = [kicker("The problem", d), headline("In a car or a factory controller, many programs share one QNX service.", d, size=52)]
clients = ["dashboard", "data logger", "controller"]
for i, name in enumerate(clients):
    y = 420 + i * 150
    L += chip(f"Client {name}", 600 + i * 180, d, 120, y, 320, 84, name, PANEL, fg=WHITE, size=30, font=F_SB)
    L.append(grow_x(rect(f"Link {i}", 1000 + i * 120, d, 440, y + 40, 330, 4, LINE)))
    L.append(reveal(rect(f"Link {i} broken", down_t + 200, d, 440, y + 40, 330, 4, RED), dist=0, ms=200))
    L.append(reveal(text(f"Lost {i}", down_t + 600 + i * 120, d, 120, y + 90, 320, 36, "loses /dev/sensor", F_SB, 22, RED, just="center"), dist=8))
L += [
    reveal(rect("Service box", 1500, d, 770, 420, 460, 384, PANEL, 16), dist=0),
    reveal(text("Service title", 1500, d, 770, 560, 460, 50, "QNX resource manager", F_B, 32, WHITE, just="center"), dist=0),
    reveal(text("Service path", 1600, d, 770, 610, 460, 50, "/dev/sensor", F_MONO, 30, GREEN, just="center"), dist=0),
    grow_x(rect("Link dev", 2000, d, 1230, 610, 160, 4, LINE)),
    reveal(rect("Device box", 2200, d, 1390, 512, 400, 200, PANEL, 16), dist=0),
    reveal(text("Device title", 2200, d, 1390, 560, 400, 50, "device code", F_B, 32, WHITE, just="center"), dist=0),
    *chip("Bug", bug_t, d, 1500, 625, 180, 56, "a bug", RED, size=26),
    reveal(rect("Service down", down_t, d, 770, 420, 460, 384, [0.55, 0.12, 0.14, 1], 16), dist=0, ms=180),
    reveal(text("Service down text", down_t, d, 770, 580, 460, 60, "process exits", F_XB, 40, WHITE, just="center"), dist=0, ms=180),
    reveal(text("Isolation", 7400, d, 96, 900, 1728, 50, "QNX keeps the rest of the system running. But every client of that service loses it.", F_SB, 34, MUTED, just="center")),
    reveal(text("Question", 9600, d, 96, 960, 1728, 60, "Could the service fail just the one bad request instead?", F_XB, 40, GREEN, just="center")),
]
scenes.append(group("02 Problem", T, d, L))
sfx += [("soft-pop", T + bug_t, 0.35), ("soft-impact", T + down_t, 0.5)]
T += d

# 3 - WHAT WE BUILT: a resource manager in Rust, used from the QNX shell.
d = 14000
e_echo = ev("echo", "echo 'hello from rust'", "cmd")
e_perm = ev("echo", "sh: cannot create")
L = [
    kicker("What we built", d),
    headline("qnx-bulkhead: QNX resource managers in safe Rust", d, size=52),
    video("Echo footage", "echo", 300, d - 300, 0, 96, 240, 82),
    reveal(rect("Note 1 rule", 300 + e_echo, d, 1450, 330, 4, 150, GREEN), dist=0),
    reveal(text("Note 1", 300 + e_echo, d, 1474, 320, 380, 200, "Ordinary shell commands become QNX messages, answered by Rust code.", F_SB, 30, WHITE)),
    reveal(rect("Note 2 rule", 300 + e_perm, d, 1450, 650, 4, 150, AMBER), dist=0),
    reveal(text("Note 2", 300 + e_perm, d, 1474, 640, 380, 200, "QNX's own permission checks still apply.", F_SB, 30, WHITE)),
    footnote(d),
]
scenes.append(group("03 What we built", T, d, L))
sfx += [("dry-click", T + 300 + e_echo, 0.3), ("dry-click", T + 300 + e_perm, 0.3)]
T += d

# 4 - FAULT STUDY: 9 one-line bugs x 3 builds, measured on the target (values from compare/FAULTS.md).
d = 21000
FAULTS = [  # (label, C, Rust, Rust panic=abort)
    ("explicit panic (C: assert)", "lost", "contained", "lost"),
    ("out-of-bounds index", "undetected", "contained", "lost"),
    ("unwrap on None (C: NULL use)", "lost", "contained", "lost"),
    ("divide by zero", "undetected", "contained", "lost"),
    ("integer overflow (release)", "undetected", "undetected", "undetected"),
    ("stack overflow", "lost", "lost", "lost"),
    ("infinite loop", "hung", "hung", "hung"),
    ("NULL deref (Rust: unsafe)", "lost", "lost", "lost"),
    ("out of memory", "contained", "lost", "lost"),
]
STYLE = {"contained": (GREEN, "contained"), "undetected": (AMBER, "wrong result, no error"),
         "hung": (BLUE, "hung"), "lost": (RED, "service lost")}
COLS = [("C", 640), ("Rust", 1060), ("Rust, panic = \"abort\"", 1480)]
L = [kicker("Fault study: 9 bugs x 3 builds, measured on the target", d),
     headline("Which bugs stay inside one request?", d, size=52)]
for name, x in COLS:
    L.append(reveal(text(f"Col {name}", 600, d, x, 230, 380, 40, name, F_B, 28, WHITE, just="center"), dist=0))
for i, row in enumerate(FAULTS):
    y, t0 = 285 + i * 64, 900 + i * 260
    L.append(reveal(text(f"Fault {i}", t0, d, 96, y + 8, 520, 40, row[0], F_SB, 26, WHITE), dist=10))
    for j, (_, x) in enumerate(COLS):
        color, label = STYLE[row[1 + j]]
        L += chip(f"Cell {i}-{j}", t0 + 80 + j * 60, d, x, y, 380, 52, label, color, size=22, font=F_SB)
tot_t = 900 + 9 * 260 + 700
L += [
    reveal(text("Totals", tot_t, d, 96, 885, 520, 44, "Contained", F_XB, 30, WHITE), dist=8),
    *chip("Tot C", tot_t + 100, d, 640, 878, 380, 56, "1 of 9", PANEL, fg=WHITE, size=30, font=F_XB),
    *chip("Tot R", tot_t + 200, d, 1060, 878, 380, 56, "4 of 9", GREEN, size=30, font=F_XB),
    *chip("Tot A", tot_t + 300, d, 1480, 878, 380, 56, "0 of 9", PANEL, fg=WHITE, size=30, font=F_XB),
    reveal(text("Study note", tot_t + 1800, d, 96, 960, 1728, 80,
                "Rust turns panics into an I/O error for that one client. It does not help with stack overflow, infinite loops, unsafe code, release-build overflow or out of memory. Two full runs, identical results.",
                F_R, 26, MUTED, just="center")),
]
scenes.append(group("04 Fault study", T, d, L))
sfx += [("air-whoosh", T + 700, 0.25), ("soft-pop", T + tot_t + 200, 0.4)]
T += d

# 5 - WHERE RUST DOES NOT HELP: stack overflow kills the Rust service.
d = 10500
s_gone = ev("stack", "fault_device: server is gone")
L = [
    kicker("Where Rust does not help", d),
    headline("A stack overflow still takes the Rust service down.", d, size=52),
    video("Stack footage", "stack", 300, d - 300, 0, 96, 260, 100),
    reveal(text("Advice", 300 + s_gone + 700, d, 96, 660, 1728, 200,
                "What a real service does about it: bound recursion and size the stack, watchdog loops from outside, use fallible allocation (try_reserve), and turn on overflow-checks in release builds.",
                F_SB, 32, WHITE)),
    footnote(d),
]
scenes.append(group("05 Limits", T, d, L))
sfx += [("downlifter", T + 300 + s_gone, 0.4)]
T += d

# 6 - SAME TESTS ON QEMU'S RASPBERRY PI 4 BOARD MODEL
d = 10000
p_out = ev("pi4", "QNX localhost")
L = [
    kicker("Same tests, another board model", d),
    headline("Also on QEMU's Raspberry Pi 4 board model (Cortex-A72)", d, size=52),
    video("Pi4 footage", "pi4", 300, d - 300, 0, 120, 300, 100),
    reveal(text("Pi4 note", 300 + p_out + 600, d, 96, 820, 1728, 90,
                "QNX 8.0 booted with the startup program from QNX's open-source Pi 4 BSP. An emulated board model, not hardware.",
                F_SB, 30, MUTED, just="center")),
    footnote(d),
]
scenes.append(group("06 Pi 4 board model", T, d, L))
sfx += [("dry-click", T + 300 + p_out, 0.3)]
T += d

# 7 - PROOF
d = 9500
q_t = ev("proof", "65 quotes checked")
L = [
    kicker("Evidence", d),
    headline("Every claim maps to code and a verbatim line of on-target output.", d, size=52),
    video("Proof footage", "proof", 300, d - 300, 0, 120, 320, 100),
    reveal(text("Proof note", 300 + q_t + 500, d, 96, 800, 1728, 60,
                "PROOF.md quotes the output; a script checks every quote.", F_SB, 32, MUTED, just="center")),
    footnote(d),
]
scenes.append(group("07 Proof", T, d, L))
sfx += [("clear-ping", T + 300 + q_t, 0.35)]
T += d

# 8 - END
d = 8000
L = [
    reveal(text("End title", 200, d, 96, 330, 1728, 130, "qnx-bulkhead", F_XB, 110, WHITE, just="center"), dist=30, ms=450),
    reveal(text("End sub", 600, d, 96, 480, 1728, 60, "Safe Rust resource managers for QNX OS 8.0 on ARM", F_SB, 40, GREEN, just="center")),
    reveal(text("End facts", 1100, d, 96, 580, 1728, 120,
                "MIT licensed. Verified on QNX 8.0 aarch64le under QEMU.\nLimits are listed in compare/FAULTS.md. Evidence in PROOF.md.",
                F_R, 30, MUTED, just="center")),
]
scenes.append(group("08 End", T, d, L))
sfx += [("soft-impact", T + 250, 0.3)]
T += d

TOTAL = T

# ---------------------------------------------------------------- document
if os.path.exists(PROJ):
    os.remove(PROJ)
run("project", "create", "--project", PROJ)
for c in EV:
    run("project", "import-video", "--project", PROJ, "--file", f"{CLIPS}/{c}.mp4", "--asset-id", f"clip-{c}")
for f in ["Inter-Bold", "Inter-Regular", "JetBrainsMono-Regular"]:
    run("project", "import-font", "--project", PROJ, "--file", f"../assets/fonts/{f}.ttf")
SFX_DIR = ".tesseract-work/sfx"
for name in sorted({s for s, _, _ in sfx}):
    run("project", "import-asset", "--project", PROJ, "--file", f"{SFX_DIR}/{name}.wav", "--asset-id", f"sfx-{name}", "--kind", "audio")
# the bed is generated at exactly the edit's length so its fade-out ends with the video
subprocess.run(["uv", "run", "--quiet", "--python", "3.12", "--with", "numpy", "--with", "soundfile",
                "python", "-I", "../assets/bed.py", f"{TOTAL / 1000:.3f}", ".tesseract-work/bed.wav"], check=True)
run("project", "import-asset", "--project", PROJ, "--file", ".tesseract-work/bed.wav", "--asset-id", "bed", "--kind", "audio")

import wave
def wav_ms(path):
    with wave.open(path) as w:
        return int(w.getnframes() * 1000 / w.getframerate())

MIX = 3.5  # overall gain: measured -32.3 LUFS at 1.0; target about -20 LUFS without voice
audio_layers = [audio("Music bed (procedural)", "bed", 0, TOTAL, 0.16 * MIX, intrinsic=wav_ms(".tesseract-work/bed.wav"))]
for k, (name, t, vol) in enumerate(sfx):
    n = wav_ms(f"{SFX_DIR}/{name}.wav")
    audio_layers.append(audio(f"SFX {name} {k}", f"sfx-{name}", max(0, t), n, vol * MIX, intrinsic=n))

background = rect("Background", 0, TOTAL, 0, 0, W, H, BG)
layers = audio_layers + scenes[::-1] + [background]
layers = [audio_layers[0]] + audio_layers[1:] + list(reversed(scenes)) + [background]

run("project", "checkout", "--project", PROJ, "--output", ".tesseract-work/editable.json")
doc = json.load(open(".tesseract-work/editable.json"))
doc["dimensions"] = {"width": W, "height": H}
doc["duration"] = TOTAL / 1000
doc["composition"]["layers"] = layers
json.dump(doc, open(".tesseract-work/editable.json", "w"), indent=1)
run("project", "commit", "--project", PROJ, "--file", ".tesseract-work/editable.json")
json.dump(actions, open(".tesseract-work/edits.json", "w"), indent=1)
run("project", "apply", "--project", PROJ, "--actions", ".tesseract-work/edits.json")

starts, t = [], 0
for g in scenes:
    starts.append((g["name"], g["activeRange"]["start"], g["activeRange"]["duration"]))
with open("timeline.txt", "w") as f:
    for n, s, du in starts:
        f.write(f"{s/1000:6.1f}s - {(s+du)/1000:6.1f}s  {n}\n")
    f.write(f"total {TOTAL/1000:.1f}s\n")
print(open("timeline.txt").read())
print(f"{len(actions)} keyframe actions, {len(sfx)} sound cues")
