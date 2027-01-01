<p align="center">
  <img src="assets/brand/rustyleet-logo.svg" width="96" height="96" alt="RustyLeet logo" />
</p>

<h1 align="center">RustyLeet</h1>

<p align="center">
  A free, open-source, offline-first native desktop app for learning Data Structures &amp; Algorithms deeply — built in Rust with <code>gpui</code> + <code>gpui-kit</code>.
</p>

<p align="center">
  <a href="LICENSE-MIT">MIT (code)</a> ·
  <a href="LICENSE-CC-BY-SA-4.0">CC BY-SA 4.0 (content &amp; art)</a> ·
  <a href="docs/superpowers/specs/2026-12-30-rustyleet-design.md">Design Spec</a> ·
  <a href="AGENTS.md">AGENTS.md</a>
</p>

---

## Why RustyLeet

Most DSA tools fall into one of two extremes: shallow problem checklists or dense static PDFs. **RustyLeet** pairs reasoning-first written lessons with synchronized, step-by-step interactive algorithm visualizers and real local compilation using the compilers already installed on your machine — zero cloud accounts, zero Electron/Chromium bundle.

### What's inside (v1)
- **Complete Course** out of the box (Foundations through Dynamic Programming &amp; Strings; Competitive Programming excluded) with a dynamic **Complete / Placement Sprint** track toggle that hides `ADVANCED` chapters and sections.
- **4 portable languages:** **C++20** (portable `<bit>`, no GCC-only builtins, no `<bits/stdc++.h>`, no `using namespace std;`), **C17**, **Python 3.12+**, and **Java** (tested with OpenJDK 25).
- **GCC + Clang parity:** auto-probes and supports both `gcc`/`g++` and `clang`/`clang++` with portable flags and optional `-fsanitize=address,undefined` debug runs.
- **6 reusable native GPUI visualizers:** `Array1D`, `Grid2D`, `LinearNode`, `TreeHeapTrie`, `Graph`, and `RecursionTree` — driven by deterministic `trace.json` emitted by the real reference code.
- **520-problem DSA Sheet:** free-first external practice links (`LeetCode` free → `GeeksforGeeks` → `Code360` / `NeetCode`; LeetCode Premium items automatically route to free alternatives).
- **Study Hub, Mistake Log &amp; Quick-Reference Drawer:** SQLite-backed **Solve Twice** spaced-repetition queue (3-day / 14-day blind re-solves), compact LeetCode-style month-wise practice streak heatmap, taggable Mistake Log, and a canonical *Constraint → Complexity* + standard-library drawer (`Ctrl+/` / `Cmd+/`).
- **Locked `Full Dota 2` theme** (Dark default + Light counterpart), bundled offline OFL fonts (`Bricolage Grotesque`, `IBM Plex Sans`, `JetBrains Mono`), and 26 custom validated SVG icons.

## Workspace Layout

```text
RustyLeet/
├── crates/
│   ├── dsa-core/       # Domain models, track filter rules, DSA Sheet schema, trace.json serde types
│   ├── dsa-content/    # Disk loader (DSA_CONTENT_DIR override), frontmatter/directive parser & validator
│   ├── dsa-runner/     # PATH prober (gcc/g++, clang/clang++, python3/uv, javac/java) & temp-dir executor
│   ├── dsa-storage/    # Local SQLite (rusqlite) progress, Solve Twice, Mistake Log, activity heatmap
│   └── dsa-app/        # gpui + gpui-kit native shell, 6 visualizers, 5 views + Quick-Ref drawer
├── content/            # Original CC-BY-SA-4.0 Markdown lessons & static SVG diagrams
├── snippets/           # Original MIT runnable code: snippets/<vol>/<slug>/{cpp,c,py,java} + tests/trace
├── sheet/              # 520-problem DSA Sheet JSON with verified free-first URLs
├── icons/              # 26 validated custom UI icons (icons/svg/*.svg, icons/catalog.html)
├── assets/
│   ├── brand/          # Hero app logo SVG (rustyleet-logo.svg) & monochrome mark
│   └── fonts/          # Bundled offline OFL fonts (Bricolage Grotesque, IBM Plex Sans, JetBrains Mono)
├── mockups/            # Approved interactive HTML visual reference (Full Dota 2)
├── scripts/            # verify_chapter.sh, verify_sheet.py, package_{linux,arch,macos}.sh
├── wix/                # WiX v3 template metadata for the Windows MSI (cargo-wix)
└── docs/superpowers/   # Design specification
```

## Prerequisites

