# RustyLeet — Design Specification

**Date:** 2026-12-30  
**Status:** Finalized & pinned for immediate implementation (zero open builder decisions)  
**Licenses:** `MIT` (Rust workspace, scripts, and snippet code) · `CC-BY-SA-4.0` (original lesson prose, diagrams, icons, and brand SVG artwork)  
**Visual References:** [mockups/rustyleet-ui-mockup.html](../../../mockups/rustyleet-ui-mockup.html) · [assets/brand/rustyleet-logo.svg](../../../assets/brand/rustyleet-logo.svg) · [icons/catalog.html](../../../icons/catalog.html) · [icons/icon-style.json](../../../icons/icon-style.json)  
**Agent Guide:** [AGENTS.md](../../../AGENTS.md)

---

## 1. Intent & Why

**RustyLeet** is a free, open-source, offline-first native desktop application for learning Data Structures and Algorithms deeply—bridging the gap between shallow problem sheets and dense static textbooks.

It takes structural and pedagogical inspiration from the 1,573-page `DSA-Roadmap.pdf` (`DIPANSHU.DECODED`, 2026 1st Edition) while fixing its static limitations:
- Reasoning-first lesson chain (*Why → Visual → Brute Force → Bottleneck → Optimal → Code → Dry Run → Proof → Edge Cases → Mistakes → Practice*).
- Portable multi-language code (**C++20, C17, Python 3.12+, Java**) verified automatically against `tests.json` (no GCC-only builtins, no `#include <bits/stdc++.h>`, no `using namespace std;`).
- Live, step-synchronized algorithm visualizers driven by deterministic `trace.json` emitted by the real reference implementations.
- Dynamic **Complete Course / Placement Sprint** track toggle that hides `ADVANCED` modules and sections instead of forcing duplicate text.
- One pinned **Quick-Reference Drawer** (`Ctrl+/` / `Cmd+/`) with the canonical *Constraint → Complexity* table and 4-language standard library idioms.
- Local SQLite **Solve Twice** spaced-repetition queue (3-day / 14-day blind re-solves), taggable **Mistake Log** view, and compact **LeetCode-style month-wise Practice Streak** heatmap.
- Local compilation/execution using the learner's own installed compilers—zero cloud account, zero Electron/Chromium bundle.

---

## 2. Clean-Room & Legal Boundary

`/home/revan/Downloads/DSA-Roadmap.pdf` reserves all copyright (confirmed on page 4). It may be consulted **only** for curriculum ordering, chapter coverage, and pedagogical patterns.
- **Must NOT** copy prose, code blocks, problem statements, diagrams, or flowcharts from the PDF or any practice platform.
- **Must** generate 100% original clean-room explanations, examples, diagrams, SVG art, code snippets, and test cases.
- Problem titles in the 520-problem DSA Sheet name standard algorithmic exercises and describe/tag them in original words, linking out to free practice platforms.

---

## 3. Goals, Non-Goals & Anti-Goals

### Goals (v1)
1. **Cross-platform native Rust desktop app** (`gpui = "=0.3.0"` + `gpui-kit = "1.2.0"`, Apache-2.0) running on `x86_64` and `ARM64` across Windows, macOS, and Linux distributions.
2. **Zero-setup disk-bundled content** (`content/`, `snippets/`, `sheet/`, `assets/`, `icons/svg/`) shipped alongside a small native binary so snippets compile as real files and community PRs never require recompiling Rust.
3. **Complete Course** out of the box (excluding Competitive Programming / Vol 17) with dynamic **Placement Sprint** filtering.
4. **All 4 v1 authored languages:** **C++20** (portable `<bit>`), **C17**, **Python 3.12+**, and **Java** (any installed JDK; OpenJDK 25 tested).
5. **GCC + Clang parity:** probe and support both `gcc`/`g++` and `clang`/`clang++` with strictly portable compiler flags.
6. **6 reusable native GPUI vector visualizers** driven by `trace.json` + imported static `.svg` figures, custom hero app logo (`assets/brand/rustyleet-logo.svg`), and 26 validated UI icons (`icons/svg/`).
7. **520-problem DSA Sheet** (`sheet/problems.json`) with free-first external redirects verified by parallel subagents (routing LeetCode Premium problems to free **Code360**, **NeetCode**, or **GeeksforGeeks**).
8. **Full Dota 2** visual theme (Dark default + Light counterpart) with AA/AAA verified contrast, bundled offline OFL fonts, full-width split-pane productivity, and AccessKit/keyboard accessibility.

