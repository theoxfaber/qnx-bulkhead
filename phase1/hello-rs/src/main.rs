//! Phase 1 toolchain proof: std + libc + a raw QNX kernel call from Rust.
fn main() {
    let u = std::process::Command::new("uname").arg("-a").output().map(|o| o.stdout);
    println!("hello from Rust on QNX (std ok), pid {}", std::process::id());
    if let Ok(out) = u {
        print!("uname: {}", String::from_utf8_lossy(&out));
    }
    // Proves libc's neutrino bindings are present for target_os = "qnx".
    let chid = unsafe { libc::ChannelCreate(0) };
    println!("ChannelCreate(0) = {chid}");
    if chid >= 0 {
        println!("ChannelDestroy = {}", unsafe { libc::ChannelDestroy(chid) });
    }
    println!("cfg target_os = {}", std::env::consts::OS);
}
