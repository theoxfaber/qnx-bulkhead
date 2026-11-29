# Fault study: what one driver bug does to a QNX service

**Question.** In a car or a factory controller, a QNX resource manager is a
service other programs depend on: a sensor feed, a CAN gateway, a
motor-control interface. When the device code behind it hits a bug, what
happens to the client that triggered it, to the service, and to every other
client?

**Setup.** The same tiny device is written twice: [`c_fault.c`](c_fault.c),
structured after QNX's resource-manager guide, and
[`examples/fault_device.rs`](../examples/fault_device.rs), on this crate.
Writing a fault's name makes the `write` handler commit that fault. Three
server builds run on QNX 8.0 aarch64le (QEMU):

- **C**: `qcc -O2`;
- **Rust**: release build, default `panic = "unwind"`;
- **Rust, `panic = "abort"`**: the same source, built with
  `profile.release.panic = "abort"`.

For each fault, [`fault-probe.c`](fault-probe.c) triggers it as client 1, then
the script records whether the server process is alive, whether its path
still resolves, and whether a **second** client can still read. Every probe
has a 5 s external watchdog. The verdict is computed from those observations
by [`fault_table.py`](fault_table.py), never by hand:

- **contained:** client 1 got an error, the server is alive, client 2 was served;
- **undetected:** client 1 was told *success* and the server kept running. The
  quoted server line shows the wrong value it actually computed;
- **hung:** client 1 was still blocked after 5 s;
- **server lost:** the server process died, and its path is gone for every client.

The whole study ran twice ([run 1](fault-study-output.txt),
[run 2](fault-study-output-run2.txt)); all 27 cases gave identical results.
Reproduce with `compare/fault-study.sh` (VM booted).

## Results

