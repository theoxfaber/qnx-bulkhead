# Versions used for every result in this repository

Recorded 2026-11-30 from the actual machines (commands in parentheses).

## Host (macOS)

| Component | Version |
| :--- | :--- |
| Machine | MacBook Air M2, macOS 27.0 (`sw_vers`) |
| QEMU | 11.0.1 (`qemu-system-aarch64 --version`), TCG, `-machine virt-7.2 -cpu cortex-a57` |
| Colima | 0.10.3, vz + Rosetta (`colima version`) |
| Docker engine | 29.5.2 (`docker version`) |

## Build container (`docker/Dockerfile`, linux/amd64 under Rosetta)

| Component | Version |
| :--- | :--- |
| OS | Ubuntu 24.04.5 LTS |
| Rust | `nightly-2026-11-29` = rustc 1.102.0-nightly (6181cc4f0 2026-11-28), pinned in `rust-toolchain.toml` |
| Rust target | `aarch64-unknown-qnx` (Tier 3, `-Zbuild-std=core,alloc,std,panic_abort`) |
| `libc` crate | 0.2.191 |
| qcc / gcc | `ntoaarch64-gcc (QNX8.0.0-ra7e8d3cd2255b7b0fd7ed75b5fd7082edd813c9d-1008) 12.2.0` (`qcc -V`: `12.2.0,gcc_ntoaarch64le`) |
| bindgen | bindgen-cli 0.73.2 with Ubuntu clang 18.1.3 |
| QNX Software Center | 2.0.4 (v202501021438), Linux build |

## QNX SDP 8.0 packages (`qnxsoftwarecenter_clt -listInstalled`)

| Package | Version |
| :--- | :--- |
| `com.qnx.qnx800` (SDP 8.0 baseline) | 8.0.0.00141T202311271501L |
| `com.qnx.qnx800.host.mkqnximage` | 0.6.0.06031T202610011839L |
| `com.qnx.qnx800.target.qemuvirt` | 0.2.1.00087T202507241124L |
| `com.qnx.qnx800.target.base.startup` | 0.2.0.00206T202610012317L |
| `com.qnx.qnx800.target.base.libstartup` | 1.3.0.00024T202610012310L |
| `com.qnx.qnx800.target.driver.virtio` | 0.1.0.02005T202411230033L |
| `com.qnx.qnx800.target.driver.virtio.devb` | 0.1.0.00011T202411230104L |
| `com.qnx.qnx800.target.driver.virtio.devc` | 0.1.4.00052T202606191407L |
| `com.qnx.qnx800.target.driver.virtio.startup` | 0.1.0.00021T202411230047L |
| `com.qnx.qnx800.target.net.devsvirtio` | 0.6.0.00014T202610210541L |

## Target (as reported by the running VM)

```
$ uname -a
QNX qnxrust 8.0.0 2026/10/30-09:09:47EDT QEMU_virt aarch64le
$ pidin info
CPU:AARCH64 Release:8.0.0  FreeMem:859MB/1024MB BootTime:Nov 29 19:41:01 UTC 2026
Processor1: 1092604016 Cortex-A57 0MHz FPU
```
