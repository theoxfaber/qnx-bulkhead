# Prior Art Survey: Rust on QNX 8.0 & Open-Source Tooling

Before writing FFI bindings or porting infrastructure, review what already exists in the QNX 8.0 + Rust ecosystem so we do not duplicate solved work.

---

## 1. Existing Rust-on-QNX Work

### `qnx-crate-atlas` (`Mattbusel/qnx-crate-atlas`)
- **Link:** https://github.com/Mattbusel/qnx-crate-atlas
- **What it is:** An automated compatibility benchmark and fixer (`atlas`) that cross-compiles and links the **500 most-downloaded crates.io crates** against QNX SDP 8.0 (`x86_64-pc-nto-qnx800` and `aarch64-unknown-nto-qnx800`) using QNX's shipped `rustc 1.85.1` and `qcc`.
- **Key findings & already-solved issues:**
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

## 4. Gap Analysis: What Is Solved vs. What Is Missing

| Area | Status | Notes |
| :--- | :--- | :--- |
| **QNX 8.0 Rust std / `libc` compatibility** | **Solved (with workarounds)** | `rustc 1.85.1` ships in QSC; `qnx-crate-atlas` solves `libc` `nto` vs `qnx` `target_os` mismatch and `qcc` linker config. |
| **C/C++ open-source libraries on QNX 8.0** | **Solved** | `openqnx/oss` (990 ports) and QNX's `repo.oss.qnx.com` cover userland C/C++ deps. |
| **Safe Rust bindings for QNX Screen** | **Solved** | Ferrous Systems' `qnxscreen` covers graphics. |
| **Safe Rust bindings for QNX native IPC (`MsgSend`/`MsgReceive`/`MsgReply`)** | **MISSING** | Standard `libc` crate exposes raw POSIX/some QNX symbols, but there is no safe, idiomatic, QNX 8.0-verified Rust crate wrapping `ChannelCreate`, `ConnectAttach`, `MsgSend`, `MsgReceive`, `MsgReply`, `MsgError`. |
| **Safe Rust bindings for QNX Resource Managers (`dispatch_*`, `resmgr_*`, `iofunc_*`)** | **MISSING** | No public Rust crate wraps `dispatch_create`, `resmgr_attach`, `iofunc_func_init`, `iofunc_attr_init_sized`, `dispatch_block`/`dispatch_handler`, or safe `io_read`/`io_write` handler dispatch. |

**Conclusion:** Our crate (`qnx-ipc-rs`) fills a real gap: safe, idiomatic Rust wrappers around QNX 8.0's native microkernel IPC and POSIX resource manager framework, built on top of the `qnx-crate-atlas` toolchain/linker patterns rather than reinventing them.
