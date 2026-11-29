# Edit notes (Tesseract project)

- **Intent:** a demo under 3 min, for hackathon judges, built around the
  fault study. Hook = the result first (same bug, C vs Rust, side by side).
- **Rebuild:** `video/render-clips.sh` (footage from `video/casts/`), then
  `cd video/edit && python3 -I build.py`, then
  `tsrct export --project demo.tsrct --output qnx-bulkhead-demo.mp4`.
- **Decisions:**
  - Cut points come from each clip's `*.events.json`, not hand-picked times.
  - The hook aligns both clips on the faulting write.
  - Faces: only Inter Bold, Inter Regular and JetBrains Mono Regular. With
    tsrct 0.1.0, "Inter ExtraBold"/"Inter SemiBold" fell back to Regular
    silently, and JetBrains Mono Bold reported `missing_fonts`.
  - Group layer lists are written back-to-front and reversed in `group()`
    (Tesseract's first layer is frontmost).
  - The music bed is generated at the exact edit length so it fades out with
    the video.
- **Checks done:** full-size previews of the hook, problem diagram and
  fault grid; filmstrips of every scene and of the opening (0–10 s); the 27
  grid cells checked against compare/FAULTS.md; loudness −21.4 LUFS / −4.6 dBTP;
  waveform with cue markers (cues at 3.2, 12.2, ~43, ~59, ~81 and ~85 s); the
  tail fades (last second averages −39.5 dB).
- **Phone-size check (640 px wide frames, `Previews/phone-sheet.png`):**
  headlines, verdict bars, diagram, grid labels/totals and end card readable;
  the footnote and the note under the grid become very small (secondary text).
- **Not done:** listening (no audio playback available to the agent).