### Non-Goals (explicitly deferred to v2)
- **Settings page / top-bar Settings gear:** custom code font picker (`JetBrains Mono`, `Fira Code`, `Space Mono`), tab/indent width (`2/4/8`), font size slider, ligatures toggle, explicit compiler picker UI, and sanitizer defaults move to **v2**. *(v1 uses fixed defaults: `JetBrains Mono` ligatures off, 4-space indent, auto-detected compiler with GCC/Clang fallback, and Light/Dark toggle only.)*
- **Local sandboxed judge for the 520 DSA Sheet problems:** v1 redirects Sheet problems to free external platforms. Local test-case execution and validation for all 520 Sheet problems moves to **v2**.
- **Third-party content pack installer UI** with trust-warning modal (v1 supports `DSA_CONTENT_DIR` env override; installer UI moves to v2).
- **Competitive Programming (Vol 17 / CP-only chapters):** permanently excluded from v1 scope.
- **Go authored content:** omitted from v1 lessons/snippets per user preference; `LanguageRunner` trait keeps Go trivial to add later.

### Anti-Goals (failure even if technically working)
- Electron/Chromium or bloated webview bundles.
- Purple/violet/blue-gradient "AI-slop" dark surfaces or noisy gamification (confetti, popups, oversized blocky heatmaps).
- Dead widescreen gutters on `1920×1080` monitors.
- Color-only status indicators, sub-12px readable text, or raw OS error codes without recovery guidance.
- Hardcoded compiler assumptions (GCC-only flags or extensions).

---

## 4. Constraints, Toolchain & Pinned Crates

### 4.1 Verified Host Environment
- `rustc 1.101.0` (`stable-x86_64-unknown-linux-gnu`), `cargo 1.101.0`, `clippy 0.1.101`, `rustfmt 1.12.0`
- `g++` (GCC 16.2.1), `python3` (3.15.3), `java` (OpenJDK 25.0.5.1), `go` (1.27.5)
- `clang++` is **not** installed locally; CI runs both GCC and Clang.

### 4.2 Exact Pinned Cargo Dependencies (verified live from crates.io, Edition `2024`)

```toml
[workspace.package]
edition = "2024"
rust-version = "1.101.0"
license = "MIT"

[workspace.dependencies]
gpui = "=0.3.0"
gpui-kit = { version = "1.2.0", features = ["component", "assets", "tree-sitter"] }
smol = "2"
rusqlite = { version = "0.44.0", features = ["bundled"] }
dirs = "7.0.0"
serde = { version = "1.0.230", features = ["derive"] }
serde_json = "1.0.157"
anyhow = "1.0.105"
open = "5.4.5"
tracing = "0.1.45"
tracing-subscriber = "0.3.24"
```

*Note:* `gpui-kit = "1.2.0"` re-exports/pins `gpui = "=0.3.0"`, `gpui-base = "^1.2.0"`, `gpui-component = "^1.2.0"`, `gpui-kit-assets = "^1.2.0"`, and `gpui_platform = "=0.3.0"`. `smol = "2"` is used for async runner execution so the workspace matches `gpui`/`gpui-kit` natively without pulling in Tokio. Note that on `gpui-component = "1.2.0"`, enable Tree-sitter grammar features (`tree-sitter-cpp`, `tree-sitter-c`, `tree-sitter-python`, `tree-sitter-java`) if not bundled by `gpui-kit`'s default `tree-sitter` feature.

### 4.3 Offline & Runtime Boundaries
- **Linux GPU caveat:** GPUI renders via Vulkan on Linux. Headless or older machines without hardware Vulkan require Mesa `lavapipe` software Vulkan (documented in [README.md](../../../README.md)).
- **Offline-first:** Zero runtime CDN dependencies, zero remote fonts, zero required telemetry or accounts. External judge URLs open via `open::that()` only when clicked.
- **Execution safety boundary:** Local code runs inside a scoped temporary directory with a `2 s` wall-clock timeout and `64 KB` stdout/stderr cap, using user permissions (not VM/container sandboxed). The sidebar footer always shows `Local runner (not sandboxed)`.

---

## 5. Architecture & Exact Module Layout

