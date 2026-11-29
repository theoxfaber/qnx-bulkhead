# Prior Art Survey: Rust on QNX 8.0 & Open-Source Tooling

Before writing FFI bindings or porting infrastructure, review what already exists in the QNX 8.0 + Rust ecosystem so we do not duplicate solved work.

---

## 1. Existing Rust-on-QNX Work

### `qnx-crate-atlas` (`Mattbusel/qnx-crate-atlas`)
- **Link:** https://github.com/Mattbusel/qnx-crate-atlas
- **What it is:** An automated compatibility benchmark and fixer (`atlas`) that cross-compiles and links the **500 most-downloaded crates.io crates** against QNX SDP 8.0 (`x86_64-pc-nto-qnx800` and `aarch64-unknown-nto-qnx800`) using QNX's shipped `rustc 1.85.1` and `qcc`.
- **Key findings & already-solved issues** (as reported by that repo; we have not re-run its benchmark):
  - **The `nto` vs `qnx` `target_os` split:** Upstream Rust renamed QNX 8.0 targets to `*-qnx` (`target_os = "qnx"`), and `libc >= 0.2.189` follows the new name. However, the `rustc 1.85.1` shipped in QNX SDP 8.0 still reports `target_os = "nto"`, `target_env = "nto80"`. As a result, newer `libc` versions compile zero QNX 8 definitions unless patched or pinned (`libc 0.2.186` pin, or `patches/make_libc_compat.py` in `qnx-crate-atlas`).
  - **Pass rates (with `qnx-crate-atlas` patches):** 473/498 (95.0%) on `x86_64-pc-nto-qnx800` and 472/498 (94.8%) on `aarch64-unknown-nto-qnx800` (468 / 94.0% if counting `aws-lc-rs` `OPENSSL_cpuid_setup` link failure on `aarch64`).
  - **Upstream fixes landed/opened:** `bytecodealliance/target-lexicon#138` (QNX triples), `aws/aws-lc-rs#1292` (`qcc` flag fix), `aws/aws-lc#3780` (`aarch64` CPU feature detection).
  - **One-command project fixer:** `atlas fix <project>` patches `Cargo.lock` / `.cargo/config.toml` for `qcc` linking and `libc` compatibility.

### `qnxscreen` (Ferrous Systems)
- **Reference:** Announced alongside Ferrous Systems' Ferrocene + QNX collaboration (safe Rust wrappers over QNX's Screen Graphics Subsystem, using Rust's type system to prevent use-after-free on C-managed pointers at compile time).
- **Takeaway for us:** Demonstrates idiomatic RAII ownership patterns for QNX C handles—applicable to `ChannelCreate`/`ChannelDestroy` (`Channel`), `ConnectAttach`/`ConnectDetach` (`Connection`), and `dispatch_t` / `dispatch_context_t` lifetimes.

---

## 2. `openqnx/oss` Ports List

- **GitHub:** https://github.com/openqnx/oss
- **Package Catalog:** https://openqnx.github.io/oss/
- **What it is:** An independent community repository of **990 open-source C/C++ components** cross-built for QNX SDP 8.0 (`aarch64le` and `x86_64`), with 944 verified on stock QNX 8.0 QEMU targets, 1,080 documented QNX patches, and signed `.apk` / `.tar.gz` packages.
- **Why it matters for us:**
  - Documents QNX-specific porting hazards (`docs/porting-hazards.md`) and reproducible QEMU test VM setup (`docs/qemu-test-vms.md`).
  - Provides prebuilt `-dev` packages and `oss-get` / `apk` bootstrap scripts for stock QNX 8.0 QEMU images.
  - Note that `openqnx/oss` focuses on C/C++ userland libraries and tools—**not** Rust bindings for QNX kernel IPC or resource managers.

---

## 3. QNX Blog: Porting Open-Source Software with AI Coding Agents

- **Article:** [Porting Open-Source Software to QNX with AI Coding Agents](https://qnx.software/en/blog/2026/porting-to-qnx-with-ai-coding-agents) (Elliot Mazzuca, QNX Developer Blog)
- **Companion Repo:** https://github.com/qnx/qnx-agent-skills
- **Key takeaways:**
  - Porting has recurring, concrete failure modes (e.g., QNX system headers requiring C99+, sockets in `libsocket` rather than `libc`, small default thread stacks, `uname -m` returning `x86pc`).
  - Encoding QNX quirks into agent-readable Markdown skill files (`qnx-agent-skills`) + running builds against a strict compiler/test oracle on a QNX target dramatically speeds up mechanical porting.
  - Human review remains the merge gate ("the agent stops at the edge of Git").

---

## 4. Existing Rust work on QNX native IPC

An earlier version of this file said no Rust crate wraps QNX message passing
or resource managers. That was wrong by the time it mattered: the projects
below exist, and one of them covers much of the same ground as this crate.

### `jakethehoffer/qnx-ipc` (closest prior work)

- **Link:** https://github.com/jakethehoffer/qnx-ipc (Apache-2.0, public since
  2026-11-12; another QNX Global Hackathon 2026 entry). Not published on
  crates.io when checked (2026-11-30).
- **What it is:** three crates. `qnx-ipc` covers channels, typed messages,
  pulses, pulse timers, named channels, and send/receive timeouts. `qnx-resmgr`
  provides a `Device` trait served at a path. `qnx-ipc-sys` has bindings
  generated from the SDP 8.0 headers at build time. There is also a
  vehicle-signals demo of priority inheritance and a pulse-driven watchdog.
