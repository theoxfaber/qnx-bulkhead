"""Original procedural music bed for the demo video (no samples, no third-party
material): a slow four-chord pad (Am - F - C - G, 6 s per chord) with soft
attack/release, a gentle low pulse, and a fade in/out. Written for this
project; free to use with it.

Usage: uv run --python 3.12 --with numpy --with soundfile python -I video/assets/bed.py <seconds> <out.wav>
"""
import sys

import numpy as np
import soundfile as sf

SR = 48000
dur = float(sys.argv[1])
out = sys.argv[2]
t = np.arange(int(dur * SR)) / SR

A4 = 440.0
def hz(semi):  # semitones from A4
    return A4 * 2 ** (semi / 12)

# chord tones (semitones from A4), voiced low and soft
CHORDS = [
    [-24, -12, -9, -5, 0],    # A minor: A2 A3 C4 E4 A4
    [-28, -16, -12, -9, -4],  # F major: F2 F3 A3 C4 F4
    [-21, -9, -5, -2, 3],     # C major: C3 C4 E4 G4 C5
    [-26, -14, -10, -7, -2],  # G major: G2 G3 B3 D4 G4
]
CHORD_S = 6.0
pad = np.zeros_like(t)
for start in np.arange(0, dur, CHORD_S):
    chord = CHORDS[int(start / CHORD_S) % len(CHORDS)]
    seg = (t >= start) & (t < start + CHORD_S + 2.0)  # overlap for crossfade
    tt = t[seg] - start
    env = np.minimum(1, tt / 2.0) * np.clip((CHORD_S + 2.0 - tt) / 2.0, 0, 1)
    for i, semi in enumerate(chord):
        f = hz(semi)
        detune = 1 + 0.0015 * (i - 2)
        wave = (np.sin(2 * np.pi * f * detune * tt) + 0.25 * np.sin(2 * np.pi * 2 * f * tt + i))
        pad[seg] += wave * env * (0.9 if i == 0 else 0.5)

# slow tremolo + soft low pulse every 1.5 s
pad *= 0.85 + 0.15 * np.sin(2 * np.pi * 0.11 * t)
pulse = np.zeros_like(t)
for start in np.arange(0, dur, 1.5):
    seg = (t >= start) & (t < start + 0.9)
    tt = t[seg] - start
    pulse[seg] += np.sin(2 * np.pi * 55 * tt) * np.exp(-tt * 6) * 0.6
mix = pad + pulse

# simple one-pole low-pass to soften
alpha = 0.08
y = np.empty_like(mix)
acc = 0.0
for i in range(len(mix)):
    acc += alpha * (mix[i] - acc)
    y[i] = acc

fade = np.minimum(1, t / 3.0) * np.clip((dur - t) / 4.0, 0, 1)
y *= fade
y = y / np.max(np.abs(y)) * 10 ** (-6 / 20)  # peak -6 dBFS; mixed down in the edit
stereo = np.stack([y, np.roll(y, int(0.012 * SR))], axis=1)  # slight width
sf.write(out, stereo, SR)
print(f"wrote {out}: {dur:.1f}s, {SR} Hz stereo")
