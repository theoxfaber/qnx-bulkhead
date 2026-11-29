# Voiceover script (record your own voice, or keep captions only)

Timed to `video/timeline.txt` (video length 1:51). About 2.5 words per
second fits each window. Every line says only what that scene shows or what
the repo's output files prove; the evidence column says where.

| Time | Scene | Line | Evidence |
| :--- | :--- | :--- | :--- |
| 0:00–0:10 | title | "In a car or a factory controller, one bug in device code shouldn't take a whole service down. QNX runs each driver in its own process. Can Rust go further?" | framing; QNX process model |
| 0:10–0:18 | boot | "This is QNX OS 8.0 for 64-bit ARM, booting in QEMU on a MacBook Air." | `uname -a` on screen |
| 0:18–0:32 | rustecho | "A resource manager written in Rust serves this device file. Ordinary shell commands write, append and read it as QNX messages, and QNX still refuses another user's write." | on-screen output; PROOF §3–4 |
| 0:32–0:46 | fault-c | "The same small device in C, with a deliberate bug. One bad write fails an assertion: that client gets 'no such process', the server is gone, and the next client finds no device." | on-screen output; FAULTS.md |
| 0:46–1:00 | fault-rust | "The same bug in Rust panics, and the crate catches it. That client gets an I/O error, the server is still running, and the next client is served." | on-screen output; PROOF §5 |
| 1:00–1:10 | fault-limits | "Rust doesn't contain everything. A stack overflow still takes the Rust server down." | on-screen output; FAULTS.md |
| 1:10–1:26 | faults | "We tested nine bugs in three builds, twice, with identical results. Rust contained four. Stack overflow, infinite loops, unsafe code, release-build overflow and out-of-memory were not contained, and with panic set to abort, none were." | compare/FAULTS.md, PROOF §6 |
| 1:26–1:34 | pi4 | "The same tests also pass on QEMU's Raspberry Pi 4 board model, booted with QNX's Pi 4 startup." | on-screen output; PROOF §8 |
| 1:34–1:43 | proof | "Every claim maps to code and a verbatim line of on-target output, and a script checks every quote." | on-screen output; PROOF.md |
| 1:43–1:51 | end | "qnx-bulkhead is MIT licensed, verified on QNX 8.0 for ARM under QEMU, with its limits written down." | README Status |

Don't say: "runs on a Raspberry Pi" (it's QEMU's board model), "faster",
or anything about hardware or performance (not measured).
