//! Fault-study device (Rust side of compare/FAULTS.md).
//!
//! Serves a path (default `/dev/fault_rs`). Reads return `ok\n`. Writing the
//! name of a fault makes the `write` handler commit that fault, so the study
//! can watch what the client, the server and other clients see. The C twin
//! is compare/c_fault.c; the faults are matched one to one.
//!
//! Faults: panic, index_oob, none_unwrap, div_zero, int_overflow,
//! stack_overflow, infinite_loop, null_deref (needs `unsafe` in Rust), oom;
//! plus `oom_try`, the fallible-allocation mitigation.

use qnx_bulkhead::resmgr::{Builder, Device};
use qnx_bulkhead::Result;
use std::hint::black_box;

struct Faulty;

impl Device for Faulty {
    fn read(&mut self, offset: u64, buf: &mut [u8]) -> Result<usize> {
        let msg = b"ok\n";
        let start = (offset as usize).min(msg.len());
        let n = buf.len().min(msg.len() - start);
        buf[..n].copy_from_slice(&msg[start..start + n]);
        Ok(n)
    }

    fn write(&mut self, _offset: u64, data: &[u8]) -> Result<usize> {
        let cmd = std::str::from_utf8(data).unwrap_or("").trim();
        eprintln!("fault_device: write {cmd:?}");
        match cmd {
            "panic" => panic!("explicit panic"),
            "index_oob" => {
                let table = [0u8; 16];
                let i = black_box(data.len() + 1000);
                eprintln!("fault_device: table[{i}] = {}", table[i]);
            }
            "none_unwrap" => {
                let first_ff = black_box(data).iter().find(|&&b| b == 0xFF);
                eprintln!("fault_device: first 0xFF = {}", first_ff.unwrap());
            }
            "div_zero" => {
                let d = black_box(0u32);
                eprintln!("fault_device: 100 / 0 = {}", black_box(100u32) / d);
            }
            "int_overflow" => {
                let x = black_box(u32::MAX);
                // Release profile: overflow-checks are off by default, so this wraps.
                eprintln!("fault_device: u32::MAX + 1 = {}", x + black_box(1));
            }
            "stack_overflow" => {
                eprintln!("fault_device: depth {}", recurse(black_box(1)));
            }
            "infinite_loop" => loop {
                std::hint::spin_loop();
            },
            "null_deref" => {
                let p: *const u8 = black_box(std::ptr::null());
                // SAFETY: deliberately violated: this is the fault under study.
                let v = unsafe { p.read_volatile() };
                eprintln!("fault_device: *NULL = {v}");
            }
            "oom" => {
                // black_box keeps the optimiser from eliding the unused
                // allocation (it did, in the panic = "abort" build).
                let v: Vec<u8> = black_box(Vec::with_capacity(black_box(64usize << 30)));
                eprintln!("fault_device: allocated {} bytes", v.capacity());
            }
            // Mitigation for "oom" (compare/FAULTS.md, "What this means in
            // practice"): fallible allocation answers ENOMEM instead of aborting.
            "oom_try" => {
                let mut v: Vec<u8> = Vec::new();
                if v.try_reserve_exact(black_box(64usize << 30)).is_err() {
                    eprintln!("fault_device: try_reserve_exact(64 GiB) failed");
                    return Err(qnx_bulkhead::Errno::new(libc::ENOMEM));
                }
                eprintln!("fault_device: reserved {} bytes", black_box(&v).capacity());
            }
            _ => {}
        }
        Ok(data.len())
    }
}

#[allow(unconditional_recursion)]
fn recurse(n: u64) -> u64 {
    let frame = black_box([n; 64]);
    recurse(black_box(n + 1)) + frame[0]
}

fn main() -> Result<()> {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "/dev/fault_rs".into());
    let rm = Builder::new(path.clone())
        .permissions(0o666)
        .attach(Faulty)?;
    eprintln!("fault_device: serving {path} (pid {})", std::process::id());
    match rm.run()? {}
}
