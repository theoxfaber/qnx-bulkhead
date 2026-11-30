"""Voiceover lines for the launch video, rendered locally with Kokoro
(kokoro-onnx, Apache-2.0 model; voice af_heart; the user chose this voice
knowing its training-data provenance is undocumented). Each line says only
what the footage shows or the repo's evidence proves.
Usage: uv run --python 3.12 --with kokoro-onnx --with soundfile python -I vo.py <kokoro_dir>
Writes public/audio/vo/<id>.wav and src/vo.json (durations in seconds).
"""
import json, sys
import numpy as np
import soundfile as sf
from kokoro_onnx import Kokoro

LINES = [
    ("title", "Meet qnx-bulkhead. Safe Rust services for QNX OS 8.0."),
    ("problem", "In a car or a factory, many programs share one QNX service. If its device code crashes, every one of them loses it."),
    ("compare", "Here is the same bug, in C and in Rust. In C, the service is gone. In Rust, that one request fails, and the service keeps serving."),
    ("built", "qnx-bulkhead turns a Rust type into a real device file. Ordinary shell commands become QNX messages, and QNX's own permissions still apply."),
    ("study", "We measured nine bugs on the target, in three builds. C contained one. Rust contained four. Built with panic set to abort: none."),
    ("limits", "Rust is not magic. Stack overflows, infinite loops, unsafe code and running out of memory still take a service down. We publish those too."),
    ("pi4", "And the same tests pass on QEMU's Raspberry Pi 4 board model."),
    ("proof", "Every claim links to code and to real output, and a script checks every quote."),
    ("outro", "qnx-bulkhead. Open source. MIT licensed."),
]
k = Kokoro(f"{sys.argv[1]}/kokoro-v1.0.onnx", f"{sys.argv[1]}/voices-v1.0.bin")
out = {}
def spoken(text):
    """Phonetic spelling for the speech engine; captions keep the real text."""
    return (text.replace("qnx-bulkhead", "Q N X bulkhead").replace("QNX's", "Q N X's")
            .replace("QNX", "Q N X").replace("OS 8.0", "O S eight point oh"))


for key, text in LINES:
    s, sr = k.create(spoken(text), voice="af_heart", speed=1.0, lang="en-us")
    idx = np.where(np.abs(s) > 0.01)[0]
    s = s[max(idx[0] - int(0.03 * sr), 0): idx[-1] + int(0.12 * sr)]
    sf.write(f"public/audio/vo/{key}.wav", s, sr)
    out[key] = {"text": text, "seconds": round(len(s) / sr, 3)}
    print(f"{key:8} {len(s)/sr:5.2f}s  {text}")
json.dump(out, open("src/vo.json", "w"), indent=1)
