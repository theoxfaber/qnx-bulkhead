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

What you see (launch cut, 1:21):
- 0:00 the same deliberate bug in a C and a Rust QNX device service
- 0:12 why it matters: one QNX service, many clients
- 0:21 the same bug side by side, recorded on QNX OS 8.0
- 0:31 a resource manager written in Rust, used from the QNX shell
- 0:43 fault study: 9 bugs x 3 builds, measured on the target (losses included)
- 0:53 where Rust does not help
- 1:04 the same tests on QEMU's Raspberry Pi 4 board model
- 1:09 PROOF.md and the quote checker

Voiceover: synthetic voice (Kokoro-82M, voice "af_heart", Apache-2.0 model,
run locally with kokoro-onnx, MIT). Music: original, made for this video.
Sound effects: CC0 recordings from Freesound (list below).

Code: https://github.com/theoxfaber/qnx-bulkhead (MIT). Evidence for every claim:
PROOF.md. Full fault study: compare/FAULTS.md.

Built for the QNX Global Hackathon 2026. Emulated targets only (QEMU); no
hardware and no performance measurements.

---

## Production notes: launch cut (`video/launch/`, the video to submit)

- **File:** `video/launch/out/qnx-bulkhead-launch.mp4`, 1:21.4, 1920×1080, 30 fps,
  H.264 + AAC 320k. Git-ignored and rebuildable with `video/launch/build.sh`.
  **Not uploaded.**
- **Tools:** Remotion 4.0.484 (free licence for individuals) plus shot components
  from the video-shotcraft agent skill (Apache-2.0, modified; credits and change list in
  `video/launch/src/shots/README.md`), and patterns from the official `remotion-dev/skills`.
- **Footage:** the terminal footage is the same real recordings as the first cut
  (`video/casts/*.json` → `video/term_clip.py`). The 3D terminal scene and the proof
  document draw their text from those recordings and from PROOF.md. Nothing is hand-typed.
  The fault-study cards use exactly the verdicts in `compare/FAULTS.md`. PROOF quote
  counts per section are computed with the checker's parsing (total 65).
- **Voiceover:** Kokoro-82M (weights Apache-2.0) via `kokoro-onnx` (MIT), voice
  `af_heart`, generated locally by `video/launch/vo.py` (script in that file). The
  model card says training used synthetic audio from commercial TTS providers. The
  voice's provenance isn't documented, and you chose to accept that. It is not a clone
  of your voice or anyone else's that we know of. Phonetic respellings ("Q N X") only
  change pronunciation, not wording. Word timings for syncing visuals come from a local
  Whisper model (faster-whisper `base.en`, MIT), used only for timing, never for text
  shown on screen.
- **Music:** original 124 BPM track synthesised by `video/launch/music.py` (no samples),
  arranged to the scene grid in `src/timeline.json`; ducked ~14 dB under speech.
- **Sound effects (CC0 1.0, Freesound; MP3 previews):** quick woosh by florianreichelt
  (683101); whoosh_short_mid.wav by DJT4NN3R (449996); Mechanical Keyboard by D.S.G.
  (423648); flipCard.wav by Splashdust (84322); Wooden Short Click! by Robo9418
  (840321); PLASMA IMPACT ONE by johnjohnfm (804681); Mysterious Sparkle Flourish by
  SkySpeira (844398). Riser by syntheffects (685256) was downloaded but not used.
  Full manifest with hashes: `video/launch/public/audio/sfx/`.
  CC0 needs no attribution; credited anyway.
- **Loudness:** −14.2 LUFS integrated, −1.2 dBTP true peak, LRA 4.1 LU (two-pass
  loudnorm in `build.sh`).
- **Fonts:** Inter v4.1 and JetBrains Mono v2.304 (SIL OFL 1.1), licences in
  `video/launch/public/fonts/`.
- **No logos.** QNX, QEMU, Rust and Raspberry Pi appear only as plain words.
  The mark at the end is drawn for qnx-bulkhead.
- **Wording:** "QEMU's Raspberry Pi 4 board model", never "runs on a Raspberry Pi".

## Production notes: first cut (`video/edit/`, Tesseract)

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
  `tesseract_sound.py` (synthesised, no samples). No voice in this cut. Mix measured at
  −21.4 LUFS integrated, −4.6 dBTP true peak.
- **Voice model (first cut): not used.** The installed Kokoro model's weights are
  Apache-2.0 and `kokoro-onnx` is MIT. But the model card says training used
  synthetic audio from closed commercial TTS providers, and many voice names
  match those providers' stock voices (some based on real voice actors). That
  last part is an inference from names, not documented. Because "not cloned
  from a real person" couldn't be confirmed, the first cut had no voice. For the
  launch cut you then chose af_heart, accepting that its provenance is undocumented.
- **Fonts:** Inter (rsms/inter v4.1) and JetBrains Mono (v2.304), both SIL
  Open Font License 1.1; licence texts in `video/assets/fonts/`.
- **No logos.** QNX, QEMU, Rust and Raspberry Pi appear only as words
  describing what is shown; check the rules' trademark clause if in doubt.
- **Not uploaded.** File: `video/edit/qnx-bulkhead-demo.mp4` (git-ignored, rebuildable).
