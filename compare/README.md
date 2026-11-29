# C vs Rust: the same echo resource manager

> The broader study (nine fault classes, three builds, including where Rust
> does *not* help) is in [FAULTS.md](FAULTS.md). This page is the original
> single-fault comparison.

Both serve an echo device with identical behaviour: mode 0644, write at offset,
`O_APPEND`, read back, the 64-bit message forms, and `EBADMSG` for writes
claiming more bytes than they carry. Writing `panic…` triggers a deliberate
programming error in the device code.

- **C:** [`c_echo.c`](c_echo.c), structured after QNX's SDP 8.0 guide pages
  [Single-threaded device resource manager](https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.resmgr/topic/skeleton_SIMPLE_ST_EG.html),
  [Sample code for handling _IO_READ](https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.resmgr/topic/read_write_Sample_IO_READ.html) and
  [_IO_WRITE](https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.resmgr/topic/read_write_Sample_IO_WRITE.html)
  messages. It follows their structure but doesn't copy their code (the pages
  are copyrighted). The deliberate error is an `assert`, C's counterpart of `panic!`.
- **Rust:** [`../examples/rustecho.rs`](../examples/rustecho.rs) on this crate.

Run it yourself with `compare/run-on-target.sh` (VM booted). Full output:
[`compare-output.txt`](compare-output.txt).

## Measured on QNX 8.0 aarch64le (QEMU)

Identical client steps against both servers:

| Step | C `c_echo` | Rust `rustecho` |
| :--- | :--- | :--- |
| `echo` / `>>` / `cat` | `hello` `appended` | `hello` `appended` |
| non-owner write (0644) | `Permission denied` | `Permission denied` |
| `_IO_WRITE64` / `_IO_READ64` | 9 / `"via write"` | 9 / `"via write"` |
| `_IO_WRITE` claiming 100, carrying 5 | `errno 77 (Bad message)` | `errno 77 (Bad message)` |
| **write `panic now`** | **`errno 3 (No such process)`** | **`errno 5 (Input/output error)`** |
| server afterwards | `server … is gone` | `server … still running` |
| `cat` the device afterwards | `No such file or directory` | served |

The C server's stderr ends with
`In function io_write -- compare/c_echo.c:73 … -- assertion failed`. The Rust
server prints the panic message and then keeps serving reads.

## Size (code lines: non-blank, non-comment; `compare/count_lines.py`)

| | Lines |
| :--- | ---: |
| `compare/c_echo.c`, complete | 106 |
| `examples/rustecho.rs`, complete (0 `unsafe`) | 44 |
| crate code the Rust example relies on: `src/resmgr/mod.rs` + `imp_qnx.rs` | 318 |
| generated bindings `src/resmgr/ffi_aarch64.rs` (not counted) | 3577 |

The Rust total is larger. What's different is *where* the unchecked code
lives: written once in the crate, with each device written in safe Rust.

## What each catches

| Hazard | C | Rust | Evidence |
| :--- | :--- | :--- | :--- |
| Bug/abort in device code | whole server dies, every client loses the device | that request gets `EIO`; server continues | measured (table above) |
| Out-of-bounds access in device code | undefined behaviour | slice bounds check → panic → `EIO` | language property; not separately demonstrated |
| Reply buffer outliving the handler | the author must keep it alive (`SETIOV` points into storage) | the crate replies before the buffer is dropped | by construction (`io_read` in `src/resmgr/imp_qnx.rs`) |
| `unsafe` / unchecked code the device author writes | all of it | none (`rustecho.rs` has 0 `unsafe`) | `grep -c unsafe` |

## Not claimed

- **No performance comparison.** Nothing was timed on the target.
- A C server *can* contain faults: a signal handler, a supervisor that
  restarts it, or QNX's High Availability Manager. The comparison is with the
  documented C pattern, which does none of that.
- After a Rust panic the device's own state is whatever the handler left
  behind (here the panic happens before any mutation). `catch_unwind` contains
  the fault; it does not roll back.