- **What it covers that this crate does not** (from its README, docs and test
  log, read 2026-11-30):
  - Sending pulses, pulse timers (`timer_create` + `SIGEV_PULSE`), named
    channels (`name_attach` / `name_open`), and kernel timeouts on send and
    receive, including the `_NTO_CHF_UNBLOCK` case.
  - Typed messages (`bytemuck::Pod`) with a serve loop.
  - Handling of receive-ID reuse after a client dies: it holds the scoid
    detach until held requests are dropped, with an on-target test.
  - `devctl` in resource managers, and running a manager on its own thread.
  - C/Rust interoperability tests in both directions; a priority-inheritance
    demo measured with `SchedGet`; `compile_fail` tests; a codelab; about 50
    tests on the target; a per-`unsafe`-block soundness table.
- **Where this crate differs** (facts, not rankings):
  - **Architecture:** this crate is built and verified on **QNX 8.0
    aarch64le**. `qnx-ipc`'s architecture notes say "Only x86_64 is tested."
  - **Toolchain:** this crate uses upstream Rust's Tier-3
    `aarch64-unknown-qnx` target (pinned nightly, `-Zbuild-std`) with the
    crates.io `libc` 0.2.191, which works there (`target_os = "qnx"`).
    `qnx-ipc` uses QNX's packaged `rustc 1.85.1-dev`
    (`x86_64-pc-nto-qnx800`), under which its notes say `libc` 0.2.191 does
    not build.
  - **Host:** this crate's setup runs on an Apple Silicon Mac (Docker +
    Rosetta for the SDP tools, QEMU TCG for the target). `qnx-ipc` documents a
    Linux x86_64 host with KVM (WSL2 works).
  - **Layout verification:** this crate checks the generated resource-manager
    struct sizes and offsets against `qcc` on the target
    (`layouts_match_qcc_on_target`). `qnx-ipc` disables bindgen layout tests
    (`build.rs`), and no comparison against `qcc` was found.
  - **Resource-manager behaviour shown on the target:** offset-addressed
    `read`/`write`, `O_APPEND`, `_IO_READ64`/`_IO_WRITE64` sent as raw
    messages, and `EBADMSG` for a write that claims more bytes than it carries
    (`qnx-ipc` clamps such a write instead). `qnx-ipc`'s `Device` serves a
    per-open snapshot from `read()` and passes writes without an offset.
  - **Fault containment:** this crate measures the same device bug in C
    (structured after QNX's guide) and in Rust on the target (`compare/`).
    `qnx-ipc` documents panic → `EIO` but has no C comparison.
  - **Both** answer unanswered requests on drop, turn device panics into
    `EIO`, generate bindings from the SDP headers with the same clang macro
    workaround, and use QEMU user networking with SSH on port 2222.

### Other projects

- **`ferrocene/qnx-message-passing`** (https://github.com/ferrocene/qnx-message-passing),
  described by its repository as "QNX message-passing example" (created
  2026-07-14, no licence file). Not reviewed in detail here.
- **`korhojoa/qnx650-crates`** (https://github.com/korhojoa/qnx650-crates),
  Apache-2.0. According to `qnx-ipc`'s README it targets QNX 6.5; not reviewed
  here.

### Where this crate fits

Safe Rust wrappers for QNX 8.0 message passing and resource managers
already exist (`qnx-ipc`, above), and `qnx-ipc` is broader on message
passing. This crate's contribution is narrower and different: the
**aarch64le** path on **upstream Rust**, resource-manager behaviour checked
against QNX's documented handlers on the target, and **measured fault
containment** compared with the C pattern.

---

## 5. Verification log (2026-11-29)

Checked from this machine, not copied from elsewhere:

- **crates.io search** (2026-11-29) for `qnx`, `resmgr`, `msgsend`,
  `neutrino`: QNX hits were filesystem/image parsers (`fs-qnx`, `qnx-ifs`,
  `qnx2fs`), Screen bindings (`qnxscreen`, `qnxscreen-sys`) and
  `qnx-crate-atlas`. That search covered crates.io only. GitHub has
  `jakethehoffer/qnx-ipc` (section 4), which the search did not find because
  it isn't on crates.io.
- **libc 0.2.191** has raw neutrino IPC declarations (see table above) and
  supports both `target_os = "nto"` and `target_os = "qnx"`. It has **no**
  `dispatch_*`, `resmgr_*` or `iofunc_*` declarations, so those need our
  own bindings.
- **libc ABI mismatch, confirmed 2026-11-30:** SDP 8.0 `sys/neutrino.h`
  line 110 `typedef _Int64t rcvid_t;`; libc 0.2.191 uses `c_int` in 30
  declarations. On the target a real rcvid is `0x4000000100000001` and
  libc's declaration yields `1`. Already tracked upstream:
  rust-lang/libc issue #5552, PR #5571 (open, `S-blocked`).
- **Also observed:** SDP 8.0 declares `MsgSendPulse_r(int, int, int, long value)`;
  libc 0.2.191 declares `value` as `c_int`. Neither #5571 nor #5783 (ionotify and pulse events) changes that declaration (checked 2026-11-30).
- **rustc 1.100.0 (stable)** lists QNX 8.0 targets as `aarch64-unknown-qnx`
  and `x86_64-pc-qnx` (`target_os = "qnx"`, `target_env = ""`). The
  `*-nto-qnx800` names are gone upstream.
- All URLs cited in this repo returned HTTP 200 on this date.
