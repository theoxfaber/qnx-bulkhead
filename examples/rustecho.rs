//! Milestone M2 demo: a resource manager written entirely in Rust.
//!
//! Registers `/dev/rustecho`. Whatever is written to it is stored, and reads
//! return it. Every `read`/`write` arrives as a QNX message to this process.
//!
//! On the QNX target (as root):
//! ```sh
//! ./rustecho &
//! echo "hello from rust" > /dev/rustecho
//! cat /dev/rustecho
//! ```

use qnx_ipc::resmgr::{Builder, Device};
use qnx_ipc::Result;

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
        Ok(n)
    }

    fn write(&mut self, offset: u64, data: &[u8]) -> Result<usize> {
        if offset == 0 {
            self.data.clear();
        }
        self.data.extend_from_slice(data);
        Ok(data.len())
    }

    fn size(&self) -> u64 {
        self.data.len() as u64
    }
}

fn main() -> Result<()> {
    let manager = Builder::new("/dev/rustecho")
        .permissions(0o666)
        .attach(Echo { data: Vec::new() })?;
    eprintln!("rustecho: serving /dev/rustecho");
    match manager.run()? {}
}
