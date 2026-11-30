# Voiceover

## Launch cut (`video/launch/`): synthetic voice, as rendered

Kokoro-82M, voice `af_heart` (see DESCRIPTION.md for licences and provenance).
The exact lines are in `video/launch/vo.py`:

| Scene | Line | Evidence |
| :--- | :--- | :--- |
| title | "Meet qnx-bulkhead. Safe Rust services for QNX OS 8.0." | README |
| problem | "In a car or a factory, many programs share one QNX service. If its device code crashes, every one of them loses it." | C footage (`server is gone`, next client `ENOENT`) |
| compare | "Here is the same bug, in C and in Rust. In C, the service is gone. In Rust, that one request fails, and the service keeps serving." | footage; PROOF §5 |
| built | "qnx-bulkhead turns a Rust type into a real device file. Ordinary shell commands become QNX messages, and QNX's own permissions still apply." | footage; PROOF §3–4 |
| study | "We measured nine bugs on the target, in three builds. C contained one. Rust contained four. Built with panic set to abort: none." | compare/FAULTS.md |
| limits | "Rust is not magic. Stack overflows, infinite loops, unsafe code and running out of memory still take a service down. We publish those too." | FAULTS.md |
| pi4 | "And the same tests pass on QEMU's Raspberry Pi 4 board model." | PROOF §8 |
| proof | "Every claim links to code and to real output, and a script checks every quote." | PROOF.md, tools/check-proof.py |
| outro | "qnx-bulkhead. Open source. MIT licensed." | LICENSE |

To use your own voice instead, record these lines (one WAV per scene, same file
names in `video/launch/public/audio/vo/`) and re-run the render step of `build.sh`
(and `vo_words.py`, so visuals re-sync to your timing).

## First cut (`video/edit/`): script for recording your own voice

Timed to `video/edit/timeline.txt` (video length 1:33). About 2.5 words per
second fits each window. Every line says only what that scene shows or what
the repo's output files prove.

| Time | Scene | Line | Evidence |
| :--- | :--- | :--- | :--- |
| 0:00–0:07 | Hook | "The same bug, in the same QNX device service. In C, the service is gone. In Rust, one request fails." | footage: `server is gone` / `still running` |
| 0:07–0:20 | Problem | "In a car or a factory controller, many programs share one QNX service. When its device code crashes, QNX keeps the rest of the system running, but every client loses that service." | C footage (`ENOENT` for the next client); QNX process model |
| 0:20–0:34 | What we built | "qnx-bulkhead lets you write QNX resource managers in safe Rust. Ordinary shell commands become QNX messages answered by Rust code, and QNX's own permission checks still apply." | footage; PROOF §3–4 |
| 0:34–0:55 | Fault study | "We measured nine one-line bugs in three builds on the target, twice, with identical results. Rust contained four: a panic, an out-of-bounds index, an unwrap on None and a divide by zero. In C, the same bugs crashed the service or returned wrong answers." | compare/FAULTS.md; PROOF §6 |
| 0:55–1:05 | Limits | "Rust is not a cure-all. A stack overflow still takes the service down, and so do infinite loops, unsafe code and running out of memory." | footage; FAULTS.md |
| 1:05–1:15 | Pi 4 board model | "The same tests also pass on QEMU's Raspberry Pi 4 board model, with QNX booted by the startup from QNX's open-source Pi 4 BSP." | footage; PROOF §8 |
| 1:15–1:25 | Evidence | "Every claim in the repository maps to code and to a verbatim line of on-target output, and a script checks every quote." | footage; PROOF.md |
| 1:25–1:33 | End | "qnx-bulkhead: safe Rust resource managers for QNX 8.0 on ARM. MIT licensed, verified under QEMU, limits documented." | README Status |

Don't say "runs on a Raspberry Pi" (it's QEMU's board model), "faster",
or anything about hardware or performance (not measured).