```text
RustyLeet/
├── Cargo.toml
├── AGENTS.md
├── README.md
├── LICENSE-MIT
├── LICENSE-CC-BY-SA-4.0
├── crates/
│   ├── dsa-core/src/
│   │   ├── lib.rs
│   │   ├── curriculum.rs   # Volume, Chapter, LessonSection (advanced: bool), Track, TopicCard
│   │   ├── sheet.rs        # SheetProblem, Difficulty, PlatformLink, free-fallback validator
│   │   └── trace.rs        # Array1DTrace, Grid2DTrace, LinearNodeTrace, TreeHeapTrieTrace, GraphTrace, RecursionTreeTrace
│   ├── dsa-content/src/
│   │   ├── lib.rs
│   │   ├── paths.rs        # Executable-relative + repo-root dev fallback + DSA_CONTENT_DIR override
│   │   ├── markdown.rs     # Frontmatter parser + :::visualizer / :::callout / :::proof / :::advanced directives
│   │   ├── sheet_loader.rs # Loads & validates sheet/problems.json (520 entries, zero duplicate IDs/URLs)
│   │   └── validator.rs    # CLI/test validator verifying frontmatter, snippet existence, trace line bounds
│   ├── dsa-runner/src/
│   │   ├── lib.rs
│   │   ├── probe.rs        # PATH probe for g++, clang++, gcc, clang, python3/uv, javac/java (cached versions)
│   │   ├── runner.rs       # LanguageRunner trait + Cpp20/C17/Python3/Java impls (Go-ready)
│   │   ├── process.rs      # smol async subprocess, temp dir lifecycle, 2s timeout kill, 64KB cap
│   │   └── errors.rs       # Actionable user-facing diagnostics (missing compiler, timeout, truncation, syntax line/col)
│   ├── dsa-storage/src/
│   │   ├── lib.rs
│   │   ├── migrations.rs   # Idempotent versioned SQLite schema migrations
│   │   ├── repo.rs         # Queries: progress, sheet_status, solve_twice_queue, mistake_log, activity_log, prefs
│   │   └── heatmap.rs      # Month-wise calendar aggregation (total, active days, max/current streak)
│   └── dsa-app/src/
│       ├── main.rs         # gpui Application entry, bundled font loader, SQLite + content bootstrap
│       ├── theme.rs        # Exact Full Dota 2 Dark + Light token structs + ThemeState
│       ├── state.rs        # Root AppState (active route, track, theme, split_ratio, quick_ref_open, drawer state)
│       ├── keymap.rs       # Exact non-conflicting shortcuts (see §7.5)
│       ├── shell/
│       │   ├── sidebar.rs  # Hero logo, Complete/Sprint switch, Course tree ONLY, footer badge
│       │   ├── topbar.rs   # Sidebar toggle, breadcrumb, Hub/Topics/Lesson/Sheet/Mistakes, Quick-Ref, Theme
│       │   └── quick_ref.rs# Slide-over Quick-Reference Drawer (Constraint->Complexity + 4-lang idioms)
│       ├── views/
│       │   ├── hub.rs      # Opening screen: Continue, Solve Twice, Track combo, compact month-wise heatmap
│       │   ├── topics.rs   # Full-width CSNotes/Fanout.sh grid with static topic SVG art + filter
│       │   ├── lesson.rs   # Split-pane IDE (prose + TOC strip | draggable/keyboard separator | lab + Run drawer)
│       │   ├── sheet.rs    # 520-problem searchable table, checkboxes updating Hub live, free-first links
│       │   └── mistakes.rs # Taggable Mistake Log form, tag filter pills, resolve/delete
│       └── viz/
│           ├── mod.rs
│           ├── array_1d.rs
│           ├── grid_2d.rs
│           ├── linear_node.rs
│           ├── tree_heap_trie.rs
│           ├── graph.rs
│           └── recursion_tree.rs
├── content/                # Original CC-BY-SA-4.0 Markdown lessons, topics.json, static SVG figures
├── snippets/               # Original MIT runnable code: snippets/<vol>/<slug>/{cpp,c,py,java} + tests.json + trace.json
├── sheet/
│   └── problems.json       # Full 520-problem DSA Sheet with verified free-first external links
├── icons/                  # 26 validated custom UI icons (icons/svg/*.svg)
├── assets/
│   ├── brand/              # rustyleet-logo.svg, rustyleet-mark-mono.svg
│   └── fonts/              # BricolageGrotesque-Variable.ttf, IBMPlexSans-Variable.ttf, IBMPlexSans-Italic-Variable.ttf, JetBrainsMono-Variable.ttf, JetBrainsMono-Italic-Variable.ttf + OFL-*.txt
└── scripts/
    ├── verify_chapter.sh   # Compiles/tests all 4 langs (incl. ASan/UBSan on C/C++) + validates trace.json & frontmatter
    └── verify_sheet.py     # Checks 520 problems, schema, unique IDs, free fallback on every Premium-flagged item
```