<!-- table:begin -->
| Fault | C (`c_fault.c`) | Rust (`fault_device`) | Rust, `panic = "abort"` |
| :--- | :--- | :--- | :--- |
| `panic` | **server lost**<br>client: `write: errno 3 (No such process)`<br>2nd client: `open: errno 2 (No such file or directory)`<br>server says: `In function commit_fault -- compare/c_fault.c:33 !"explicit panic" -- assertion failed` | **contained**<br>client: `write: errno 5 (Input/output error)`<br>2nd client: `read: ok "ok"`<br>server says: `thread 'main' (1) panicked at examples/fault_device.rs:30:24:`; `explicit panic` | **server lost**<br>client: `write: errno 3 (No such process)`<br>2nd client: `open: errno 2 (No such file or directory)`<br>server says: `thread 'main' (1) panicked at examples/fault_device.rs:30:24:`; `explicit panic` |
| `index_oob` | **undetected**<br>client: `write: ok 9 bytes`<br>2nd client: `read: ok "ok"`<br>server says: `c_fault: table[1009] = 0` | **contained**<br>client: `write: errno 5 (Input/output error)`<br>2nd client: `read: ok "ok"`<br>server says: `thread 'main' (1) panicked at examples/fault_device.rs:34:60:`; `index out of bounds: the len is 16 but the index is 1009` | **server lost**<br>client: `write: errno 3 (No such process)`<br>2nd client: `open: errno 2 (No such file or directory)`<br>server says: `thread 'main' (1) panicked at examples/fault_device.rs:34:60:`; `index out of bounds: the len is 16 but the index is 1009` |
| `none_unwrap` | **server lost**<br>client: `write: errno 3 (No such process)`<br>2nd client: `open: errno 2 (No such file or directory)`<br>server says: – | **contained**<br>client: `write: errno 5 (Input/output error)`<br>2nd client: `read: ok "ok"`<br>server says: `thread 'main' (1) panicked at examples/fault_device.rs:38:69:`; `called `Option::unwrap()` on a `None` value` | **server lost**<br>client: `write: errno 3 (No such process)`<br>2nd client: `open: errno 2 (No such file or directory)`<br>server says: `thread 'main' (1) panicked at examples/fault_device.rs:38:69:`; `called `Option::unwrap()` on a `None` value` |
| `div_zero` | **undetected**<br>client: `write: ok 8 bytes`<br>2nd client: `read: ok "ok"`<br>server says: `c_fault: 100 / 0 = 0` | **contained**<br>client: `write: errno 5 (Input/output error)`<br>2nd client: `read: ok "ok"`<br>server says: `thread 'main' (1) panicked at examples/fault_device.rs:42:57:`; `attempt to divide by zero` | **server lost**<br>client: `write: errno 3 (No such process)`<br>2nd client: `open: errno 2 (No such file or directory)`<br>server says: `thread 'main' (1) panicked at examples/fault_device.rs:42:57:`; `attempt to divide by zero` |
| `int_overflow` | **undetected**<br>client: `write: ok 12 bytes`<br>2nd client: `read: ok "ok"`<br>server says: `c_fault: UINT32_MAX + 1 = 0` | **undetected**<br>client: `write: ok 12 bytes`<br>2nd client: `read: ok "ok"`<br>server says: `fault_device: u32::MAX + 1 = 0` | **undetected**<br>client: `write: ok 12 bytes`<br>2nd client: `read: ok "ok"`<br>server says: `fault_device: u32::MAX + 1 = 0` |
| `stack_overflow` | **server lost**<br>client: `write: errno 3 (No such process)`<br>2nd client: `open: errno 2 (No such file or directory)`<br>server says: – | **server lost**<br>client: `write: errno 3 (No such process)`<br>2nd client: `open: errno 2 (No such file or directory)`<br>server says: – | **server lost**<br>client: `write: errno 3 (No such process)`<br>2nd client: `open: errno 2 (No such file or directory)`<br>server says: – |
| `infinite_loop` | **hung**<br>client: `blocked > 5 s`<br>2nd client: `open: timeout (3 s)`<br>server says: – | **hung**<br>client: `blocked > 5 s`<br>2nd client: `open: timeout (3 s)`<br>server says: – | **hung**<br>client: `blocked > 5 s`<br>2nd client: `open: timeout (3 s)`<br>server says: – |
| `null_deref` | **server lost**<br>client: `write: errno 3 (No such process)`<br>2nd client: `open: errno 2 (No such file or directory)`<br>server says: – | **server lost**<br>client: `write: errno 3 (No such process)`<br>2nd client: `open: errno 2 (No such file or directory)`<br>server says: – | **server lost**<br>client: `write: errno 3 (No such process)`<br>2nd client: `open: errno 2 (No such file or directory)`<br>server says: – |
| `oom` | **contained**<br>client: `write: errno 12 (Not enough memory)`<br>2nd client: `read: ok "ok"`<br>server says: `c_fault: malloc(64 GiB) returned NULL` | **server lost**<br>client: `write: errno 3 (No such process)`<br>2nd client: `open: errno 2 (No such file or directory)`<br>server says: `memory allocation of 68719476736 bytes failed` | **server lost**<br>client: `write: errno 3 (No such process)`<br>2nd client: `open: errno 2 (No such file or directory)`<br>server says: `memory allocation of 68719476736 bytes failed` |

Totals (of 9 faults):

- C (`c_fault.c`): 1 contained, 1 hung, 4 server lost, 3 undetected
- Rust (`fault_device`): 4 contained, 1 hung, 3 server lost, 1 undetected
- Rust, `panic = "abort"`: 1 hung, 7 server lost, 1 undetected
<!-- table:end -->

## What this shows

**Where Rust contains the fault (4 of 9).** The four faults that Rust checks at
run time (an explicit panic, an out-of-bounds index, `unwrap()` on `None`,
integer division by zero) become a panic. The crate catches it at the C
boundary: client 1 gets `EIO`, the service stays up, and client 2 is served.
In C the same four bugs either **kill the server** (the `assert`, and the NULL
dereference that stands in for using a missing value) or, worse, **report
success with a wrong value**: the out-of-bounds read returns whatever is in
memory, and on aarch64 an integer division by zero does not trap at all
(`100 / 0 = 0`).

