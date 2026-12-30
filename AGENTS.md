# AGENTS.md — RustyLeet Implementation Contract

This repository is **RustyLeet**, a free, open-source, offline-first native Rust desktop app for learning Data Structures & Algorithms deeply. Read this file and [docs/superpowers/specs/2026-12-30-rustyleet-design.md](docs/superpowers/specs/2026-12-30-rustyleet-design.md) before writing code.

## Non-Negotiable Rules

1. **Clean-room originality:** `/home/revan/Downloads/DSA-Roadmap.pdf` is copyrighted (page 4). Never copy prose, code blocks, problem statements, or diagrams from it or from any practice site. Every explanation, example, SVG, snippet, and test case must be 100% original.
2. **Dual licensing:**
   - **MIT** (`LICENSE-MIT`): `crates/`, `scripts/`, `snippets/`
   - **CC BY-SA 4.0** (`LICENSE-CC-BY-SA-4.0`): `content/`, `icons/`, `assets/brand/`
   - **SIL OFL** (`assets/fonts/OFL-*.txt`): third-party bundled fonts
3. **v1 vs. v2 boundary (do NOT scope-creep):**
   - **Do NOT add** a Settings page, top-bar Settings gear, local sandboxed Sheet judge, or third-party content pack installer UI in v1 (all deferred to v2).
   - **Do NOT include** Competitive Programming (Vol 17 / CP-only chapters) or authored Go lessons/snippets.
4. **Locked UI shell & theme (`Full Dota 2`):**
   - **Opening screen:** Study Hub (`Dark` mode default, `Light` mode toggle supported).
   - **Sidebar (`244px`, collapsible; overlay at `≤820px`):** ONLY `assets/brand/rustyleet-logo.svg` + `RustyLeet` wordmark, `Complete / Sprint` track toggle, collapsible `COURSE` volume/chapter tree (hiding `ADV` dynamically in Sprint mode), and `Local runner (not sandboxed)` footer. **No Hub/Topics/Sheet/Mistakes links in the sidebar.**
   - **Top Bar (`54px`):** sidebar toggle, breadcrumb slug, unified pill nav (`Hub`, `Topics`, `Lesson`, `Sheet`, `Mistakes`), `Quick-Ref` drawer toggle (`Ctrl+/` / `Cmd+/`), and Light/Dark toggle.
   - **Heatmap:** compact **LeetCode-style month-wise grid** (`11×11px` cells, `3px` gap, 12 month blocks `Jan`–`Dec`, inline sessions/active-days/max-streak stats, arrow-key navigation).
   - **Visual reference:** [mockups/rustyleet-ui-mockup.html](mockups/rustyleet-ui-mockup.html). Keep zero blue/violet gradients, zero drop-shadow clutter, `12px` minimum font floor, WCAG AA+ text contrast, and `≥3:1` control borders.
   - **Assets already built:** do NOT overwrite the 26 validated icons in `icons/svg/` or `assets/brand/rustyleet-logo.svg`. Bundled offline fonts live in `assets/fonts/`.

## Pinned Tech Stack (Edition `2024`, `rustc 1.101.0`)

```toml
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

- Use `smol = "2"` (matches `gpui`/`gpui-kit`), not Tokio.
- On Linux, `gpui` renders via Vulkan; document Mesa `lavapipe` for headless/software environments.

## Multi-Language Code Standards (C++20, C17, Python 3.12+, Java)

- **C++20:** strictly portable standard headers (`<bit>` instead of `__builtin_popcount`/`__builtin_clzll`). **Banned:** `#include <bits/stdc++.h>`, `using namespace std;`, GCC-only extensions/flags.
- **C17:** portable `<stdint.h>`, `<stdlib.h>`, `<stdbool.h>`; always guard midpoint as `l + (r - l) / 2`.
- **GCC + Clang parity:** compile flags must work cleanly on both `g++`/`gcc` and `clang++`/`clang` (`-std=c++20 -O2 -Wall -Wextra`, `-std=c17 -O2 -Wall -Wextra`; optional debug `-fsanitize=address,undefined`).
- **Python 3.12+:** type-annotated, standard library only.
- **Java:** works on OpenJDK 17–25+ (tested on OpenJDK 25 locally), single self-contained class per snippet.

## Lesson Authoring Chain & Verification

Every chapter under `content/` + `snippets/<vol>/<slug>/` follows this reasoning-first flow:
*Why → Visual (`:::visualizer`) → Brute Force → Bottleneck → Optimal → Code (4 langs) → Dry Run → Proof (`:::proof`) → Edge Cases & Mistakes (`:::callout`) → Optional `:::advanced` → Practice links.*

- **Delivery order:**
  1. Build the 5-crate workspace (`dsa-core`, `dsa-content`, `dsa-runner`, `dsa-storage`, `dsa-app`).
  2. Complete and verify the **Golden Chapter checkpoint:** `sorting/merge-sort` + `scripts/verify_chapter.sh`.
  3. Generate and verify the remaining Complete Course volumes (Vol 0–19, excluding Vol 17 CP-only).
- **Mandatory gate:** run `scripts/verify_chapter.sh <vol>/<slug>` on every chapter — all 4 languages compile & pass `tests.json` (plus ASan/UBSan debug pass for C/C++), `trace.json` deserializes cleanly into `dsa-core`, and every `line_map` entry is within file bounds.

## 520-Problem DSA Sheet (Use Parallel Subagents)

When populating `sheet/problems.json`:
- Fan out **multiple parallel subagents** partitioned by topic (~40–60 problems per subagent) so URL verification runs concurrently and thoroughly.
- Verify every URL resolves cleanly (not 404/broken).
- Free-first priority: **LeetCode (free)** → **GeeksforGeeks** → **Code360** / **NeetCode**.
- If a LeetCode problem requires **Premium**, set `is_premium_redirect: true` and point the primary link to a verified free **Code360**, **NeetCode**, or **GeeksforGeeks** equivalent.
- Validate the full file with `scripts/verify_sheet.py` (520 unique IDs, valid difficulty enum, valid `related_chapter`, zero broken or duplicate URLs).

## Verification Before Claiming Done

Always run and inspect output from:
- `cargo test --workspace`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `scripts/verify_chapter.sh` (for every touched chapter)
- `scripts/verify_sheet.py` (when touching `sheet/problems.json`)