- **Rust toolchain:** `rustc 1.101.0+` (Edition `2024`)
- **Optional local compilers/runtimes** (probed automatically on `PATH` for running snippets locally):
  - C/C++: `gcc`/`g++` or `clang`/`clang++`
  - Python: `python3` (3.12+) or `uv`
  - Java: `javac` + `java` (OpenJDK 17–25+)

> **Linux Vulkan note:** `gpui` renders via Vulkan on Linux. On headless machines, VMs, or older GPUs without hardware Vulkan drivers, install Mesa's software Vulkan ICD (**`lavapipe`** / `mesa-vulkan-drivers`) so RustyLeet launches cleanly without GPU acceleration:
>
> ```bash
> sudo apt install mesa-vulkan-drivers
> VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.x86_64.json cargo run -p dsa-app
> ```
>
> With the usual distro build packages installed (`libxkbcommon-x11-dev`, `libxkbcommon-dev`, `libwayland-dev`, `libxcb1-dev`, `pkg-config`), no `LIBRARY_PATH` workaround is needed.

> **Execution boundary:** User code runs inside a scoped temporary directory with a `2 s` timeout and `64 KB` output cap, **with your local user permissions** (it is not VM/container sandboxed).

## Installing Prebuilt Releases

Download the installer for your platform from the [GitHub Releases](https://github.com/RevanRaoK/RustyLeet/releases) page:

- **Debian / Ubuntu / Linux Mint / Pop!_OS (`.deb`):** `sudo apt install ./RustyLeet-<version>-x86_64.deb`
- **Fedora / RHEL / openSUSE (`.rpm`):** `sudo dnf install ./RustyLeet-<version>-x86_64.rpm`
- **Arch / EndeavourOS / Manjaro / CachyOS (`.pkg.tar.zst`):** `sudo pacman -U ./RustyLeet-<version>-x86_64.pkg.tar.zst`
- **Universal Linux (`.AppImage`):** `chmod +x RustyLeet-<version>-x86_64.AppImage && ./RustyLeet-<version>-x86_64.AppImage`
- **macOS (Apple Silicon `aarch64` / Intel `x86_64`):** run `RustyLeet-<version>-<arch>.pkg` to install straight into `/Applications`, or open `RustyLeet-<version>-<arch>.dmg` and drag `RustyLeet.app` onto `Applications` *(unsigned builds trigger Gatekeeper on first launch; allow via System Settings → Privacy & Security or `xattr -dr com.apple.quarantine /Applications/RustyLeet.app`)*.
- **Windows (`.msi`):** run `RustyLeet-<version>-x86_64.msi` *(unsigned builds may show SmartScreen; click More info → Run anyway)*.

Verify downloads against `SHA256SUMS.txt`.

## Running Locally

```bash
cargo run -p dsa-app
# optional headless launch check (~300 ms, prints "smoke ok"):
cargo run -p dsa-app -- --smoke
# point at a different data root (or content dir) containing content/curriculum.json:
DSA_CONTENT_DIR=/path/to/rustyleet-data cargo run -p dsa-app
```

The app loads `content/curriculum.json`, `content/topics.json`, `sheet/problems.json`, lesson Markdown, snippets, icons, and assets from the resolved data root (repo root during development, the macOS `Contents/Resources` directory in the `.app` bundle, `/opt/rustyleet` in Linux packages, or beside `RustyLeet.exe` on Windows). Set `DSA_CONTENT_DIR` to override the root; if no valid root is found, bootstrap exits with an actionable path error. Bundled fonts are compiled into the binary.

Set `RUSTYLEET_REDUCED_MOTION=1` (also accepts `true` or `yes`) to request reduced motion. GPUI has no CSS media query, so RustyLeet reads this environment variable; its visualizers and trace playback already update through crisp state swaps with no transform, movement, or scale jumps, so the flag is reserved while those updates stay crisp either way.

## Verification & CI

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
scripts/verify_chapter.sh sorting/merge-sort   # any chapter slug from content/curriculum.json
python3 scripts/verify_sheet.py --offline      # schema-only (no network)
python3 scripts/verify_sheet.py                # schema + live URL check
```

The GitHub Actions matrix in `.github/workflows/ci.yml` has three jobs:

- **Ubuntu:** installs GCC, Clang with ASan/UBSan runtime, Python 3, JDK, Xvfb, and Mesa `lavapipe`; runs `cargo fmt --check`, Clippy, workspace tests, `scripts/verify_chapter.sh` for every chapter in `content/curriculum.json` (both GCC and Clang, including sanitizer debug passes), the online `verify_sheet.py`, and a headless `dsa-app --smoke` run under Xvfb with `VK_ICD_FILENAMES` pointing at the lavapipe ICD. It then builds the release app, runs `scripts/package_linux.sh` to produce `.AppImage`, `.deb`, and `.rpm` artifacts under `dist/` (each bundling the binary beside `content/`, `snippets/`, `sheet/`, `assets/`, and `icons/`), verifies their contents, and uploads them as workflow artifacts.
- **Arch Linux:** builds natively inside `archlinux:base-devel` with Rust `1.101.0`, runs `scripts/package_arch.sh` (`makepkg`) to produce `dist/RustyLeet-<version>-x86_64.pkg.tar.zst`, verifies the archive contents, installs it with `pacman -U`, checks `ldd /opt/rustyleet/RustyLeet` for missing shared libraries, and uploads it as a workflow artifact.
- **macOS:** builds for `aarch64-apple-darwin` and `x86_64-apple-darwin`, runs `cargo test --workspace`, runs `scripts/package_macos.sh <target>` to assemble `dist/RustyLeet.app` (manual bundle with bundled data dirs in `Contents/Resources`, optional `AppIcon.icns` generated only when conversion tools exist), `dist/RustyLeet-<version>-<arch>.dmg` (with an `/Applications` symlink), and a non-relocatable `dist/RustyLeet-<version>-<arch>.pkg` installer via `pkgbuild`, verifies both, and uploads them as workflow artifacts.
- **Windows:** runs `cargo fmt --check`, Clippy, workspace tests, `python scripts/verify_sheet.py --offline`, builds the release binary, harvests the data folders with `heat.exe`, builds a WiX v3 MSI via `cargo-wix` using `wix/main.wxs` (installs `RustyLeet.exe` plus `content`, `snippets`, `sheet`, `assets`, `icons` beside it), and uploads `dist/RustyLeet-<version>-<arch>.msi`.
- **Release (on `v*` tags):** waits for Ubuntu, Arch Linux, both macOS targets, and Windows to pass, verifies the tag matches `crates/dsa-app/Cargo.toml`, generates `SHA256SUMS.txt`, and publishes (or updates with `--clobber`) the GitHub Release with all 9 installers and checksums attached.

Local Linux CI-style smoke check:

```bash
cargo build -p dsa-app
VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.x86_64.json \
  LIBGL_ALWAYS_SOFTWARE=1 DSA_CONTENT_DIR="$PWD" \
  xvfb-run -a -s "-screen 0 1280x800x24" target/debug/dsa-app --smoke
```

## Current Status

v1 is implemented: the 5-crate Cargo workspace (`dsa-core`, `dsa-content`, `dsa-runner`, `dsa-storage`, `dsa-app`), the native GPUI application shell (Study Hub, Topics, Lesson split-pane IDE with all six visualizers and local runner, Sheet, Mistake Log, Quick-Ref drawer, keyboard shortcuts, SQLite persistence, dark/light Full Dota 2 theme, accessibility roles, reduced-motion handling, `--smoke` mode), the complete 59-chapter Complete Course (excluding Competitive Programming / Vol 17) with original lessons, 4-language snippets, traces, and tests under `content/` and `snippets/`, and the validated 520-problem `sheet/problems.json` with free-first external links. Cross-platform CI and packaging config live in `.github/workflows/ci.yml`, `scripts/package_linux.sh`, `scripts/package_macos.sh`, and `wix/main.wxs`. See [AGENTS.md](AGENTS.md) and [docs/superpowers/specs/2026-12-30-rustyleet-design.md](docs/superpowers/specs/2026-12-30-rustyleet-design.md).

## Previewing Design References

```bash
python3 -m http.server 8766 --bind 127.0.0.1
# Study Hub / full mockup : http://127.0.0.1:8766/mockups/rustyleet-ui-mockup.html
# Icon library catalog    : http://127.0.0.1:8766/icons/catalog.html
# Hero logo preview       : http://127.0.0.1:8766/assets/brand/preview.html
```

## Clean-Room Notice

Curriculum ordering and pedagogical patterns were inspired by publicly available DSA roadmaps and textbooks. All prose, code snippets, test cases, diagrams, icons, and illustrations in this repository are **100% original clean-room creations**.

## Dual Licensing

- **MIT License** ([LICENSE-MIT](LICENSE-MIT)): Rust workspace (`crates/`), scripts (`scripts/`), and code snippets (`snippets/`).
- **CC BY-SA 4.0** ([LICENSE-CC-BY-SA-4.0](LICENSE-CC-BY-SA-4.0)): original lesson prose, diagrams, and SVG artwork (`content/`, `icons/`, `assets/brand/`).
- Third-party fonts under `assets/fonts/` remain under their respective **SIL Open Font Licenses** (`OFL-*.txt`).
