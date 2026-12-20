# Smoozy

A desktop app that turns a rented Linux GPU server into a personal Blender render farm.

[Website & Help](https://smoozy.app) · [Downloads](https://github.com/a-kislyakov/Smoozy/releases)

Rent a GPU server from any provider that gives you SSH access, add it with your SSH key, and Smoozy handles the rendering workflow directly between your computer and your server — no account, no subscription, no middleman.

## What it does

- **Dependency check & smart uploads.** Scans `.blend` files for missing linked files before rendering, remaps paths for Linux, and skips assets already on the server.
- **Persistent server queue.** Queue jobs, render a single test frame first, and change render settings without reopening Blender. Close Smoozy or lose your connection — the server keeps rendering and reconnects when you return.
- **Automatic resumable downloads.** Downloads finished frames automatically and resumes interrupted transfers.
- **Telegram notifications & control.** Connect your own Telegram bot for progress updates, frame previews, alerts, and basic job control from your phone.
- **Server setup.** Installs system packages, NVIDIA drivers where supported, and official Blender 4.5+ (or a Linux Blender archive you upload) side by side on Ubuntu and Debian. On other Linux distributions, it connects and lets you browse files.

**What it doesn’t do:** rent servers for you, split one frame or job across multiple servers, or install Blender add-ons. On Windows, passphrase-protected SSH keys are not supported yet.

## Download

Pre-built downloads are on the [Releases page](https://github.com/a-kislyakov/Smoozy/releases) (or at [smoozy.app](https://smoozy.app)):

- **macOS** — Apple silicon, macOS 11 or newer (`Smoozy-macos.zip`, signed and notarized)
- **Windows** — Windows 10 or newer, 64-bit Intel or AMD (`smoozy-desktop-windows.exe`)
- **Linux** — `.deb` packages for Ubuntu 24.04, Ubuntu 26.04, and Debian 13 (64-bit Intel or AMD)

Smoozy checks this repository for updates on launch and every three hours while open, and asks before installing anything.

## About the repo

I’m a 3D artist, not a developer — Smoozy was born out of necessity on an old MacBook Pro and built iteratively over months with AI coding agents. Every feature started as written specs, architecture rules, and tests before code was written; those planning and design documents live in `Preparation/` beside the Rust and web code in `App/`. (More background at [smoozy.app/about](https://smoozy.app/about).)

And about the name: in Russian, *smoozy* is how you pronounce *smoothie* — which is what you make in a blender.

## Build from source

Keep `App/`, `Preparation/`, and the root `COPYING` file together: the desktop build runs `App/Release/notices.py` to embed `COPYING` and generate third-party licence notices from Cargo’s lockfile, and the test suite reads `Preparation/`.

### Requirements

- **Rust** (`1.98.0`) via `rustup` (pinned in `App/rust-toolchain.toml`) and **Python 3.9 or newer** (`python3` on macOS/Linux, `python` on Windows).
- **Node.js and `npm`** if bundling a macOS `.app` or Linux `.deb` with Tauri (`@tauri-apps/cli@2.11.4`).
- **On Ubuntu or Debian**, the system packages used in `.github/workflows/desktop-build.yml`:

  ```sh
  sudo apt-get update
  sudo apt-get install -y build-essential curl wget file \
    libgtk-3-dev libwebkit2gtk-4.1-dev librsvg2-dev patchelf libxdo-dev libssl-dev
  ```

### Build the desktop app

From `App/`:

```sh
cargo build --release --locked -p smoozy-desktop
```

To bundle a macOS `.app` or Linux `.deb`, run from `App/Desktop app and delivery`:

```sh
npm install --no-save @tauri-apps/cli@2.11.4
npx tauri build --config tauri.conf.json -- --locked
```

On Windows, Smoozy ships the standalone `smoozy-desktop.exe` beside `COPYING` and `THIRD-PARTY-LICENSES.txt` (see `.github/workflows/desktop-build.yml`).

### Build and test your own server program

A `--release` build of `smoozy-desktop` only installs a `smoozy-server` binary listed in a manifest signed by the maintainer’s offline release key — it never installs an unsigned server binary.

To run your own `smoozy-server` without the maintainer’s signing key, compile it as a static Linux binary (`x86_64-unknown-linux-musl`, with `clang` installed as configured in `App/.cargo/config.toml`) and launch a debug build of `smoozy-desktop` pointed at a separate data folder:

```sh
rustup target add x86_64-unknown-linux-musl
cd App
CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld \
  cargo build --release --locked --target x86_64-unknown-linux-musl -p smoozy-server
cargo build --locked -p smoozy-desktop
./target/debug/smoozy-desktop \
  --throwaway-copy=/path/to/test-data \
  --desk-program=./target/x86_64-unknown-linux-musl/release/smoozy-server
```

On macOS, `bash "App/Build a test copy.sh"` builds both from `main` into `~/Applications/Smoozy Test.app` (requires the `x86_64-unknown-linux-musl` Rust target, Python 3, `clang`, and at least 10 GB of free disk space).

### Maintainer-only steps

Signing and notarizing the macOS bundle with Apple Developer ID (`smoozy-release sign-the-mac-bundle`), signing release manifests and desktop update files (`smoozy-release compose`), and publishing official releases here require the maintainer’s keys and accounts. Everything else builds straight from this repository.

## Problems & contributions

Bug reports, ideas, and pull requests are welcome at [github.com/a-kislyakov/Smoozy](https://github.com/a-kislyakov/Smoozy). Read [CONTRIBUTING.md](CONTRIBUTING.md) before opening an issue, sending a change, or running the test suite.

## Licence

Copyright © 2026 Alexander Kislyakov — free software under the GNU General Public License, version 3 or any later version (see `COPYING`), with no warranty.

Blender is made by the Blender Foundation. Smoozy is not made or endorsed by them.
