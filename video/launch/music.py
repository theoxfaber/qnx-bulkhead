"""Original launch track for the qnx-bulkhead video (no samples, no third-party
material): 124 BPM, four-on-the-floor electronic, arranged to the scene grid
in src/timeline.json. Written for this project; free to use with it.

Sections (beats): cold open hits on the three cuts + silent black beat,
title build (filtered), main groove, breakdown under "limits", lift for the
last scenes, final hit + tail.
Usage: uv run --python 3.12 --with numpy --with soundfile python -I music.py
Writes public/audio/music.wav
"""
import json

import numpy as np
import soundfile as sf

SR = 48000
TL = json.load(open("src/timeline.json"))
BPM = TL["bpm"]
BEAT = 60 / BPM
total_beats = sum(s["beats"] for s in TL["scenes"]) + 4  # 4-beat tail
N = int(total_beats * BEAT * SR)
L = np.zeros(N)
R = np.zeros(N)
rng = np.random.default_rng(7)  # fixed seed: deterministic


def at(beat):
    return int(beat * BEAT * SR)


def add(sig, beat, gain=1.0, pan=0.0):
    i = at(beat)
    j = min(N, i + len(sig))
    if i >= N:
        return
    s = sig[: j - i] * gain
    L[i:j] += s * (1 - max(0, pan))
    R[i:j] += s * (1 + min(0, pan))


def env(n, a, d):
    e = np.ones(n)
    a, d = int(a * SR), int(d * SR)
    if a:
        e[:a] = np.linspace(0, 1, a)
    if d:
        e[-d:] *= np.linspace(1, 0, d)
    return e


def kick():
    t = np.arange(int(0.35 * SR)) / SR
    f = 48 + 110 * np.exp(-t * 32)
    ph = 2 * np.pi * np.cumsum(f) / SR
    return np.sin(ph) * np.exp(-t * 9) + 0.25 * np.sin(2 * ph) * np.exp(-t * 30)


def hat(open_=False):
    n = int((0.18 if open_ else 0.05) * SR)
    t = np.arange(n) / SR
    x = rng.standard_normal(n)
    x = np.diff(np.concatenate([[0], x]))  # crude high-pass
    return x * np.exp(-t * (14 if open_ else 70)) * 0.35


def clap():
    n = int(0.25 * SR)
    t = np.arange(n) / SR
    x = rng.standard_normal(n) * (np.exp(-t * 25) + 0.5 * np.exp(-((t - 0.012) * 200) ** 2))
    return np.convolve(x, np.ones(6) / 6, mode="same") * 0.5


def tone(freq, dur, wave="saw", decay=3.0):
    t = np.arange(int(dur * SR)) / SR
    if wave == "saw":
        x = 2 * ((t * freq) % 1) - 1
        x = np.convolve(x, np.ones(18) / 18, mode="same")  # soften
    else:
        x = np.sin(2 * np.pi * freq * t)
    return x * np.exp(-t * decay)


def hz(semi):
    return 440 * 2 ** (semi / 12)


CHORDS = [[-24, -12, -9, -5], [-28, -16, -12, -9], [-21, -9, -5, -2], [-26, -14, -10, -7]]  # Am F C G
ROOTS = [-36, -40, -33, -38]

# scene starts in beats
starts, b = {}, 0
for s in TL["scenes"]:
    starts[s["id"]] = (b, b + s["beats"])
    b += s["beats"]
END = b


def section(name):
    return starts[name]


# --- cold open: three hits on the cuts, silence on the black beat
co0, co1 = section("coldopen")
for k, cut in enumerate(TL["coldopen_cuts_beats"]):
    add(kick(), co0 + cut, 1.0)
    add(tone(hz(-24 + [0, 3, 7][k]), 0.6, "saw", 5), co0 + cut, 0.35)
# silence from the black beat until the title
# --- title: filtered pad build + soft pulse
t0, t1 = section("title")
for beat in range(t0, t1):
    add(hat(), beat + 0.5, 0.35 * (beat - t0) / (t1 - t0))
    if beat % 2 == 0:
        add(kick(), beat, 0.45)
pad_len = (t1 - t0) * BEAT
for semi in CHORDS[0]:
    add(tone(hz(semi), pad_len, "saw", 0.15) * env(int(pad_len * SR), 1.5, 0.5), t0, 0.09)
# riser into the main groove (last 4 beats of title)
n = int(4 * BEAT * SR)
tt = np.arange(n) / SR
riser = rng.standard_normal(n) * np.linspace(0, 1, n) ** 2
riser = np.convolve(riser, np.ones(4) / 4, mode="same") * 0.25
add(riser, t1 - 4)

# --- main groove: problem .. study, and the lift (pi4 .. outro)
groove_spans = [(section("problem")[0], section("study")[1]), (section("pi4")[0], section("outro")[1])]
for g0, g1 in groove_spans:
    for beat in range(g0, g1):
        add(kick(), beat, 0.9)
        add(hat(), beat + 0.5, 0.45, pan=0.2)
        add(hat(), beat + 0.75, 0.18, pan=-0.2)
        if beat % 2 == 1:
            add(clap(), beat, 0.55)
        if beat % 4 == 3:
            add(hat(True), beat + 0.5, 0.3)
        bar = (beat // 4) % 4
        root = ROOTS[bar]
        for off in (0.5, 1.5) if beat % 2 == 0 else (0.5,):
            add(tone(hz(root), 0.22, "saw", 9), beat + off - 0.5 + 0.5, 0.42)  # off-beat bass
        if beat % 4 == 0:
            dur = 4 * BEAT
            for semi in CHORDS[bar]:
                add(tone(hz(semi), dur, "saw", 0.4) * env(int(dur * SR), 0.05, 0.3), beat, 0.07)
# --- breakdown under "limits": pads only + heartbeat kick on 1
l0, l1 = section("limits")
for beat in range(l0, l1, 4):
    bar = ((beat - l0) // 4) % 4
    dur = 4 * BEAT
    for semi in CHORDS[bar]:
        add(tone(hz(semi), dur, "sine", 0.3) * env(int(dur * SR), 0.4, 0.6), beat, 0.16)
    add(kick(), beat, 0.4)
# --- final hit + tail on the outro
o0, o1 = section("outro")
add(kick(), o0, 1.0)
for semi in CHORDS[0] + [0]:
    add(tone(hz(semi), 3.5, "saw", 1.2), o0, 0.12)

# sidechain-ish pump on the grooves (duck everything except kicks slightly on each beat)
pump = np.ones(N)
for g0, g1 in groove_spans:
    for beat in range(g0, g1):
        i = at(beat)
        n = int(0.22 * SR)
        j = min(N, i + n)
        pump[i:j] *= 0.55 + 0.45 * np.linspace(0, 1, j - i)
L *= pump
R *= pump

mix = np.stack([L, R], axis=1)
fade = np.ones(N)
fade[-int(2.0 * SR):] = np.linspace(1, 0, int(2.0 * SR))
mix *= fade[:, None]
mix = mix / np.max(np.abs(mix)) * 10 ** (-3 / 20)
sf.write("public/audio/music.wav", mix.astype(np.float32), SR)
print(f"wrote public/audio/music.wav: {N / SR:.1f}s, {BPM} BPM, {END} beats + tail")
