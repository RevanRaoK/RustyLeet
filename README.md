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
├── scripts/            # verify_chapter.sh and deterministic trace/sheet validators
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

## Running Locally

```bash
cargo run -p dsa-app
# optional headless launch check (~300 ms, prints "smoke ok"):
cargo run -p dsa-app -- --smoke
# point at a different data root (or content dir) containing content/curriculum.json:
DSA_CONTENT_DIR=/path/to/rustyleet-data cargo run -p dsa-app
```

The app loads `content/curriculum.json`, `content/topics.json`, `sheet/problems.json`, lesson Markdown, snippets, icons, and assets from the resolved data root (repo root during development, or `DSA_CONTENT_DIR`). Content and the validated 520-problem sheet are populated by the curriculum/sheet tasks; until those files exist, bootstrap exits with an actionable path error.

## Verification & CI

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

Linux CI installs `mesa-vulkan-drivers` (`lavapipe`) and runs the `--smoke` check headlessly with `VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.x86_64.json`.

## Current Status

The 5-crate Cargo workspace (`dsa-core`, `dsa-content`, `dsa-runner`, `dsa-storage`, `dsa-app`) and the native GPUI application shell are implemented: Study Hub, Topics, Lesson split-pane IDE with all six visualizers and local runner, Sheet, Mistake Log, Quick-Ref drawer, keyboard shortcuts, SQLite persistence, dark/light Full Dota 2 theme, accessibility roles, reduced-motion handling, and `--smoke` mode. The Complete Course lessons/snippets and the 520-problem `sheet/problems.json` are authored and verified in the upcoming content tasks; the app and tooling are ready for them — see [AGENTS.md](AGENTS.md) and [docs/superpowers/specs/2026-12-30-rustyleet-design.md](docs/superpowers/specs/2026-12-30-rustyleet-design.md).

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
