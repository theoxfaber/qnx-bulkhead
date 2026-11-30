"""Word timestamps for each VO line via local faster-whisper (base.en), used
only to time visuals to the spoken words. Writes src/vo_words.json.
Usage: uv run --python 3.12 --with faster-whisper --with soundfile --with scipy python -I vo_words.py
"""
import json
from faster_whisper import WhisperModel
import numpy as np, soundfile as sf
from math import gcd
from scipy.signal import resample_poly

vo = json.load(open("src/vo.json"))
m = WhisperModel("base.en", device="cpu", compute_type="int8")
out = {}
for lid in vo:
    x, sr = sf.read(f"public/audio/vo/{lid}.wav", dtype="float32")
    if x.ndim > 1: x = x.mean(1)
    g = gcd(16000, sr)
    x = resample_poly(x, 16000 // g, sr // g).astype(np.float32)
    segs, _ = m.transcribe(x, word_timestamps=True, beam_size=5)
    words = [{"w": w.word.strip(), "t": round(w.start, 2), "e": round(w.end, 2)} for s in segs for w in s.words]
    out[lid] = words
    print(lid, " ".join(f"{w['w']}@{w['t']}" for w in words))
json.dump(out, open("src/vo_words.json", "w"), indent=1)