### 5.1 SQLite Schema (`dirs::data_local_dir()/RustyLeet/progress.db`)
- `schema_migrations(version PK, applied_at)`
- `lesson_progress(chapter_slug PK, scroll_pct, completed_at, last_section_id)`
- `sheet_status(problem_id PK, solved, solved_at, attempts)`
- `solve_twice_queue(id PK, problem_id, interval_days INT CHECK(interval_days IN (3, 14)), due_at, completed_at)`
- `mistake_log(id PK, chapter_slug, problem_id, tag, note, created_at)`
- `activity_log(date_iso PK, count)` — drives the compact month-wise LeetCode-style heatmap
- `prefs(key PK, value)` — v1 keys: `theme` (`dark` | `light`), `track` (`complete` | `sprint`), `sidebar_collapsed`, `split_ratio`, `last_route`

---

## 6. Visual Design System (`Full Dota 2`)

### 6.1 Color Tokens

| Token | Dark Mode (Default) | Light Mode | Role |
|-------|---------------------|------------|------|
| `--bg` | `#181818` | `#F6F4F1` | Ancient Slate / warm paper app canvas |
| `--bg-rail` | `#121212` | `#EDEAE5` | Sidebar & lab control bars |
| `--surface` | `#232323` | `#FFFFFF` | Cards, panels, tables |
| `--surface-2` | `#2D2D2D` | `#EFECE7` | Table headers, secondary chips, hover wells |
| `--surface-code` | `#101010` | `#FAF9F7` | Code editor & dot-grid visualizer canvas |
| `--line` | `#353535` | `#DAD4CC` | Hairline dividers |
| `--control-border` | `#7D7D7D` | `#736B62` | Inputs, checkboxes, outlined buttons (`≥3:1` SC 1.4.11) |
| `--ink` | `#F4F1EC` | `#1A1A1A` | Primary text (`16.6:1`+ dark) |
| `--ink-secondary` | `#BEB9B2` | `#4B4640` | Body prose & secondary UI |
| `--ink-muted` | `#9E9992` | `#615A52` | Counts, metadata, line numbers (AA+) |
| `--accent` | `#BF2E1A` | `#B42B18` | Dota Red primary CTA / active marker (`#FFFFFF` ink) |
| `--accent-text` | `#F0715E` | `#992313` | Readable red text/active links |
| `--warn` | `#E7A34B` | `#8F5405` | Radiant Gold (`cmp`, `ADV`, pitfalls, numbers) |
| `--success` | `#34D399` | `#15803D` | Checkmarks, `PASS`, `Easy`, solved states |
| `--danger` | `#FCA5A5` | `#991B1B` | Errors, `Hard` difficulty |
| Heatmap (`0..4`) | `#2B2B2B → #4F1912 → #852619 → #BF2E1A → #E7A34B` | `#E9E3DC → #F4C3BC → #DF7E70 → #BF2E1A → #7F1D10` | Compact month-wise activity ramp |

### 6.2 Typography & Brand Assets (100% Bundled Offline)
- **Display:** `Bricolage Grotesque` (`BricolageGrotesque-Variable.ttf`)
- **UI & Prose:** `IBM Plex Sans` (`IBMPlexSans-Variable.ttf` + `IBMPlexSans-Italic-Variable.ttf`)
- **Code & Tabular Data:** `JetBrains Mono` (`JetBrainsMono-Variable.ttf` + `JetBrainsMono-Italic-Variable.ttf`, `font-variant-ligatures: none`, `tabular-nums`)
- **Minimum font floor:** `12px` across every readable label, chip, badge, month label, and line number.
- **Hero App Logo:** [assets/brand/rustyleet-logo.svg](../../../assets/brand/rustyleet-logo.svg) (forged crimson squircle badge, beveled 8-tooth gear-octagon recess, bold **`<R>`** code-bracket monogram in Radiant Gold + warm bone) + monochrome glyph [assets/brand/rustyleet-mark-mono.svg](../../../assets/brand/rustyleet-mark-mono.svg).
- **UI Icons:** 26 original validated outline icons under [icons/svg/](../../../icons/svg/) (`24×24` grid, `20×20` live area, `1.8` stroke, round caps/joins).

---

## 7. Application Chrome & 5 Core Views + Quick-Ref Drawer

