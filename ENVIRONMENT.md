# QNX 8.0 Development Environment on macOS (Apple Silicon / M2)

This guide covers obtaining a free **QNX Everywhere** non-commercial license, installing **QNX SDP 8.0** and its Rust/C host tools on an Apple Silicon Mac (M2), and booting a QNX 8.0 target in **QEMU**.

> **Key Constraint:** QNX SDP 8.0 host compiler tools (`qcc`, `nto*-gcc`, `mkqnximage`, and the QNX Rust toolchain package) are distributed for **Linux x86_64** and **Windows x86_64**—not natively for macOS. On macOS, the official QNX workflow uses **QNX Software Center (macOS)** to download the SDP + Linux Host Tools, paired with a **Linux Docker container** (`linux/amd64`) to run the cross-compiler.
>
> Reference: [How to Use macOS to Develop for QNX (QNX Blog)](https://qnx.software/en/blog/2026/how-to-use-macos-to-develop-for-qnx)

---

## 1. Obtain a Free QNX Everywhere Non-Commercial License

1. Navigate to the QNX Everywhere portal:
   - Landing page: https://qnx.software/en/developers/get-started/qnx-everywhere
   - Direct license portal: https://www.qnx.com/getqnx
   - QNX Everywhere docs: https://www.qnx.com/developers/docs/qnxeverywhere/introduction.html
2. Sign in to your **myQNX** account (or create one if you do not have one).
3. Request and accept the **QNX Everywhere** non-commercial license for QNX SDP 8.0, and deploy it to yourself in the **QNX License Manager** (confirm it shows as deployed to your account).

---

## 2. Install QNX Software Center, SDP 8.0, and Linux Host Tools on macOS

1. **Install prerequisites on macOS:**
   - **Docker Desktop for Mac**: https://www.docker.com/get-started/ (ensure Rosetta 2 / `linux/amd64` emulation is enabled in Docker Desktop settings on Apple Silicon so the x86_64 Linux container runs cleanly).
   - **QNX Software Center (QSC) for macOS Hosts**: Download from your myQNX account downloads page, install, and log in with your myQNX credentials.
   - *(Optional)* **Visual Studio Code** + the **QNX Toolkit** extension if you want IDE integration.
2. **Activate your license in QSC:**
   - Open QSC, go to the **License** page, and activate your QNX Everywhere license.
3. **Install QNX SDP 8.0:**
   - On QSC's Home page, click **Add Installation...**.
   - Select **QNX Software Development Platform 8.0** (`com.qnx.qnx800`).
   - Install to the recommended path: `/Users/<username>/qnx800`.
4. **Add Linux Host Tools (required for the macOS Docker build environment):**
   - In QSC, open **Manage Installation** (left sidebar checkmark icon) -> **Available** tab.
   - Search for `Host Tools` and install **QNX SDP Host Tools (Linux 64-bit)**.
5. **Add the QNX Rust Toolchain package:**
   - In QSC **Available** tab, search for `Rust` and install the QNX 8.0 Rust toolchain package for Linux 64-bit (e.g., `com.qnx.qnx800.host.linux.x86_64.rust`, which ships `rustc 1.85.1` with QNX 8.0 targets).
   - *(Note: Exact package ID for Linux host Rust is inferred from the Windows package ID `com.qnx.qnx800.host.win.x86_64.rust` documented in `qnx-crate-atlas`; verify the exact name in QSC.)*

---

## 3. Set Up the Linux Build Container on macOS

QNX maintains an official macOS Docker setup repository:
- **Repo:** https://gitlab.com/qnx/projects/docker-mac

1. Clone or download `https://gitlab.com/qnx/projects/docker-mac`.
2. Build the Ubuntu-based `qnx800` Docker image:
   ```zsh
   ./docker-build-qnx-image.sh
   ```
3. Create and start the `qnx-build` container (this mounts your macOS `$HOME` directory—including `~/qnx800`—into the container):
   ```zsh
   ./docker-create-container.sh
   ```
4. Inside the container, source the SDP environment before building C or Rust code:
   ```bash
   source ~/qnx800/qnxsdp-env.sh
   ```

---

## 4. Target Architecture Choice: `aarch64le` vs `x86_64` on Apple Silicon (M2)

| Dimension | `aarch64le` (`aarch64-unknown-nto-qnx800`) | `x86_64` (`x86_64-pc-nto-qnx800`) |
| :--- | :--- | :--- |
| **QEMU on M2 Mac** | **Native ISA.** Runs with Apple `Hypervisor.framework` (`-accel hvf`) at near-native speed. | **Emulated ISA.** Requires `qemu-system-x86_64` software TCG translation on M2 (no HVF), which is significantly slower. |
| **QNX QSTI Support** | Supported via `mkqnximage --type=qemu --arch=aarch64le` (and Raspberry Pi 4/5). | Default architecture in QNX's official QEMU Quick Start Target Image (QSTI) guide. |
| **Rust Ecosystem Status** | 94.8% of top 500 crates build with `qnx-crate-atlas` patches (known `aws-lc-rs` `OPENSSL_cpuid_setup` link issue on aarch64). | 95.0% of top 500 crates build with `qnx-crate-atlas` patches; most QEMU test harnesses (`qnx-crate-atlas`) run on `x86_64` KVM. |

**Recommendation for M2 Mac:**
- Use **`aarch64le`** (`aarch64-unknown-nto-qnx800`) as your primary QEMU target on Apple Silicon so you get hardware-accelerated virtualization via `-accel hvf`.
- Keep **`x86_64`** (`x86_64-pc-nto-qnx800`) as a secondary CI/cross-compile target (using `cargo check` / `cargo build --target x86_64-pc-nto-qnx800`) if you also test on Linux x86_64 KVM hosts.

---

## 5. Build and Boot a QNX 8.0 Target in QEMU on macOS

Official QSTI QEMU docs: https://www.qnx.com/developers/docs/qnxeverywhere/com.qnx.doc.target_images/topic/qsti_qemu/about.html
Community QEMU VM setup reference: https://github.com/openqnx/oss (see `docs/qemu-test-vms.md` in that repo).

1. **Install QEMU on macOS (Homebrew):**
   ```zsh
   brew install qemu
   ```
   This provides `qemu-system-aarch64` (with `hvf` support) and `qemu-system-x86_64`.

2. **Generate a QNX 8.0 QEMU image inside the Linux `qnx-build` container:**
   ```bash
   source ~/qnx800/qnxsdp-env.sh
   mkdir -p ~/qnx-vm-aarch64 && cd ~/qnx-vm-aarch64
   mkqnximage --type=qemu --arch=aarch64le
   ```
   *(Replace `--arch=aarch64le` with `--arch=x86_64` if you specifically need an x86_64 image.)*

3. **Boot the image from macOS:**
   `mkqnximage` generates an output directory with the IFS/disk image and a launch script/README. On macOS M2, launch `qemu-system-aarch64` with `-accel hvf -cpu host` (or `-machine virt` per the generated `mkqnximage` flags) and forward SSH/telnet ports so you can `scp` compiled Rust binaries into `/tmp` or `/data` on the QNX target and execute them.

   *(Exact `qemu-system-aarch64` flags depend on the image layout produced by your installed version of `mkqnximage`; inspect the `mkqnximage` output directory's generated script/README before running.)*
