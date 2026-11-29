# QNX 8.0 development environment on an Apple Silicon Mac

How this project is built and tested on a MacBook Air M2. Every step below is
marked **verified** (we ran it and saw the output) or **not yet verified**.

> **Support status, stated plainly.** QNX's SDP 8.0 host docs say
> *"QNX SDP 8.0 doesn't support macOS"* and *"QNX SDP isn't supported on host
> systems that use ARM processors"*
> ([install_host](https://www.qnx.com/developers/docs/8.0/com.qnx.doc.qnxsdp.quickstart/topic/install_host.html)).
> QNX's own blog, [How to Use macOS to Develop for QNX](https://qnx.software/en/blog/2026/how-to-use-macos-to-develop-for-qnx),
> documents a workaround: QNX Software Center for macOS downloads the SDP plus
> the **Linux** host tools, and those run inside an `linux/amd64` Docker
> container ([qnx/projects/docker-mac](https://gitlab.com/qnx/projects/docker-mac)).
> That is the path used here.

## 0. Prerequisites on the Mac

| Need | Why | Status |
| :--- | :--- | :--- |
| **≥ 30 GB free disk** | SDP 8.0 + Linux host tools + Docker image + QEMU image (QNX quotes ~10 GB for a QEMU image build alone) | not yet verified |
| Docker Desktop, Rosetta enabled | runs the x86_64 Linux QNX tools | installed |
| `brew install qemu` | boots the QNX target | installed (QEMU 11.0.1, `hvf` available) |
| rustup | Rust toolchains | installed |

## 1. Free QNX Everywhere licence (you do this)

1. Go to <https://www.qnx.com/getqnx>.
2. Log in, or click **create a myQNX account**, then return to the page.
3. Fill in the **QNX Everywhere licence form** and accept the
   *QNX Development License – Non-Commercial (QDL) for SDP 8.0*.
4. Wait for the licence. QNX says to "allow up to 1 hour" for it to appear in
   your myQNX profile after deployment. Check **myQNX → License Manager**: it
   must show as **deployed to you**, or QSC downloads will be refused.

Eligibility: individual, non-commercial use (hobby, learning, academic). A
hackathon entry under an MIT licence is non-commercial personal work.

## 2. QNX Software Center (QSC) and SDP 8.0 (you do this)

1. Download **QNX Software Center for macOS Hosts** from myQNX
   (<https://www.qnx.com/download/feature.html?programid=58068>) and install it.
2. Open QSC, log in with myQNX, and open **License** to activate the licence.
3. Home → **Add Installation...** → **QNX Software Development Platform 8.0
   [com.qnx.qnx800]** → Next → install to **`/Users/apple/qnx800`**.
4. Left sidebar checkmark (**Manage Installation**) → **Available** → search
   `Host Tools` → install **QNX SDP Host Tools (Linux 64-bit)**.
5. Also in **Available**, search `qemu` and `rust` and tell me the exact
   package names you see. We need a QEMU target-image package for building the
   VM and want to know whether QNX ships its own Rust toolchain for 8.0.

## 3. Build container (I can run this once step 2 is done)

```zsh
git clone https://gitlab.com/qnx/projects/docker-mac.git ~/Documents/qnx-docker-mac
cd ~/Documents/qnx-docker-mac/docker-mac
./docker-build-qnx-image.sh       # image "qnx800", --platform linux/amd64
./docker-create-container.sh      # container "qnx-build", mounts $HOME, --privileged --net=host
```

Inside the container, the SDP environment is loaded with
`source ~/qnx800/qnxsdp-env.sh`. Status: **not yet verified.**

## 4. Target architecture: `aarch64le`

| | `aarch64le` | `x86_64` |
| :--- | :--- | :--- |
| QEMU on an M2 | Same ISA as the host: can use Apple's Hypervisor.framework (`-accel hvf`), near-native speed | Full software emulation (TCG), several times slower |
| Official QNX QEMU image docs | Not covered | Covered, but for **Ubuntu + KVM + bridge networking** only |
| Matches QNX's macOS blog | Yes (it compiles with `ntoaarch64-gcc`) | No |

**Choice: `aarch64le`.** It's the only option that runs fast on this machine,
and real QNX automotive/embedded deployments are overwhelmingly ARM.
**Risk:** nobody documents QNX 8.0 under `hvf`. If the image doesn't boot
under `hvf` within a time-box, we run the *same* aarch64 image under TCG
(slower, but no rebuild). x86_64 is the last fallback.

## 5. QEMU target (not yet verified)

The QEMU image is generated inside the container with QNX's `mkqnximage`
tool, then booted from macOS with `qemu-system-aarch64`. The exact
`mkqnximage` options and QEMU command line will be written here **after** we
have run them and inspected the generated launch script. They aren't guessed in
advance.

## 6. Toolchain proof: hello world in C (not yet verified)

```zsh
docker exec -it qnx-build bash -lc "$HOME/Documents/qnx-ipc-rs/phase0/build-hello.sh aarch64le"
# then copy phase0/out/hello-aarch64le to the target and run it
```

## 7. Rust toolchain (not yet verified)

Upstream Rust names the QNX 8.0 targets **`aarch64-unknown-qnx`** and
**`x86_64-pc-qnx`** (`target_os = "qnx"`; checked with `rustc 1.100.0
--print target-list`). The old `*-nto-qnx800` names no longer exist upstream.
They are Tier 3, so building needs nightly with `-Zbuild-std`, plus QNX's
`qcc` as the linker, inside the container.

If QSC offers a QNX-shipped Rust toolchain, we compare the two. Note that
an older QNX-shipped `rustc` may report `target_os = "nto"`, which current
`libc` does not treat as QNX 8 (see PRIOR-ART.md). That would affect which
`libc` version we pin.
