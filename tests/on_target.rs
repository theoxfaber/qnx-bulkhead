//! Integration tests that only mean something on QNX 8.0: they create real
//! channels and register real `/dev` paths. Run them on the target with
//! `tools/test-on-target.sh` (from macOS, VM booted). On other hosts this file
//! compiles to nothing.
#![cfg(target_os = "qnx")]

use qnx_bulkhead::channel::{Channel, Received};
use qnx_bulkhead::connection::Connection;
use qnx_bulkhead::resmgr::{Builder, Device};
use qnx_bulkhead::{Errno, Result};
use std::fs::{self, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::os::fd::AsRawFd;
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{mpsc, Arc};
use std::thread;

// ---------------------------------------------------------------- helpers

/// The echo device used by the resource-manager tests (same behaviour as
/// examples/rustecho.rs). Writing bytes that start with `panic` panics.
struct Echo(Vec<u8>);

impl Device for Echo {
    fn read(&mut self, offset: u64, buf: &mut [u8]) -> Result<usize> {
        let start = (offset as usize).min(self.0.len());
        let n = buf.len().min(self.0.len() - start);
        buf[..n].copy_from_slice(&self.0[start..start + n]);
        Ok(n)
    }
    fn write(&mut self, offset: u64, data: &[u8]) -> Result<usize> {
        if data.starts_with(b"panic") {
            panic!("deliberate panic in a test device");
        }
        let offset = offset as usize;
        self.0.truncate(offset);
        self.0.resize(offset, 0);
        self.0.extend_from_slice(data);
        Ok(data.len())
    }
    fn size(&self) -> u64 {
        self.0.len() as u64
    }
}

static NEXT_PATH: AtomicUsize = AtomicUsize::new(0);

/// A resource manager serving `Echo` on its own thread at a fresh path.
struct Served {
    path: String,
    stop: Arc<AtomicBool>,
    thread: Option<thread::JoinHandle<()>>,
}

fn serve(perms: u32) -> Served {
    serve_with(perms, true)
}

fn serve_with(perms: u32, allow_self: bool) -> Served {
    let path = format!(
        "/dev/qb-test-{}-{}",
        std::process::id(),
        NEXT_PATH.fetch_add(1, Ordering::SeqCst)
    );
    let stop = Arc::new(AtomicBool::new(false));
    let (ready_tx, ready_rx) = mpsc::channel();
    let thread = {
        let (path, stop) = (path.clone(), Arc::clone(&stop));
        thread::spawn(move || {
            // The tests open the path from this same process, which QNX only
            // allows with _RESMGR_FLAG_SELF. Safe here: the dispatch thread
            // never opens the path itself. `default_config_serves_other_processes`
            // covers the default (flag off) from a separate process.
            let mut rm = Builder::new(path)
                .permissions(perms)
                .allow_self_resolution(allow_self)
                .attach(Echo(Vec::new()))
                .expect("attach");
            ready_tx.send(()).unwrap();
            while !stop.load(Ordering::SeqCst) {
                rm.run_once().expect("run_once");
            }
            // rm drops here: resmgr_detach.
        })
    };
    ready_rx.recv().unwrap();
    Served {
        path,
        stop,
        thread: Some(thread),
    }
}

impl Served {
    /// As `stop`, for managers without _RESMGR_FLAG_SELF: the wake-up `stat`
    /// has to come from another process.
    fn stop_via_other_process(mut self) {
        self.stop.store(true, Ordering::SeqCst);
        let _ = Command::new("ls").arg(&self.path).output();
        self.thread.take().unwrap().join().unwrap();
    }

    /// Stops the dispatch thread (a `stat` wakes its blocked receive) and
    /// waits for it to drop the manager.
    fn stop(mut self) -> String {
        self.stop.store(true, Ordering::SeqCst);
        let _ = fs::metadata(&self.path);
        self.thread.take().unwrap().join().unwrap();
        self.path.clone()
    }
}

fn write_errno(path: &str, data: &[u8]) -> Option<i32> {
    let mut f = OpenOptions::new().write(true).open(path).unwrap();
    f.write(data).err().and_then(|e| e.raw_os_error())
}

// I/O message numbers from <sys/iomsg.h> (SDP 8.0; same values as the
// bindgen output in src/resmgr/ffi_aarch64.rs).
const IO_WRITE: u16 = 258;
const IO_READ64: u16 = 286;
const IO_WRITE64: u16 = 287;

#[repr(C)]
struct IoHeader64 {
    type_: u16,
    combine_len: u16,
    nbytes: u32,
    xtype: u32,
    nbytes_hi: u32,
}

/// Sends a hand-built I/O message to an open fd (an fd is a connection ID on
/// QNX). Returns MsgSend_r's result: bytes/status, or -errno.
fn raw_send(fd: i32, header: &IoHeader64, payload: &[u8], reply: &mut [u8]) -> i64 {
    let mut msg = Vec::with_capacity(16 + payload.len());
    // SAFETY: IoHeader64 is 16 bytes of plain integers.
    msg.extend_from_slice(unsafe {
        std::slice::from_raw_parts((header as *const IoHeader64).cast::<u8>(), 16)
    });
    msg.extend_from_slice(payload);
    // SAFETY: buffers are valid for the stated lengths.
    unsafe {
        libc::MsgSend_r(
            fd,
            msg.as_ptr().cast(),
            msg.len(),
            reply.as_mut_ptr().cast(),
            reply.len(),
        ) as i64
    }
}

// ------------------------------------------------------- message passing

#[test]
fn send_receive_reply_round_trip() {
    let ch = Arc::new(Channel::new().unwrap());
    let srv = {
        let ch = Arc::clone(&ch);
        thread::spawn(move || {
            let mut buf = [0u8; 64];
            match ch.receive(&mut buf).unwrap() {
                Received::Message(m) => {
                    assert_eq!(m.data, b"ping");
                    m.reply.reply(42, b"pong").unwrap();
                }
                Received::Pulse(p) => panic!("unexpected pulse {p:?}"),
            }
        })
    };
    let conn = Connection::to_local(&ch).unwrap();
    let mut reply = [0u8; 8];
    assert_eq!(conn.send(b"ping", &mut reply).unwrap(), 42);
    assert_eq!(&reply[..4], b"pong");
    srv.join().unwrap();
}

#[test]
fn large_message_is_read_with_read_at() {
    let ch = Arc::new(Channel::new().unwrap());
    let srv = {
        let ch = Arc::clone(&ch);
        thread::spawn(move || {
            let mut buf = [0u8; 64];
            let Received::Message(m) = ch.receive(&mut buf).unwrap() else {
                panic!()
            };
            assert_eq!((m.data.len(), m.total_len), (64, 1000));
            let mut all = vec![0u8; m.total_len];
            assert_eq!(m.reply.read_at(0, &mut all).unwrap(), 1000);
            let sum: u64 = all.iter().map(|&b| u64::from(b)).sum();
            m.reply.reply(sum, b"").unwrap();
        })
    };
    let conn = Connection::to_local(&ch).unwrap();
    let big: Vec<u8> = (0..1000u32).map(|i| (i % 251) as u8).collect();
    let expected: u64 = big.iter().map(|&b| u64::from(b)).sum();
    assert_eq!(conn.send(&big, &mut []).unwrap(), expected);
    srv.join().unwrap();
}

#[test]
fn error_reply_reaches_client() {
    let ch = Arc::new(Channel::new().unwrap());
    let srv = {
        let ch = Arc::clone(&ch);
        thread::spawn(move || {
            let mut buf = [0u8; 64];
            let Received::Message(m) = ch.receive(&mut buf).unwrap() else {
                panic!()
            };
            m.reply.error(Errno::new(libc::EPERM)).unwrap();
        })
    };
    let conn = Connection::to_local(&ch).unwrap();
    assert_eq!(conn.send(b"x", &mut []), Err(Errno::new(libc::EPERM)));
    srv.join().unwrap();
}

#[test]
fn dropped_reply_token_answers_eio() {
    let ch = Arc::new(Channel::new().unwrap());
    let srv = {
        let ch = Arc::clone(&ch);
        thread::spawn(move || {
            let mut buf = [0u8; 64];
            let Received::Message(m) = ch.receive(&mut buf).unwrap() else {
                panic!()
            };
            drop(m.reply);
        })
    };
    let conn = Connection::to_local(&ch).unwrap();
    assert_eq!(conn.send(b"x", &mut []), Err(Errno::new(libc::EIO)));
    srv.join().unwrap();
}

#[test]
fn receive_ids_use_the_upper_32_bits() {
    // QNX 8.0: rcvid_t is 64-bit; libc 0.2.191 declares it c_int (libc#5552).
    let ch = Arc::new(Channel::new().unwrap());
    let srv = {
        let ch = Arc::clone(&ch);
        thread::spawn(move || {
            let mut buf = [0u8; 64];
            let mut ids = Vec::new();
            for _ in 0..3 {
                let Received::Message(m) = ch.receive(&mut buf).unwrap() else {
                    panic!()
                };
                ids.push(m.reply.as_raw());
                m.reply.reply(0, b"").unwrap();
            }
            ids
        })
    };
    let conn = Connection::to_local(&ch).unwrap();
    for _ in 0..3 {
        conn.send(b"x", &mut []).unwrap();
    }
    let ids = srv.join().unwrap();
    eprintln!("receive ids: {:#018x?}", ids);
    assert!(
        ids.iter().all(|&id| i32::try_from(id).is_err()),
        "ids fit in i32: {ids:x?}"
    );
    let low: Vec<u32> = ids.iter().map(|&id| id as u32).collect();
    assert!(
        low.windows(2).all(|w| w[0] == w[1]),
        "low halves differ: {low:x?}"
    );
    assert!(
        ids.windows(2).all(|w| w[0] != w[1]),
        "full ids repeat: {ids:x?}"
    );
}

#[test]
fn small_receive_buffer_is_rejected_before_the_kernel() {
    let ch = Channel::new().unwrap();
    let mut tiny = [0u8; 8];
    assert_eq!(ch.receive(&mut tiny).err(), Some(Errno::new(libc::EINVAL)));
}

// ------------------------------------------------------ resource manager

#[test]
fn write_then_read_back() {
    let s = serve(0o644);
    fs::write(&s.path, b"hello from rust\n").unwrap();
    assert_eq!(fs::read(&s.path).unwrap(), b"hello from rust\n");
    s.stop();
}

#[test]
fn append_goes_to_the_end() {
    let s = serve(0o644);
    fs::write(&s.path, b"first\n").unwrap();
    OpenOptions::new()
        .append(true)
        .open(&s.path)
        .unwrap()
        .write_all(b"second\n")
        .unwrap();
    assert_eq!(fs::read(&s.path).unwrap(), b"first\nsecond\n");
    s.stop();
}

#[test]
fn seek_then_read_uses_the_offset() {
    let s = serve(0o644);
    fs::write(&s.path, b"0123456789").unwrap();
    let mut f = fs::File::open(&s.path).unwrap();
    f.seek(SeekFrom::Start(6)).unwrap();
    let mut rest = String::new();
    f.read_to_string(&mut rest).unwrap();
    assert_eq!(rest, "6789");
    s.stop();
}

#[test]
fn stat_reports_device_size_and_mode() {
    let s = serve(0o640);
    fs::write(&s.path, b"twelve bytes").unwrap();
    let md = fs::metadata(&s.path).unwrap();
    use std::os::unix::fs::{FileTypeExt, PermissionsExt};
    assert_eq!(md.len(), 12);
    assert!(md.file_type().is_char_device());
    assert_eq!(md.permissions().mode() & 0o7777, 0o640);
    s.stop();
}

#[test]
fn non_owner_can_read_but_not_write_0644() {
    let s = serve(0o644);
    fs::write(&s.path, b"data\n").unwrap();
    let read = Command::new("on")
        .args(["-u", "qnxuser", "cat", &s.path])
        .output()
        .unwrap();
    assert!(read.status.success(), "{read:?}");
    assert_eq!(read.stdout, b"data\n");
    let write = Command::new("on")
        .args(["-u", "qnxuser", "sh", "-c", &format!("echo x > {}", s.path)])
        .output()
        .unwrap();
    assert!(!write.status.success());
    let err = String::from_utf8_lossy(&write.stderr);
    assert!(err.contains("Permission denied"), "{err}");
    s.stop();
}

#[test]
fn panicking_device_gives_eio_and_keeps_serving() {
    let s = serve(0o644);
    fs::write(&s.path, b"before\n").unwrap();
    assert_eq!(write_errno(&s.path, b"panic now"), Some(libc::EIO));
    // The same manager still serves, and its state is as the panic left it.
    assert_eq!(fs::read(&s.path).unwrap(), b"before\n");
    fs::write(&s.path, b"after\n").unwrap();
    assert_eq!(fs::read(&s.path).unwrap(), b"after\n");
    s.stop();
}

#[test]
fn io_write64_and_io_read64_reach_the_device() {
    let s = serve(0o644);
    let f = OpenOptions::new()
        .read(true)
        .write(true)
        .open(&s.path)
        .unwrap();
    let w = IoHeader64 {
        type_: IO_WRITE64,
        combine_len: 0,
        nbytes: 9,
        xtype: 0,
        nbytes_hi: 0,
    };
    assert_eq!(raw_send(f.as_raw_fd(), &w, b"via write", &mut []), 9);
    let mut f2 = fs::File::open(&s.path).unwrap();
    f2.seek(SeekFrom::Start(0)).unwrap();
    let r = IoHeader64 {
        type_: IO_READ64,
        combine_len: 0,
        nbytes: 64,
        xtype: 0,
        nbytes_hi: 0,
    };
    let mut out = [0u8; 64];
    let n = raw_send(f2.as_raw_fd(), &r, b"", &mut out);
    assert_eq!(n, 9);
    assert_eq!(&out[..9], b"via write");
    s.stop();
}

#[test]
fn write_claiming_more_than_it_carries_is_ebadmsg() {
    let s = serve(0o644);
    let f = OpenOptions::new().write(true).open(&s.path).unwrap();
    // A plain _IO_WRITE header is the first 12 bytes of IoHeader64 plus the
    // 4-byte `zero` field: same size and layout.
    let lie = IoHeader64 {
        type_: IO_WRITE,
        combine_len: 0,
        nbytes: 100,
        xtype: 0,
        nbytes_hi: 0,
    };
    assert_eq!(
        raw_send(f.as_raw_fd(), &lie, b"short", &mut []),
        -i64::from(libc::EBADMSG)
    );
    s.stop();
}

#[test]
fn dropping_the_manager_removes_the_path() {
    let s = serve(0o644);
    assert!(fs::metadata(&s.path).is_ok());
    let path = s.stop();
    assert_eq!(
        fs::metadata(&path).err().and_then(|e| e.raw_os_error()),
        Some(libc::ENOENT)
    );
}

#[test]
fn default_config_is_invisible_to_its_own_process() {
    // QNX skips a server when the server's own process resolves its path,
    // unless _RESMGR_FLAG_SELF is set (Builder::allow_self_resolution).
    let s = serve_with(0o644, false);
    assert_eq!(
        fs::metadata(&s.path).err().and_then(|e| e.raw_os_error()),
        Some(libc::ENOENT)
    );
    s.stop_via_other_process();
}

#[test]
fn default_config_serves_other_processes() {
    let s = serve_with(0o666, false);
    let w = Command::new("sh")
        .args(["-c", &format!("echo from-another-process > {}", s.path)])
        .status()
        .unwrap();
    assert!(w.success());
    let r = Command::new("cat").arg(&s.path).output().unwrap();
    assert_eq!(r.stdout, b"from-another-process\n");
    s.stop_via_other_process();
}
