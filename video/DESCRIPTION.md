# YouTube description (prepared, not uploaded)

**Title:** qnx-bulkhead: can a QNX service survive a bug in its device code? (Rust on QNX OS 8.0, ARM)

**Description:**

When the software behind a device in a car or a factory controller has a bug,
the whole service it provides can go down with it. We wrote the same small QNX
8.0 device service in C and in Rust, injected nine common bugs, and measured
what happened. In Rust, four of them (a panic, an out-of-bounds access, a
missing value, a divide-by-zero) failed only the one request that hit them and
the service kept running, while in C the same bugs crashed the service or
silently returned wrong answers. Rust did not help with stack overflows,
infinite loops, unsafe code, integer overflow in release builds or running out
of memory, and we report those just as plainly.

What you see:
- 0:00 the same deliberate bug in a C and a Rust QNX device service, side by side
- 0:07 why it matters: one QNX service, many clients
- 0:20 a resource manager written in Rust, used from the QNX shell
- 0:34 fault study: 9 bugs x 3 builds, measured on QNX 8.0 (losses included)
- 0:55 where Rust does not help: a stack overflow
- 1:05 the same tests on QEMU's Raspberry Pi 4 board model
- 1:15 the on-target test run and the proof checker

Code: <repository link, once public> (MIT). Evidence for every claim:
PROOF.md. Full fault study: compare/FAULTS.md.

Built for the QNX Global Hackathon 2026. Emulated targets only (QEMU); no
hardware and no performance measurements.

---

## Production notes (for you; not for the YouTube description)

- **Editing:** built with the Tesseract video engine (local `tsrct` 0.1.0, via
  the installed tesseract-video skill). `video/edit/build.py` creates the
  editable project `video/edit/demo.tsrct` and `video/edit/qnx-bulkhead-demo.mp4`.
- **Footage:** `video/record.py` ran every command for real and stored each
  output chunk with its real time offset (`video/casts/*.json`).
  `video/term_clip.py` renders those recordings as terminal clips. Text is
  exactly the recorded text; idle gaps over 0.6 s are shortened (an on-screen
  footnote says so) and commands are shown being typed. Target commands ran
  from `/tmp/qb` with that folder on `PATH`; `qb-start`/`qb-alive` are the two
  small helpers in `video/target/`.
- **Graphics:** native Tesseract text and shapes. The fault-study grid uses
  exactly the verdicts in `compare/FAULTS.md`.
- **Length:** 1:33 (`video/edit/timeline.txt`); rules require under 3:00.
- **Audio:** an original procedural music bed (`video/assets/bed.py`, written
  for this project, no samples) and procedural accents from the skill's
  `tesseract_sound.py` (synthesised, no samples). No voice: record your own from
  `video/VOICEOVER.md`, or publish captions-only. Mix measured at
  −21.4 LUFS integrated, −4.6 dBTP true peak.
- **Voice model: not used.** The installed Kokoro model's weights are
  Apache-2.0 and `kokoro-onnx` is MIT. But the model card says training used
  synthetic audio from closed commercial TTS providers, and many voice names
  match those providers' stock voices (some based on real voice actors). That
  last part is an inference from names, not documented. Because "not cloned
  from a real person" couldn't be confirmed, no synthetic voice is used.
- **Fonts:** Inter (rsms/inter v4.1) and JetBrains Mono (v2.304), both SIL
  Open Font License 1.1; licence texts in `video/assets/fonts/`.
- **No logos.** QNX, QEMU, Rust and Raspberry Pi appear only as words
  describing what is shown; check the rules' trademark clause if in doubt.
- **Not uploaded.** File: `video/edit/qnx-bulkhead-demo.mp4` (git-ignored, rebuildable).