### 7.1 Sidebar (`244px`, collapsible; overlay drawer + `Escape`/scrim at `≤820px`)
Strictly curriculum-focused:
1. Brand header: **hero logo SVG (`30×30px`)** + `RustyLeet` wordmark + collapse button.
2. **Track switcher:** `Complete` / `Sprint` (hides `ADV` modules and sections dynamically).
3. **`COURSE` progress counter + collapsible volume/chapter tree.**
4. Footer badge: `Local runner (not sandboxed)`.

*(No `Study Hub`, `Topics`, `DSA Sheet`, or `Mistakes` nav links in the sidebar.)*

### 7.2 Top Bar (`54px`, neutral frosted)
Holds all global navigation and utilities on one crisp row:
- Left: sidebar expand button (when collapsed or narrow) + breadcrumb slug (e.g., `Sorting & Recursion / Merge Sort`).
- Right: unified pill navigation (**`Hub`**, **`Topics`**, **`Lesson`**, **`Sheet`**, **`Mistakes`**), **`Quick-Ref`** drawer toggle (`Ctrl+/`), and **Light/Dark theme toggle**. *(No Settings gear in v1.)*

### 7.3 Five Views + Drawer
1. **Study Hub (DEFAULT opening screen):** Continue card, *Solve Twice* queue, *Track combo* bars (`Complete`, `Placement Sprint`, live `DSA Sheet X/520`), and **compact LeetCode-style month-wise heatmap** (`11×11px` cells, `3px` gap, `2.5px` radius, grouped into 12 month blocks `Jan`–`Dec` with `10px` gaps, inline `sessions / active days / max streak` stats, arrow-key roving focus, `aria-live` readout).
2. **Topics Grid:** full-width CSNotes + Fanout.sh inspired catalog with bespoke topic SVG art, progress bars, `Start`/`Continue` + `Sheet` actions, filter input with `Clear filter` empty state.
3. **Split-Pane Lesson IDE:** left scrollable prose (`68ch` measure) + inline single-row **In this lesson** TOC strip + draggable/keyboard separator (`36–62%`) + right pinned **Interactive Lab** (`C++20` / `C17` / `Python 3.12` / `Java` tabs, dot-grid native GPUI visualizer with non-color cues `i·cmp`, `j·cmp`, `set`, `ok` + dashed borders, line-synced code pane, single-row transport bar with `#playBtn min-width: 78px` & flexible scrubber, Run locally drawer).
4. **DSA Sheet (520 Problems):** full-width searchable table, difficulty pills (`All/Easy/Medium/Hard`), tag chips, `32×32px` checkbox hits updating Hub progress live, free-first links (`LeetCode` free → `GeeksforGeeks` → `Code360` / `NeetCode`) with `Premium → free` indicator, empty state + `Clear filters`.
5. **Mistake Log (`Mistakes`):** inline form (`Topic/Problem`, `Tag` dropdown: `Off-by-one` / `Overflow` / `Base case` / `Stability` / `Complexity`, `Note`), tag filter pills, chronological entries, and `Resolved` action persisted in SQLite.
6. **Quick-Reference Drawer (`Quick-Ref`):** right slide-over drawer (`500px`, `Escape` to close) holding the single canonical *Constraint → Target Complexity* table (`n ≤ 10` through `n ≤ 10¹⁸`) and tabbed portable standard-library idioms (`C++20`, `C17`, `Python 3.12`, `Java`).

### 7.4 Accessibility Bar
- Text and soft-tint pairs pass WCAG 2.1 AA+ (`≥4.5:1`); control borders pass SC 1.4.11 (`≥3:1`).
- Full AccessKit roles/names (tabs, tabpanels, separators, toggle states, progress bars, decorative icons hidden).
- Color is never the sole indicator (text state tags + dashed borders on visualizer bars; numeric summary + roving focus readout on month-wise heatmap).
- `prefers-reduced-motion` disables movement/scale jumps while preserving crisp fill/border updates.

### 7.5 Exact Keyboard Shortcuts (zero conflicts)

| Shortcut | Action | Scope |
|----------|--------|-------|
| `Ctrl+/` (`Cmd+/`) | Toggle Quick-Reference Drawer | Global |
| `Ctrl+B` (`Cmd+B`) | Toggle curriculum sidebar | Global |
| `Ctrl+1` .. `Ctrl+5` | Switch view (`Hub`, `Topics`, `Lesson`, `Sheet`, `Mistakes`) | Global |
| `Escape` | Close Quick-Ref Drawer or mobile sidebar drawer | Global |
| `←` / `→` | Step trace backward / forward | Lesson view (outside inputs & split handle) |
| `Space` | Play / Pause trace animation | Lesson view (outside inputs & buttons) |
| `←` / `→` / `Home` / `End` | Resize split pane (`±2%`, `Shift ±5%`, `36%`, `62%`) | Split handle focused |
| `←` / `→` / `↑` / `↓` | Move focus across month-wise heatmap days | Heatmap focused |

