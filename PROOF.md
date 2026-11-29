# PROOF: claim → code → on-target output

Every output line quoted below is **verbatim** from a file in this repo. The
files were produced on QNX 8.0 aarch64le under QEMU by the scripts named, from a
clean clone at commit `f11d060`. Versions: [VERSIONS.md](VERSIONS.md).
Reproduce: [README → Build and run](README.md#build-and-run).

Output files:
[`phase1/run-output.txt`](phase1/run-output.txt) (`phase1/run-on-target.sh`) ·
[`phase2/demo-output.txt`](phase2/demo-output.txt) (`phase2/run-on-target.sh`) ·
[`compare/compare-output.txt`](compare/compare-output.txt) (`compare/run-on-target.sh`)

## 1. Message passing (Send / Receive / Reply)

| What | Code | Output (`phase1/run-output.txt`) |
| :--- | :--- | :--- |
| Channel + connection | `Channel::new` [src/channel.rs:75](src/channel.rs#L75), `Connection::to_local` [src/connection.rs:41](src/connection.rs#L41) | L14 `main: channel 1 created` · L15 `main: connected, coid 0x40000001` |
| Receive, reply | `Channel::receive` [src/channel.rs:95](src/channel.rs#L95), `ReplyToken::reply` [:140](src/channel.rs#L140), `Connection::send` [src/connection.rs:49](src/connection.rs#L49) | L17 `client: round 1: status 42, reply "pong"` |
| Message larger than the receive buffer | `ReplyToken::read_at` (`MsgRead_r`) [src/channel.rs:160](src/channel.rs#L160) | L18 `server: round 2: 64 of 200 bytes …` · L20 `… server summed 19900, expected 19900, match: true` |
| Error reply | `ReplyToken::error` (`MsgError_r`) [src/channel.rs:152](src/channel.rs#L152) | L22 `client: round 3: error as expected: Errno(1) (EPERM = 1)` |
| Unanswered client is never stranded | `impl Drop for ReplyToken` [src/channel.rs:172](src/channel.rs#L172) | L24 `server: dropping ReplyToken without replying` · L25 `client: round 4: error as expected: Errno(5) (EIO = 5)` |

## 2. Receive IDs are 64-bit on QNX 8.0; `libc` 0.2.191 truncates them

Header: `~/qnx800/target/qnx/usr/include/sys/neutrino.h:110` `typedef _Int64t rcvid_t;`.
Upstream: [rust-lang/libc#5552](https://github.com/rust-lang/libc/issues/5552), fix [#5571](https://github.com/rust-lang/libc/pull/5571).

| What | Code | Output (`phase1/run-output.txt`) |
| :--- | :--- | :--- |
| Header-correct shim for the 4 receive-ID calls | [src/sys.rs:21](src/sys.rs#L21) (`rcvid_t = i64`), [:50–63](src/sys.rs#L50) | L16 `server: round 1: … rcvid 0x4000000100000001` |
| Side by side with libc's declaration | `examples/rcvid_width.rs` | L29 `rcvid via SDP 8.0 header type (i64):   4611686022722355201  0x4000000100000001` · L30 `rcvid via libc 0.2.191 type (c_int):                     1  0x0000000000000001` · L31 `fits in i32: false` |
| Successive IDs differ only in the upper 32 bits | same as L16 | L16/L18/L21/L23 `rcvid 0x4000…`, `0x4001…`, `0x4002…`, `0x4003000100000001` |
| Struct layouts match the SDP 8.0 header on the target | `struct_sizes_match_sdp_8_0_headers` [src/sys.rs:130](src/sys.rs#L130) | L8 `test sys::layout::struct_sizes_match_sdp_8_0_headers ... ok` |

## 3. Resource manager in Rust (`/dev/rustecho`)

| What | Code | Output (`phase2/demo-output.txt`) |
| :--- | :--- | :--- |
| Path registered as a char device, mode 0644 | `Registration::attach` → `iofunc_attr_init_sized(S_IFCHR \| perms)`, `resmgr_attach` [src/resmgr/imp_qnx.rs:122](src/resmgr/imp_qnx.rs#L122), [:135](src/resmgr/imp_qnx.rs#L135) | L10 `crw-r--r--  1 root root 0,   1 2026-11-29 20:36 /dev/rustecho` |
| `write()` / `read()` reach Rust | `io_write` [imp_qnx.rs:249](src/resmgr/imp_qnx.rs#L249), `io_read` [:210](src/resmgr/imp_qnx.rs#L210) | L13 `$ echo "hello from rust" > /dev/rustecho` · L17 `hello from rust` · L81 `rustecho: write offset   0 <- 16 bytes (size now 16)` |
| `O_APPEND` | `io_write`, [imp_qnx.rs:291](src/resmgr/imp_qnx.rs#L291) | L24–25 `hello from rust` / `appended line` · L84 `rustecho: write offset  16 <- 14 bytes (size now 30)` |
| `stat()` size = `Device::size()` | `io_write` updates `attr.nbytes` | L64 `stat: st_size=24 mode=20644` · L66 `stat: st_size=10` |
| `_IO_READ64` / `_IO_WRITE64` | `read64`/`write64` slots [imp_qnx.rs:117–119](src/resmgr/imp_qnx.rs#L117), `read_nbytes`/`write_nbytes` [:58](src/resmgr/imp_qnx.rs#L58), [:72](src/resmgr/imp_qnx.rs#L72) | L70 `_IO_WRITE64 nbytes=9: MsgSend -> 9` · L71 `_IO_READ64  nbytes=64: MsgSend -> 9, data "via write"` |
| Forged length rejected | `io_write`, [imp_qnx.rs:272](src/resmgr/imp_qnx.rs#L272) | L72 `_IO_WRITE claiming 100, carrying 5: MsgSend -> -1, errno 77 (Bad message)` |
| Bindings match QNX's compiler | `layouts_match_qcc_on_target` [imp_qnx.rs:329](src/resmgr/imp_qnx.rs#L329) | L5 `test resmgr::imp::layout::layouts_match_qcc_on_target ... ok` |
| Unregistered on exit | `impl Drop for Registration` (`resmgr_detach`) | L76 `ls: /dev/rustecho: No such file or directory` |

## 4. Permission check

QNX's default open handler (`iofunc_open_default`, installed by
`iofunc_func_init` in `attach`) enforces the mode bits `attach` sets (0644
in `examples/rustecho.rs`). Writes are re-checked by `iofunc_write_verify`
([imp_qnx.rs:256](src/resmgr/imp_qnx.rs#L256)).

| What | Output (`phase2/demo-output.txt`) |
| :--- | :--- |
| Non-owner may read | L32 `$ on -u qnxuser cat /dev/rustecho` · L33 `hello from rust` |
| Non-owner may not write | L37 `$ on -u qnxuser sh -c "echo intruder > /dev/rustecho"` · L38 `sh: cannot create /dev/rustecho: Permission denied` |

## 5. Panic in device code → `EIO` for that client, server keeps running

| What | Code | Output (`phase2/demo-output.txt`) |
| :--- | :--- | :--- |
| Deliberate panic | [examples/rustecho.rs:36](examples/rustecho.rs#L36) | L90 `thread 'main' (1) panicked at examples/rustecho.rs:36:13:` · L91 `deliberate panic in Device::write (demo)` |
| Caught at the C boundary → `EIO` | `catch_unwind` in `io_write` [imp_qnx.rs:299](src/resmgr/imp_qnx.rs#L299) | L46 `write("panic now"): -1, errno 5 (Input/output error)` |
| Server still alive and serving | dispatch loop `run_once` [imp_qnx.rs:168](src/resmgr/imp_qnx.rs#L168) | L51 `server pid 798741 still running` · L59–60 `still alive after panic` · L96 `rustecho: read  offset   0 -> 30 bytes` |
| Same fault in the documented C pattern | [compare/c_echo.c](compare/c_echo.c) | `compare/compare-output.txt`: `write("panic now"): -1, errno 3 (No such process)` · `server 1142805 is gone` · `cat: /dev/c_echo: No such file or directory` |

Line 41 (`$ echo "panic please" > /dev/rustecho`, then `[exit 1]` at L42) is the
same fault via the shell, whose `echo` builtin doesn't print the error;
`client-check` (`phase2/client-check.c`) exists to show the exact `errno`.

## Scope (what is *not* claimed)

- Verified on **QNX 8.0 aarch64le under QEMU** only. Resource-manager
  bindings are generated for aarch64le only; x86_64 has not been built or run.
- No performance measurements.
- Known issues: [README → Known issues](README.md#known-issues).
