# Changelog

All notable changes to RustyLeet are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2027-01-01

Initial public release of **RustyLeet**, an offline-first native Rust desktop app for learning Data Structures & Algorithms deeply.

### Added
- **5-crate Rust workspace** (`dsa-core`, `dsa-content`, `dsa-runner`, `dsa-storage`, `dsa-app`) built on Rust Edition `2024` (`rustc 1.101.0`), `gpui`, `gpui-kit`, `smol`, and `rusqlite`.
- **Native GPUI desktop shell** with the `Full Dota 2` theme (Dark default + Light toggle), bundled offline OFL fonts (`Bricolage Grotesque`, `IBM Plex Sans`, `JetBrains Mono`), 26 custom SVG icons, Study Hub, Topics, split-pane Lesson view, DSA Sheet, Mistake Log, and Quick-Ref drawer (`Ctrl+/` / `Cmd+/`).
- **6 interactive algorithm visualizers** (`Array1D`, `Grid2D`, `LinearNode`, `TreeHeapTrie`, `Graph`, `RecursionTree`) driven by deterministic `trace.json` outputs.
- **Complete Course (59 chapters)** with reasoning-first lessons, static SVG diagrams, and runnable code in **C++20**, **C17**, **Python 3.12+**, and **Java**, plus a dynamic **Complete / Placement Sprint** track toggle that hides `ADVANCED` material.
- **Local code runner** probing `gcc`/`g++`, `clang`/`clang++`, `python3`/`uv`, and `javac`/`java` with a scoped temp directory, `2 s` timeout, and `64 KB` output cap (runs with local user permissions; not sandboxed).
- **520-problem DSA Sheet** with validated free-first external practice links (`LeetCode` free → `GeeksforGeeks` → `Code360` / `NeetCode`).
- **Local SQLite persistence** backing progress tracking, Solve Twice spaced-repetition queue (3-day / 14-day blind re-solves), month-wise activity heatmap, and Mistake Log.
- **Cross-platform native installers and release automation** for Debian/Ubuntu (`.deb`), Fedora/RHEL/openSUSE (`.rpm`), Arch-based Linux (`.pkg.tar.zst`), universal Linux (`.AppImage`), macOS (`aarch64` & `x86_64` `.dmg` with `/Applications` symlink + `.pkg` Installer), and Windows (`.msi`), with `SHA256SUMS.txt` generated on `v*` tag releases.

### Fixed
- **Windows stdin delivery & line endings (`dsa-runner`):** flush and close `ChildStdin` explicitly via `stdin.close().await` so buffered bytes in `blocking::Unblock` are delivered to child processes before EOF, and normalize `\r\n` to `\n` when decoding `stdout`/`stderr` in `RunResult`.
- **Linux RPM packaging (`scripts/package_linux.sh`):** disable RPM debuginfo extraction (`debug_package`, `_enable_debug_packages`, `__debug_install_post`) so repackaging the prebuilt release binary does not fail when `eu-strip` is absent.
- **macOS DMG naming & versioning (`scripts/package_macos.sh`):** derive version from `crates/dsa-app/Cargo.toml` for `Info.plist` and output architecture-specific filenames (`RustyLeet-<version>-<arch>.dmg`).