---

## 8. Content, Trace & 520-Problem Sheet Verification

### 8.1 Deterministic `trace.json` Contract
Each authored chapter snippet directory (`snippets/<vol>/<slug>/`) holds `solution.cpp`, `solution.c`, `Solution.java`, `solution.py`, `tests.json`, and `trace.json`.
- Reference `solution.cpp` (or companion `emit_trace.py` when identical step semantics are cleaner) emits deterministic JSON matching `dsa-core::trace::*Trace` with exact `step_index`, `narration`, `variables`, and `line_map: { cpp, c, py, java }`.
- `scripts/verify_chapter.sh <vol>/<slug>` enforces:
  1. Valid lesson frontmatter & directives (`dsa-content` validator).
  2. Compile & pass `tests.json` for C++20 (`-std=c++20 -O2 -Wall -Wextra` + ASan/UBSan debug pass), C17 (`-std=c17 -O2 -Wall -Wextra`), Python 3.12+, and Java.
  3. Validate `trace.json` deserializes cleanly into `dsa-core` and every line index in `line_map` is `1..=line_count` for all 4 source files.

### 8.2 Complete Course Rollout Order (after Golden Chapter gate)
1. **Golden Chapter Checkpoint:** `sorting/merge-sort` (calibrates schema, `Array1DTrace`, directives, `verify_chapter.sh`, and split-pane UI against the approved mockup).
2. **Core Course Volumes (CP / Vol 17 excluded):**
   - Vol 0–2: Foundations, Complexity, Memory/Cache, Math & Bit Manipulation (`<bit>`)
   - Vol 3–5: Arrays, Prefix Sum, Two Pointers, Sliding Window, Strings, Hashing
   - Vol 6–7: Binary Search & Binary Search on Answer, Sorting & Recursion
   - Vol 8–10: Linked Lists, Stacks & Monotonic Stacks, Queues & Deques
   - Vol 11–13: Binary Trees, BST, Heaps/Priority Queues, Tries, Segment/Fenwick Trees (`ADV`)
   - Vol 14–15: Greedy & Intervals, Graphs (BFS/DFS, Topo, DSU, Dijkstra, MST)
   - Vol 16: Dynamic Programming (1D, 2D/Grid, Knapsack, LIS/LCS, Intervals, Bitmask `ADV`)
   - Vol 18–19: Backtracking & Interview Revision Patterns

### 8.3 520-Problem DSA Sheet (Parallel Subagent Verification)
OpenCode generates the complete **`sheet/problems.json`** (all 520 problems) using **parallel subagents** partitioned by topic (~40–60 problems per batch):
- Each subagent writes original descriptions/tags and **verifies live HTTP status** for every external URL (`LeetCode` free → `GeeksforGeeks` → `Code360` / `NeetCode`).
- Any problem behind **LeetCode Premium** MUST set `is_premium_redirect: true` and use a verified free `Code360`, `NeetCode`, or `GeeksforGeeks` primary URL.
- `scripts/verify_sheet.py` asserts: exactly 520 unique IDs, valid difficulty enum, valid `related_chapter` slug, non-empty free URL, zero broken/404 links.

---

## 9. Packaging & CI Matrix (Pinned)

- **GitHub Actions CI:**
  - `ubuntu-latest`: builds Cargo workspace, runs `cargo test` + `clippy -- -D warnings`, installs `mesa-vulkan-drivers` (`lavapipe`) for headless smoke test, and runs `scripts/verify_chapter.sh` with **both** `gcc`/`g++` and `clang`/`clang++`.
  - `macos-latest` (`aarch64-apple-darwin` & `x86_64-apple-darwin`): builds binary + verifies `.dmg` bundle containing disk-bundled `content/`, `snippets/`, `sheet/`, `assets/`, `icons/svg/`.
  - `windows-latest` (`x86_64-pc-windows-msvc`): builds binary + verifies `.msi` installer via `cargo-wix`.
- **Linux releases:** `.AppImage`, `.deb`, and `.rpm` shipping the binary beside the disk-bundled asset folders.