**Where Rust does not help, measured the same way:**

- **Stack overflow** kills the server in every build.
- **Infinite loop** hangs the server in every build. Client 1 stays blocked
  and client 2 can't even open the path. A timeout does not free them:
  resource-manager channels use `_NTO_CHF_UNBLOCK`, so the kernel waits for
  the server to acknowledge the unblock, and a looping server never does.
  Only killing the server released them. Nothing inside the process can
  contain a livelock; that needs an external watchdog.
- **A NULL dereference in `unsafe` code** kills the server exactly as in C.
- **Integer overflow** wraps silently in both languages here: release builds
  have `overflow-checks` off by default (not measured with them on).
- **Out of memory:** the plain Rust idiom (`Vec::with_capacity`) **aborts the
  whole server**, while the C idiom that checks `malloc` returns `ENOMEM` and
  keeps serving. This is the one fault where the C pattern does better. The
  Rust equivalent would be `try_reserve` (not measured).
- **`panic = "abort"` removes the containment completely:** 7 of 9 faults
  then kill the server. Containment depends on unwinding, so it's a build
  setting a product team must keep.

**What QNX itself contributes.** In every "server lost" case only the faulting
service died. Its path disappeared, its clients got `ESRCH`/`ENOENT`, and the
rest of the system kept running. That's the microkernel's process
isolation. What the crate adds is containment *within* the service, for the
class of bugs Rust turns into panics.

## What this means in practice

For each fault Rust did not contain, what a real service would do. Two of
these were measured on the target ([`mitigations-output.txt`](mitigations-output.txt),
`compare/mitigations.sh`); the rest are advice, not measured here.

- **Out of memory → use fallible allocation (measured).** Size buffers from
  client input with `Vec::try_reserve`/`try_reserve_exact` and answer
  `ENOMEM` on failure, as the C pattern does with `malloc`. The `oom_try`
  case does exactly that: `client: write: errno 12 (Not enough memory)`,
  server alive, second client served. Also cap request sizes (this crate's
  resource manager already caps each read/write at 64 KiB).
- **Integer overflow in release → turn on `overflow-checks` (measured).** Add
  `overflow-checks = true` to `[profile.release]`, or use `checked_*` /
  `saturating_*` arithmetic on anything derived from client data. With the
  flag on, the same fault becomes a panic (`attempt to add with overflow`),
  which the crate then contains: `client: write: errno 5 (Input/output error)`,
  server alive.
- **Stack overflow → bound the depth and size the stack (advice).** Avoid
  unbounded recursion on client-controlled input. Run the dispatch loop on a
  thread whose stack size you choose (`std::thread::Builder::stack_size`) and
  test the worst case. Treat it as fatal: plan for the process to be
  restarted.
- **Infinite loop → an external watchdog (advice).** Nothing inside the
  process can recover, and client timeouts don't help (see above). Have the
  service send a periodic heartbeat (for example a pulse) to a supervisor
  that kills and restarts it when the heartbeat stops. QNX's own tooling for
  this is the High Availability Manager. Keep handler loops bounded.
- **Also:** keep `panic = "unwind"` in production builds of services that rely
  on containment (and test it, since one setting flips 6 of these results), and
  keep `unsafe` out of device code (`#![forbid(unsafe_code)]` in the device's
  crate), because `unsafe` faults are not contained.

## Limits of this study

- One target (QNX 8.0 aarch64le under QEMU TCG) and a single-threaded server.
- Each fault is a one-line synthetic bug; real defects are messier.
- After a caught panic the device's state is whatever the handler left (this
  device mutates nothing before faulting). Containment is not rollback.
- No timing or performance measurements.
- Debug builds and multi-threaded servers were not measured. `overflow-checks`
  and `try_reserve` were measured only as the two single cases above.
