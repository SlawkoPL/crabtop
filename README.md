# CrabTOP 🦀

**Your lightweight CLI system utility manager written in Rust.**

![Rust](https://img.shields.io/badge/built_with-Rust-orange?logo=rust)
![Platform](https://img.shields.io/badge/platform-Windows-blue?logo=windows)
![License](https://img.shields.io/badge/license-MIT-green)

> A fast, zero-garbage-collector terminal resource monitor built from scratch to explore systems programming in Rust.

---

## ✨ Features

* **Live System Metrics:** Real-time CPU usage, RAM consumption (GB & %), thread count, and active process counter.
* **Non-blocking Controls:** Instant keyboard input powered by `crossterm` (press `q` to quit cleanly).
* **Lightweight:** Minimal resource footprint using `sysinfo`.
* **Updated** Display 10 processes with CPU Usage and PID.

## 📸 Preview

![CrabTOP preview](imgs/preview.png)

## 🚀 Quick Start

Make sure you have [Rust & Cargo](https://rustup.rs/) installed.

```bash
# Clone the repository
git clone [https://github.com/SlawkoPL/crabtop.git](https://github.com/SlawkoPL/crabtop.git)
cd crabtop

# Run in release mode for best performance
cargo run --release
```

![CrabTOP](imgs/rust_ferris.png)
