//! Milestone M2 demo: a resource manager written entirely in Rust.
//!
//! Registers `/dev/rustecho` (mode 0644, owner root). Bytes written to it are
//! stored and reads return them. Every `open`/`read`/`write` from any process
//! arrives as a QNX message to this one. Writing anything that starts with
//! `panic` makes the handler panic on purpose: that client gets `EIO`, and the
//! server keeps serving everyone else.
//!
//! On the QNX target (as root):
//! ```sh
//! ./rustecho &
//! echo "hello from rust" > /dev/rustecho
//! cat /dev/rustecho
//! ```

use qnx_bulkhead::resmgr::{Builder, Device};
use qnx_bulkhead::Result;

struct Echo {
    data: Vec<u8>,
}

impl Device for Echo {
    fn read(&mut self, offset: u64, buf: &mut [u8]) -> Result<usize> {
        let start = usize::try_from(offset)
            .unwrap_or(usize::MAX)
            .min(self.data.len());
        let n = buf.len().min(self.data.len() - start);
        buf[..n].copy_from_slice(&self.data[start..start + n]);
        eprintln!("rustecho: read  offset {offset:>3} -> {n} bytes");
        Ok(n)
    }

    fn write(&mut self, offset: u64, data: &[u8]) -> Result<usize> {
        if data.starts_with(b"panic") {
            panic!("deliberate panic in Device::write (demo)");
        }
        let offset = usize::try_from(offset).unwrap_or(usize::MAX);
        self.data.truncate(offset);
        self.data.resize(offset, 0);
        self.data.extend_from_slice(data);
        eprintln!(
            "rustecho: write offset {offset:>3} <- {} bytes (size now {})",
            data.len(),
            self.data.len()
        );
        Ok(data.len())
    }

    fn size(&self) -> u64 {
        self.data.len() as u64
    }
}

fn main() -> Result<()> {
    let manager = Builder::new("/dev/rustecho")
        .permissions(0o644)
        .attach(Echo { data: Vec::new() })?;
    eprintln!(
        "rustecho: serving /dev/rustecho (pid {})",
        std::process::id()
    );
    match manager.run()? {}
}
