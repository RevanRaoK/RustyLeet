# RustyLeet v1 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build RustyLeet v1: a 5-crate Rust workspace, native GPUI desktop app, verified 59-chapter Complete Course (excluding Vol 17), and a live-verified 520-problem DSA Sheet.

**Architecture:** Five workspace crates with strict dependency direction: `dsa-core` (pure serde domain/schema types) ← `dsa-content` (disk paths, markdown/directive parser, sheet loader, validator) and `dsa-storage` (SQLite repos + heatmap); `dsa-runner` (toolchain probe + smol temp-dir executor); `dsa-app` consumes all four. Lesson content and snippets stay outside Rust on disk so community PRs never need a recompile.

**Tech Stack:** Rust Edition 2024 / rustc 1.101.0, `gpui = "=0.3.0"`, `gpui-kit = "1.2.0"` (`component`, `assets`, `tree-sitter`), `smol = "2"`, `rusqlite 0.44.0` (bundled), `dirs 7.0.0`, `serde 1.0.230`, `serde_json 1.0.157`, `anyhow 1.0.105`, `open 5.4.5`, `tracing 0.1.45`, `tracing-subscriber 0.3.24`; C++20/C17/Python 3.12+/Java snippets.

**Spec:** `docs/superpowers/specs/2026-12-30-rustyleet-design.md`

## Global Constraints

- **Clean-room:** never copy prose, code, diagrams, problem statements, or test cases from `/home/revan/Downloads/DSA-Roadmap.pdf` or any practice platform. Every lesson, SVG, snippet, and test is original.
- **Pinned versions only:** use the exact dependency versions in AGENTS.md/spec §4.2; every workspace member uses `edition = "2024"`, `rust-version = "1.101.0"`, `license = "MIT"`. Use `smol`, never Tokio. Do not add new crates (no chrono, tempfile, regex, thiserror, YAML crate); implement small std helpers instead. No Go code generated.
- **v1 boundary:** no Settings page/gear, no local sandboxed Sheet judge, no content-pack installer UI, no Competitive Programming / Vol 17, no authored Go.
- **Locked visuals:** never overwrite `icons/svg/*`, `assets/brand/rustyleet-logo.svg`, `assets/brand/rustyleet-mark-mono.svg`, `mockups/rustyleet-ui-mockup.html`, or `assets/fonts/*`. Full Dota 2 tokens exactly as spec §6.1; zero blue/violet gradients; min font 12px; WCAG AA+ text, ≥3:1 control borders.
- **Locked shell:** opening screen Hub (Dark default, Light toggle); sidebar 244px collapsible/overlay ≤820px containing ONLY brand header, Complete/Sprint switch, COURSE tree, and `Local runner (not sandboxed)` footer; topbar 54px with sidebar toggle, breadcrumb, Hub/Topics/Lesson/Sheet/Mistakes pills, Quick-Ref, theme; no sidebar nav links.
- **Heatmap:** 12 month blocks Jan–Dec, 11×11px cells, 3px gap, 2.5px radius, inline sessions/active-days/max-streak, arrow-key roving focus.
- **Lesson chain (every chapter):** Why → `:::visualizer` → Brute Force → Bottleneck → Optimal → Code (4 langs) → Dry Run → `:::proof` → Edge cases/mistakes `:::callout` → optional `:::advanced` → Practice. Frontmatter format is fixed in Task 6.
- **Snippet standards:** C++20 portable headers (`<bit>`, no `<bits/stdc++.h>`, no `using namespace std;`); C17 portable `<stdint.h>/<stdlib.h>/<stdbool.h>` with midpoint `l + (r - l) / 2`; Python 3.12+ type-annotated stdlib only; Java single self-contained `public class Solution` in `Solution.java`, OpenJDK 17–25+. Compile flags: `-std=c++20 -O2 -Wall -Wextra`, `-std=c17 -O2 -Wall -Wextra`; sanitizer debug: `-O1 -g -fsanitize=address,undefined -fno-omit-frame-pointer`. Both GCC and Clang must work when present.
- **Runner safety:** scoped temp dir per run, 2 s execution timeout, 64 KB combined output cap, actionable error text; sidebar footer always discloses not sandboxed.
- **Persistence:** SQLite at `dirs::data_local_dir()/RustyLeet/progress.db`; theme/track/sidebar_collapsed/split_ratio/last_route restored on boot.
- **Fixed defaults:** JetBrains Mono ligatures off, 4-space indent, auto-detected compiler with GCC/Clang fallback, light/dark toggle only.
- **Verification gate:** `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `scripts/verify_chapter.sh <vol>/<slug>` for every chapter, `python3 scripts/verify_sheet.py`.
- **Checkpoint after Task 27:** pause after the Golden Chapter gate for human confirmation before fanning out Tasks 28–35, so any `gpui 0.3` / `trace.json` / sanitizer issue is fixed once.
- **Git identity:** check `git config user.name` / `user.email` before committing; never invent an identity. Commit on branch `feature/rustyleet-v1` (or the branch the controller names).
- **Topic art dual-mode:** `content/figures/topic-*.svg` must stay legible on both `#101010` and `#FAF9F7`; prefer `currentColor` if `svg().text_color(...)` works in GPUI 0.3, otherwise use balanced mid-tone colors verified for contrast on both (no dark-only `#F4F1EC` strokes or CSS `var(...)`).
- **Sheet 403 policy:** `verify_sheet.py` fails hard on 404/410/DNS/5xx/dead redirects; HTTP 403/429/anti-bot gates are reported distinctly as gated (not dead), verified by subagents via normal browser/GET checks without bypassing CAPTCHAs or bot checks, and replaced only when genuinely dead or Premium-locked.
- **macOS packaging fallback:** do not assume `cargo-bundle` accepts `.svg` icons or emits `.dmg`; generate ICNS via PNG conversion when tools exist or omit the icon, and build `.dmg` with `hdiutil` from the `.app`.

## Review Focus

1. **Content root resolution** — running the app/snippet tools from an arbitrary CWD, with `DSA_CONTENT_DIR` blank/relative/nonexistent or pointing at either a data root or a content dir, must resolve or return an actionable error, never panic. Pinned in Task 5 tests.
2. **Subprocess lifecycle** — hung/chatty/non-UTF-8 snippets, compile failures, and timeouts must kill the child, cap output at 64 KB, clean the temp dir, and surface line/column diagnostics. Pinned in Tasks 8–10 tests.
3. **Trace/source integrity** — off-by-one or zero `line_map` entries, wrong directive kind, missing snippets/tests, or malformed trace JSON must fail validation. Pinned in Task 7 tests and Task 27 golden gate.
4. **Calendar & heatmap navigation** — leap years, month weekday offsets, partial weeks, year boundaries, streak edges, and arrow-key focus across all days without landing on blanks. Pinned in Tasks 13 and 17 tests.
5. **Sheet/persistence/track invariants** — duplicate IDs/URLs, invalid `related_chapter`, Premium without free fallback, non-idempotent migrations, and ADV content leaking in Sprint mode (sidebar, topics, lesson sections, counts). Pinned in Tasks 2, 3, 6, 11, 19, 36 tests.

---

### Task 1: Workspace Bootstrap

**Files:**
- Create: `Cargo.toml`, `crates/dsa-core/Cargo.toml`, `crates/dsa-content/Cargo.toml`, `crates/dsa-runner/Cargo.toml`, `crates/dsa-storage/Cargo.toml`, `crates/dsa-app/Cargo.toml`
- Create: `crates/dsa-core/src/lib.rs`, `crates/dsa-content/src/lib.rs`, `crates/dsa-runner/src/lib.rs`, `crates/dsa-storage/src/lib.rs`, `crates/dsa-app/src/main.rs`

**Interfaces:**
- Produces: workspace members `dsa-core`, `dsa-content`, `dsa-runner`, `dsa-storage`, `dsa-app`; workspace dependency table exactly matching spec §4.2; `dsa-app` binary `dsa-app` (name `RustyLeet` optional, use `dsa-app`).

- [ ] **Step 1: Write root and member manifests** with `[workspace] resolver = "3"`, `[workspace.package] edition = "2024"`, `rust-version = "1.101.0"`, `license = "MIT"`, and `[workspace.dependencies]` pinned verbatim from AGENTS.md. Per-crate deps: core `{serde, serde_json}`; content `{dsa-core, serde, serde_json, anyhow}`; runner `{smol, serde, serde_json}`; storage `{dsa-core, rusqlite, dirs, anyhow, serde_json}`; app `{gpui, gpui-kit, dsa-core, dsa-content, dsa-runner, dsa-storage, smol, serde, serde_json, anyhow, open, tracing, tracing-subscriber, dirs}`. All use `xxx.workspace = true`.
- [ ] **Step 2: Add stub lib/main files** (`main.rs` prints an actionable "app not wired yet" error and exits 1; unit test asserts stub).
- [ ] **Step 3: Verify dependency resolution:** run `cargo check --workspace`; expected: pinned graph resolves and compiles (first build downloads gpui/gpui-kit).
- [ ] **Step 4: Commit:** `git add Cargo.toml crates && git commit -m "scaffold 5-crate RustyLeet workspace"`.

---

### Task 2: dsa-core Curriculum, Track Filter & Topic Cards

**Files:**
- Modify: `crates/dsa-core/src/lib.rs` (`pub mod curriculum; pub mod sheet; pub mod trace;`)
- Create: `crates/dsa-core/src/curriculum.rs`

**Interfaces:**
- Consumes: `serde::{Serialize, Deserialize}`.
- Produces:
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Track { #[default] Complete, Sprint }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chapter {
    pub slug: String,        // "sorting/merge-sort"
    pub title: String,
    pub summary: String,
    pub est_minutes: u32,
    #[serde(default)] pub advanced: bool,
    pub snippet_dir: String, // equals slug
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Volume { pub number: u32, pub slug: String, pub title: String, pub summary: String, pub chapters: Vec<Chapter> }
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TopicCard { pub id: String, pub title: String, pub blurb: String, pub volume_slug: String, pub art: String, #[serde(default)] pub advanced: bool }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Curriculum { pub volumes: Vec<Volume>, pub topics: Vec<TopicCard> }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LessonSection { pub id: String, pub title: String, pub advanced: bool }

impl Track {
    pub fn includes_advanced(self) -> bool;
    pub fn filtered_chapters<'a>(self, volume: &'a Volume) -> Vec<&'a Chapter>;
    pub fn filtered_volumes(self, curriculum: &Curriculum) -> Vec<Volume>;
    pub fn filtered_topics<'a>(self, curriculum: &'a Curriculum) -> Vec<&'a TopicCard>;
    pub fn chapter_count(self, curriculum: &Curriculum) -> usize;
}
impl Curriculum {
    pub fn validate(&self) -> Result<(), Vec<String>>; // unique volume/chapter/topic ids, slug=="<vol>/<chapter>", snippet_dir==slug, nonempty titles, topics reference existing volumes
    pub fn find_chapter(&self, slug: &str) -> Option<(&Volume, &Chapter)>;
    pub fn next_chapter(&self, slug: &str) -> Option<&Chapter>;
    pub fn prev_chapter(&self, slug: &str) -> Option<&Chapter>;
}
```
- [ ] **Step 1: Write failing tests** in `curriculum.rs`: `sprint_hides_advanced_and_empty_volumes` (volume with only ADV chapters omitted by `filtered_volumes`; count drop), `complete_includes_all`, `validate_rejects_duplicate_slug_and_bad_prefix`, `next_prev_walk_in_order`, `topic_filter_hides_adv_in_sprint`.
- [ ] **Step 2: Run** `cargo test -p dsa-core`; expected: FAIL (missing types).
- [ ] **Step 3: Implement `curriculum.rs`** per interface; `filtered_volumes` clones volumes with Sprint-filtered chapters and drops empties; `next/prev` traverse flat chapter order across volumes.
- [ ] **Step 4: Run** `cargo test -p dsa-core`; expected: PASS.
- [ ] **Step 5: Commit** `dsa-core: curriculum, track filter, topic cards`.

---

### Task 3: dsa-core DSA Sheet Schema & Free-Fallback Validator

**Files:**
- Create: `crates/dsa-core/src/sheet.rs`

**Interfaces:**
- Produces:
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Difficulty { Easy, Medium, Hard }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Platform { LeetCode, GeeksforGeeks, Code360, NeetCode }
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlatformLink { pub platform: Platform, pub url: String, pub is_free: bool }
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SheetProblem {
    pub id: u32, pub slug: String, pub title: String, pub description: String,
    pub difficulty: Difficulty, pub tags: Vec<String>, pub related_chapter: String,
    pub primary_link: PlatformLink,
    #[serde(default)] pub alternate_links: Vec<PlatformLink>,
    #[serde(default)] pub is_premium_redirect: bool,
}
impl PlatformLink { pub fn host_matches_platform(&self) -> bool; }
pub fn validate_sheet(problems: &[SheetProblem], valid_chapters: &[String], expected_count: usize) -> Result<(), Vec<String>>;
```
`validate_sheet` checks: count == expected_count; unique non-zero ids, unique slugs, unique titles, unique primary URLs and no URL repeated anywhere; nonempty title/description/tags/slug; `related_chapter` in list; `primary_link.url` HTTPS with host matching platform (`leetcode.com`, `geeksforgeeks.org`, `naukri.com/code360` or `codingninjas.com/code360`, `neetcode.io`); `primary_link.is_free == true`; if `is_premium_redirect` then `primary_link.platform != LeetCode`; alternate links HTTPS/host-valid and not duplicating primary.
- [ ] **Step 1: Write failing tests**: helper `valid_problem(id)`; assert valid set passes; cases fail for wrong count, duplicate id/url, bad chapter, `is_premium_redirect` with LeetCode primary, non-free primary, http URL, platform/host mismatch.
- [ ] **Step 2: Run** `cargo test -p dsa-core sheet`; expected: FAIL.
- [ ] **Step 3: Implement `sheet.rs`** returning all errors, not just first.
- [ ] **Step 4: Run** `cargo test -p dsa-core`; expected: PASS.
- [ ] **Step 5: Commit** `dsa-core: sheet schema and free-fallback validator`.

---

### Task 4: dsa-core Six Trace Schemas

**Files:**
- Create: `crates/dsa-core/src/trace.rs`

**Interfaces:**
- Produces:
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TraceKind { Array1D, Grid2D, LinearNode, TreeHeapTrie, Graph, RecursionTree }
impl TraceKind { pub fn as_str(self) -> &'static str; pub fn parse(s: &str) -> Option<Self>; }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct LineMap { pub cpp: usize, pub c: usize, pub py: usize, pub java: usize }
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct StepMeta {
    pub step_index: usize, pub narration: String,
    #[serde(default)] pub variables: BTreeMap<String, serde_json::Value>,
    pub line_map: LineMap,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Trace {
    Array1D(Array1DTrace), Grid2D(Grid2DTrace), LinearNode(LinearNodeTrace),
    TreeHeapTrie(TreeHeapTrieTrace), Graph(GraphTrace), RecursionTree(RecursionTreeTrace),
}
impl Trace { pub fn kind(&self) -> TraceKind; pub fn step_count(&self) -> usize; pub fn step_meta(&self, step: usize) -> Option<&StepMeta>; pub fn line_maps(&self) -> Vec<&LineMap>; }
```
Every step struct embeds `#[serde(flatten)] pub meta: StepMeta` and carries a full visual snapshot:
- `Array1DStep { array: Vec<i64>, active: Vec<usize>, compare: Option<[usize;2]>, markers: BTreeMap<String, usize>, aux: Option<Vec<i64>> }`; `Array1DTrace { steps }`.
- `Grid2DStep { grid: Vec<Vec<i64>>, active: Vec<[usize;2]>, visited: Vec<[usize;2]>, path: Vec<[usize;2]>, frontier: Vec<[usize;2]> }`.
- `LinearNodeStep { nodes: Vec<LinearNode { id: String, label: String, next: Option<usize> }>, active: Option<usize>, visited: Vec<usize>, pointers: BTreeMap<String, Option<usize>> }`.
- `TreeHeapTrieStep { nodes: Vec<VisNode { id: String, label: String, parent: Option<usize>, children: Vec<usize>, edge_labels: Vec<String>, value: Option<i64> }>, root: Option<usize>, active: Option<usize>, highlighted: Vec<usize>, compare: Vec<usize> }`.
- `GraphStep { nodes: Vec<GraphNode { id: String, label: String, x: f32, y: f32 }>, edges: Vec<GraphEdge { from: usize, to: usize, weight: Option<i32>, directed: bool, label: Option<String> }>, visited: Vec<usize>, frontier: Vec<usize>, active_node: Option<usize>, active_edge: Option<usize>, distances: Vec<Option<i64>> }`.
- `RecursionFrame { id: String, parent: Option<usize>, label: String, args: Vec<String>, return_value: Option<String>, state: FrameState }`, `FrameState { Pending, Active, Returned }`; `RecursionTreeStep { frames: Vec<RecursionFrame>, active: Option<usize>, call_stack: Vec<usize> }`.
- [ ] **Step 1: Write failing tests**: for each of 6 kinds construct a one-step trace, serialize, assert top-level `"kind"` string and flat step keys (`step_index`, `narration`, `variables`, `line_map`, visual field), deserialize back equal; unknown kind fails; `line_maps` returns all steps.
- [ ] **Step 2: Run** `cargo test -p dsa-core trace`; expected: FAIL.
- [ ] **Step 3: Implement schemas** with `#[serde(default)]` on optional collections and `FrameState` snake_case.
- [ ] **Step 4: Run** `cargo test -p dsa-core`; expected: PASS.
- [ ] **Step 5: Commit** `dsa-core: six trace schemas`.

---

### Task 5: dsa-content Path Resolution

**Files:**
- Create: `crates/dsa-content/src/paths.rs`; Modify `crates/dsa-content/src/lib.rs` (`pub mod paths; ...`)

**Interfaces:**
- Produces:
```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContentPaths { /* private data_root, content_dir */ }
impl ContentPaths {
    pub fn new(data_root: PathBuf) -> Self; // content_dir = data_root/content
    pub fn from_parts(data_root: PathBuf, content_dir: PathBuf) -> Self;
    pub fn data_root(&self) -> &Path;
    pub fn content_dir(&self) -> &Path;
    pub fn snippets_dir(&self) -> PathBuf; // data_root/snippets
    pub fn sheet_path(&self) -> PathBuf;   // data_root/sheet/problems.json
    pub fn assets_dir(&self) -> PathBuf;
    pub fn icons_dir(&self) -> PathBuf;
    pub fn lesson_path(&self, chapter_slug: &str) -> PathBuf; // content_dir/<slug>.md
    pub fn snippet_dir(&self, chapter_slug: &str) -> PathBuf;
}
pub fn resolve() -> anyhow::Result<ContentPaths>;
pub fn resolve_with(env_override: Option<&Path>, exe: Option<&Path>, manifest_dir: Option<&Path>, cwd: Option<&Path>) -> anyhow::Result<ContentPaths>;
```
Resolution order: (1) `DSA_CONTENT_DIR`: if it contains `content/curriculum.json` treat as data root; else if it contains `curriculum.json` treat it as content dir with parent as data root; blank/nonexistent → actionable error naming `DSA_CONTENT_DIR`. (2) executable-relative: exe parent, exe parent/`../Resources`, exe parent/`../Resources/app` (macOS bundle friendly), exe parent/`..` checking `content/curriculum.json`. (3) dev fallback walking ancestors of `manifest_dir` then `cwd` for `content/curriculum.json`. Never panic on non-UTF-8 env (`var_os`).
- [ ] **Step 1: Write failing tests** using a temp-dir helper (std only, Drop cleanup): override as data root, override as content dir, blank override errors and mentions `DSA_CONTENT_DIR`, exe-relative layout resolves even with unrelated CWD, missing everything lists attempted roots. Run from test process with no reliance on actual env.
- [ ] **Step 2: Run** `cargo test -p dsa-content paths`; expected: FAIL.
- [ ] **Step 3: Implement `paths.rs`**; use `std::env::var_os("DSA_CONTENT_DIR")` only in `resolve()`.
- [ ] **Step 4: Run** `cargo test -p dsa-content paths`; expected: PASS.
- [ ] **Step 5: Commit** `dsa-content: robust data root resolution`.

---

### Task 6: dsa-content Frontmatter & Directive Parser

**Files:**
- Create: `crates/dsa-content/src/markdown.rs`; Modify `lib.rs` (re-export + `load_lesson(paths, slug)`, `load_trace(paths, slug)`)

**Interfaces:**
- Produces:
```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Frontmatter { pub title: String, pub volume: String, pub slug: String, pub summary: String, pub est_minutes: u32, #[serde(default)] pub advanced: bool }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LessonDoc { pub frontmatter: Frontmatter, pub sections: Vec<Section> }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section { pub id: String, pub title: String, pub level: u8, pub advanced: bool, pub blocks: Vec<Block> }
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    Markdown(String),
    Visualizer(VisualizerBlock),
    Callout(CalloutBlock),
    Proof(ProofBlock),
}
#[derive(Debug, Clone, PartialEq, Eq)] pub struct VisualizerBlock { pub kind: TraceKind, pub title: Option<String> }
#[derive(Debug, Clone, PartialEq, Eq)] pub struct CalloutBlock { pub title: String, pub body: String }
#[derive(Debug, Clone, PartialEq, Eq)] pub struct ProofBlock { pub title: String, pub body: String }
#[derive(Debug, Clone, PartialEq, Eq)] pub struct MarkdownError { pub line: usize, pub message: String }
impl LessonDoc {
    pub fn visible_sections(&self, track: Track) -> Vec<&Section>;
    pub fn has_section(&self, title_contains: &str) -> bool;
}
pub fn parse_lesson(source: &str) -> Result<LessonDoc, MarkdownError>;
```
Frontmatter: leading `---` block (LF/CRLF), one `key: value` per line; required keys `title`, `volume`, `slug`, `summary`, `est_minutes`, `advanced` (default false if omitted? require explicit `advanced`; default false). Unknown/duplicate keys and bad numbers error with 1-based line. Body: `## Title` opens section (`level=2`, `id = slugify(title)` with `-2` suffix on collision); content before first `##` (besides blank) is an implicit section titled `frontmatter.title`; paragraphs/lists/code fences stay raw inside `Block::Markdown` (trimmed, internal blank lines preserved). Directives use `:::name ...` opener and a line `:::` closer; nested directives error; unclosed error at opener line:
- `:::visualizer kind=<trace_kind> [title="..."]` — empty body required; unknown kind error.
- `:::callout [title="..."]` — body required; default title `"Watch out"`.
- `:::proof [title="..."]` — body required; default title `"Why it works"`.
- `:::advanced` — marks all enclosed sections/blocks advanced; if it contains `##` headings those sections get `advanced = true`; if it wraps non-heading content, create/reuse a trailing section titled `"Advanced"` (`id = "advanced"`) with `advanced = true`.
- [ ] **Step 1: Write failing tests**: fixture with frontmatter + 5 sections + all 4 directives; CRLF parses equal to LF; `visible_sections(Sprint)` drops `:::advanced` sections and keeps normal; errors for unclosed `:::callout`, unknown directive, unknown visualizer kind, nested directive, bad frontmatter line with exact line number; duplicate heading ids get `-2`; non-empty visualizer body errors.
- [ ] **Step 2: Run** `cargo test -p dsa-content markdown`; expected: FAIL.
- [ ] **Step 3: Implement parser** line-by-line; no regex crate; directive attributes parsed by whitespace split supporting quoted title. `load_lesson` reads `lesson_path`, checks `frontmatter.slug == chapter_slug`; `load_trace` reads `snippet_dir/trace.json` and deserializes `Trace` with anyhow context.
- [ ] **Step 4: Run** `cargo test -p dsa-content`; expected: PASS.
- [ ] **Step 5: Commit** `dsa-content: frontmatter and directive parser`.

---

### Task 7: dsa-content Curriculum/Sheet Loaders, Validator & CLI

**Files:**
- Create: `crates/dsa-content/src/sheet_loader.rs`, `crates/dsa-content/src/validator.rs`, `crates/dsa-content/src/bin/dsa-validate.rs`; Modify: `lib.rs`

**Interfaces:**
- Produces:
```rust
// lib.rs
pub fn load_curriculum(paths: &ContentPaths) -> anyhow::Result<Curriculum>; // reads content/curriculum.json {volumes:[...]} + content/topics.json {topics:[...]} and Curriculum::validate
pub fn load_sheet(path: &Path) -> anyhow::Result<Vec<SheetProblem>>;
pub fn load_sheet_validated(paths: &ContentPaths) -> anyhow::Result<Vec<SheetProblem>>; // expected count 520

// sheet_loader.rs
pub fn load_and_validate_sheet(path: &Path, valid_chapters: &[String], expected_count: usize) -> anyhow::Result<Vec<SheetProblem>>;

// validator.rs
pub struct TestCase { pub name: String, pub stdin: String, pub expected_stdout: String }
pub struct TestFile { pub cases: Vec<TestCase> }
pub struct ValidationReport { pub chapter: String, pub checks: Vec<String> }
pub fn validate_chapter(paths: &ContentPaths, chapter_slug: &str) -> anyhow::Result<ValidationReport>;
```
`validate_chapter` checks, collecting all failures in one error: chapter exists in curriculum & topics/volume consistent; `content/<slug>.md` exists and parses; frontmatter slug/volume match; lesson contains ≥1 Visualizer whose kind matches `trace.json`'s kind, ≥1 Proof, ≥1 Callout, and a section matching "Practice"; snippet files `solution.cpp`, `solution.c`, `solution.py`, `Solution.java`, `tests.json`, `trace.json` exist; `tests.json` has ≥1 case with unique nonempty names; `trace.json` deserializes into `Trace`, has ≥1 step with sequential `step_index` starting 0; every `line_map` field is `1..=line_count` for the corresponding source (`cpp→solution.cpp`, `c→solution.c`, `py→solution.py`, `java→Solution.java`); source files nonempty; C++ banned-pattern check (`bits/stdc++.h`, `using namespace std`); C midpoint check not required statically. Report lists passed checks.
- CLI `dsa-validate`: `chapter <slug> [--data-root <path>]`, `curriculum [--data-root <path>]`, `sheet <problems.json> [--expected <n>]`. Prints `PASS ...` / errors to stderr, exit 1 on failure. `--data-root` maps to `ContentPaths::new`.
- [ ] **Step 1: Write failing tests** with temp fixture tree (valid minimal chapter: 4 tiny source files with known line counts, one-step array trace, one test, lesson with directives): valid passes; zero/too-large `line_map` fails naming field+step; mismatched visualizer kind fails; missing `Solution.java` fails; missing proof/callout fails; banned `<bits/stdc++.h>` fails; sheet loader rejects duplicate IDs/bad chapter via core validator.
- [ ] **Step 2: Run** `cargo test -p dsa-content`; expected: FAIL.
- [ ] **Step 3: Implement loaders, validator, and CLI** (`SheetFile` is a bare JSON array; curriculum files wrappers `{"volumes":[...]}`, `{"topics":[...]}`).
- [ ] **Step 4: Run** `cargo test -p dsa-content && cargo run -q -p dsa-content --bin dsa-validate -- --help`; expected: PASS and usage output.
- [ ] **Step 5: Commit** `dsa-content: loaders, validator, and CLI`.

---

### Task 8: dsa-runner Toolchain Probing & Actionable Errors

**Files:**
- Create: `crates/dsa-runner/src/probe.rs`, `crates/dsa-runner/src/errors.rs`; Modify: `lib.rs` (`pub mod probe; pub mod errors; pub mod process; pub mod runner; pub use ...`)

**Interfaces:**
- Produces:
```rust
// probe.rs
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolInfo { pub program: String, pub path: PathBuf, pub version: String }
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Toolchain { pub gpp: Option<ToolInfo>, pub gcc: Option<ToolInfo>, pub clangpp: Option<ToolInfo>, pub clang: Option<ToolInfo>, pub python3: Option<ToolInfo>, pub uv: Option<ToolInfo>, pub javac: Option<ToolInfo>, pub java: Option<ToolInfo> }
pub fn probe_toolchains() -> Toolchain; // OnceLock cached
pub fn probe_with_path(path_var: &OsStr) -> Toolchain; // uncached, testable

// errors.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum Language { Cpp20, C17, Python3, Java }
impl Language { pub const ALL: [Language;4]; pub fn label(self) -> &'static str; pub fn source_filename(self) -> &'static str; }
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum Phase { Compile, Run }
#[derive(Debug)] pub enum RunnerError {
    MissingTool { language: Language, tool: &'static str, hint: String },
    CompileFailed { language: Language, compiler: String, diagnostics: String, first_error_line: Option<u32> },
    Timeout { phase: Phase, seconds: u64, partial_stdout: String, partial_stderr: String },
    OutputLimitExceeded { phase: Phase, limit_bytes: usize },
    Io(std::io::Error),
}
impl std::fmt::Display for RunnerError; impl std::error::Error for RunnerError {}
pub fn parse_diagnostic_location(diagnostics: &str) -> Option<(u32, Option<u32>)>; // file:line[:col]: error:
```
Probe rules: split PATH with `std::env::split_paths`; on Windows also check `.exe`/`.bat`/`.cmd`; skip non-files; version via `--version` (gcc/g++/clang/clang++/python3/uv) or `-version` (javac/java), 2 s timeout, first non-empty stdout/stderr line trimmed; probe failures yield `None` not panic. Error messages actionable: missing g++/clang++ names both install options; compile failure includes trimmed diagnostics and `line N` hint; timeout says 2 s limit; cap says 64 KB.
- [ ] **Step 1: Write failing tests** (unix `#[cfg(unix)]` fake executable shell scripts in temp dir; Windows skip): PATH with fake `g++` returns version line; probe order/absence; script that exits nonzero still resolves path with fallback version `"unknown"`; `parse_diagnostic_location` for GCC `"solution.cpp:12:5: error: ..."`, Clang same shape, Java `"Solution.java:7: error: ..."`, none on garbage; Display assertions contain actionable phrases.
- [ ] **Step 2: Run** `cargo test -p dsa-runner`; expected: FAIL.
- [ ] **Step 3: Implement `probe.rs` and `errors.rs`**; use std::process with wait timeout via polling? Use a small helper `run_capture` in probe using `std::process::Command` with piped output and `try_wait` loop up to 2 s, kill on timeout (no Tokio). Cap version output to first 4 KB.
- [ ] **Step 4: Run** `cargo test -p dsa-runner`; expected: PASS.
- [ ] **Step 5: Commit** `dsa-runner: PATH probe and actionable errors`.

---

### Task 9: dsa-runner smol Process Executor

**Files:**
- Create: `crates/dsa-runner/src/process.rs`

**Interfaces:**
- Produces:
```rust
pub const RUN_TIMEOUT: Duration = Duration::from_secs(2);
pub const COMPILE_TIMEOUT: Duration = Duration::from_secs(30);
pub const OUTPUT_CAP: usize = 64 * 1024;
pub struct ProcessRequest { pub program: PathBuf, pub args: Vec<String>, pub cwd: PathBuf, pub stdin: Vec<u8>, pub timeout: Duration, pub output_cap: usize }
pub struct ProcessOutput { pub stdout: Vec<u8>, pub stderr: Vec<u8>, pub exit_code: i32 }
pub async fn run_process(req: ProcessRequest) -> Result<ProcessOutput, RunnerError>;
pub struct TempDir { /* path */ }
impl TempDir { pub fn create(prefix: &str) -> std::io::Result<Self>; pub fn path(&self) -> &Path; }
impl Drop for TempDir; // remove_dir_all ignore errors
```
Implementation: `smol::process::Command` with piped stdin/stdout/stderr; spawn; write stdin in a task (drop handle after write); read stdout and stderr concurrently counting combined bytes; if combined > cap kill child and return `OutputLimitExceeded`; race entire operation against `smol::Timer::after(timeout)`; on timeout kill child, reap, return `Timeout` with partial output (lossy decoded); non-UTF-8 bytes preserved in `Vec<u8>` (runner converts lossy). Never leave child running.
- [ ] **Step 1: Write failing tests** (`#[cfg(test)]` async via `smol::block_on`; use `python3` when probe finds it, skip with message otherwise): stdin echo exits 0; exit code 7 preserved; sleep 5 with `timeout=100ms` → `Timeout`; print 200 KB with cap 1024 → `OutputLimitExceeded`; printing bytes `\xff\xfe` returns raw bytes; `TempDir` removed on drop.
- [ ] **Step 2: Run** `cargo test -p dsa-runner process`; expected: FAIL.
- [ ] **Step 3: Implement `process.rs`** using `smol::io::{AsyncReadExt, AsyncWriteExt}`, `smol::future::or` race, select-loop for output cap.
- [ ] **Step 4: Run** `cargo test -p dsa-runner`; expected: PASS.
- [ ] **Step 5: Commit** `dsa-runner: bounded smol temp-dir executor`.

---

### Task 10: dsa-runner Language Implementations

**Files:**
- Create: `crates/dsa-runner/src/runner.rs`; Modify: `lib.rs` re-exports

**Interfaces:**
- Produces:
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum CompilerChoice { Auto, Gnu, Clang }
#[derive(Debug, Clone)] pub struct RunRequest { pub language: Language, pub source: PathBuf, pub stdin: String, pub sanitize: bool, pub compiler: CompilerChoice }
#[derive(Debug, Clone)] pub struct RunResult { pub language: Language, pub compiler: String, pub stdout: String, pub stderr: String, pub exit_code: i32, pub duration_ms: u128 }
#[derive(Debug, Clone, Copy)] pub struct ExecLimits { pub timeout: Duration, pub compile_timeout: Duration, pub output_cap: usize }
impl Default for ExecLimits { /* RUN_TIMEOUT, COMPILE_TIMEOUT, OUTPUT_CAP */ }
pub trait LanguageRunner {
    fn language(&self) -> Language;
    fn run<'a>(&'a self, req: &'a RunRequest, toolchain: &'a Toolchain, limits: &'a ExecLimits)
        -> Pin<Box<dyn std::future::Future<Output = Result<RunResult, RunnerError>> + Send + 'a>>;
}
pub fn runner_for(language: Language) -> Box<dyn LanguageRunner>; // Cpp20Runner, C17Runner, Python3Runner, JavaRunner
pub async fn run_snippet(req: &RunRequest, toolchain: &Toolchain, limits: &ExecLimits) -> Result<RunResult, RunnerError>;
```
Behavior: create `TempDir::create("rustyleet-run")`; copy source bytes to `language.source_filename()` (C++ compile to `solution`; C to `solution`; Java `javac -encoding UTF-8 Solution.java` then `java -cp <tmp> Solution`; Python `python3 -I solution.py`, fallback `uv run python solution.py` when only uv). Compile flags per Global Constraints; sanitize adds debug flags (`-O1 -g -fsanitize=address,undefined -fno-omit-frame-pointer`) for C/C++; Python run uses `-I`; Java no sanitize. Compiler auto: `g++` then `clang++` for C++; `gcc` then `clang` for C; explicit choice missing → `MissingTool`. Compile nonzero → `CompileFailed` with joined diagnostics and `first_error_line`; run nonzero returns `Ok(RunResult)` with exit_code + stderr (so UI can show sanitizer output); timeout/cap propagate; stdout/stderr converted lossy UTF-8; temp dir dropped on all paths. Run output timeout applies to execution only; compile uses compile_timeout.
- [ ] **Step 1: Write failing integration tests** `crates/dsa-runner/tests/runner.rs` (each test returns early when required tool absent): C++20 `#include <iostream>` echo reverse 3 ints; C17 midpoint sort; Python typed function; Java `public class Solution`; C++ compile error extracts first_error_line; forced `CompilerChoice::Clang` with empty `Toolchain::default()` yields `MissingTool`; Python infinite loop with `timeout=100ms` yields `Timeout`; Python 200 KB print with cap 1024 yields `OutputLimitExceeded`; C++ sanitizer writes past array end and stderr contains `AddressSanitizer` (skip if compile/run can't support ASan).
- [ ] **Step 2: Run** `cargo test -p dsa-runner`; expected: FAIL.
- [ ] **Step 3: Implement `runner.rs`** and export `Language`, `RunRequest`, etc. and `probe` types from lib root.
- [ ] **Step 4: Run** `cargo test -p dsa-runner`; expected: PASS (compiler-guarded tests may skip absent tools).
- [ ] **Step 5: Commit** `dsa-runner: C++20, C17, Python, Java runners`.

---

### Task 11: dsa-storage Dates, Migrations & SQLite Open

**Files:**
- Create: `crates/dsa-storage/src/date.rs`, `crates/dsa-storage/src/migrations.rs`; Modify: `lib.rs` (`pub mod date; pub mod migrations; pub mod repo; pub mod heatmap;`)

**Interfaces:**
- Produces:
```rust
// date.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CivilDate { /* pub year: i32, pub month: u8, pub day: u8 */ }
impl CivilDate {
    pub fn new(year: i32, month: u8, day: u8) -> Option<Self>;
    pub fn from_days(days: i64) -> Self; // 1970-01-01 = 0
    pub fn to_days(self) -> i64;
    pub fn parse_iso(s: &str) -> Option<Self>; // YYYY-MM-DD
    pub fn to_iso(self) -> String;
    pub fn add_days(self, delta: i64) -> Self;
    pub fn next_day(self) -> Self;
    pub fn weekday_sun0(self) -> u8; // 0=Sunday
    pub fn today_utc() -> Self;
}
// migrations.rs
pub const SCHEMA_VERSION: i64 = 1;
pub fn default_db_path() -> anyhow::Result<PathBuf>; // dirs::data_local_dir()/RustyLeet/progress.db
pub fn open(path: &Path) -> anyhow::Result<Connection>;
pub fn open_in_memory() -> anyhow::Result<Connection>;
pub fn migrate(conn: &mut Connection) -> anyhow::Result<()>;
```
Schema v1 exactly: `schema_migrations(version INTEGER PRIMARY KEY, applied_at INTEGER NOT NULL)`, `lesson_progress(chapter_slug TEXT PRIMARY KEY, scroll_pct REAL NOT NULL DEFAULT 0, completed_at INTEGER, last_section_id TEXT)`, `sheet_status(problem_id INTEGER PRIMARY KEY, solved INTEGER NOT NULL DEFAULT 0, solved_at INTEGER, attempts INTEGER NOT NULL DEFAULT 0)`, `solve_twice_queue(id INTEGER PRIMARY KEY AUTOINCREMENT, problem_id INTEGER NOT NULL, interval_days INTEGER NOT NULL CHECK(interval_days IN (3,14)), due_at INTEGER NOT NULL, completed_at INTEGER)`, `mistake_log(id INTEGER PRIMARY KEY AUTOINCREMENT, chapter_slug TEXT, problem_id TEXT, tag TEXT NOT NULL, note TEXT NOT NULL, created_at INTEGER NOT NULL, resolved_at INTEGER)` (adds `resolved_at` needed for persisted Resolved action), `activity_log(date_iso TEXT PRIMARY KEY, count INTEGER NOT NULL DEFAULT 0 CHECK(count >= 0))`, `prefs(key TEXT PRIMARY KEY, value TEXT NOT NULL)`, plus index `idx_solve_twice_due ON solve_twice_queue(due_at)`. Migrations run inside a transaction, create parent dirs, record version; rerunning is a no-op. `default_db_path` error says data directory unavailable.
- [ ] **Step 1: Write failing tests**: leap year Feb 29 2024 valid / 2023 invalid; epoch roundtrip (0 ↔ 1970-01-01, 2026-12-30 weekday); `parse_iso` rejects `2026-2-3`; migrate twice keeps one schema_migrations row; all tables exist; CHECK rejects interval 5; reopen temp-file DB preserves data and parent dir creation; `default_db_path` ends with `RustyLeet/progress.db`.
- [ ] **Step 2: Run** `cargo test -p dsa-storage`; expected: FAIL.
- [ ] **Step 3: Implement civil-date arithmetic** (days-from-civil / civil-from-days std-only) and migrations.
- [ ] **Step 4: Run** `cargo test -p dsa-storage`; expected: PASS.
- [ ] **Step 5: Commit** `dsa-storage: civil dates and versioned migrations`.

---

### Task 12: dsa-storage Repository Queries

**Files:**
- Create: `crates/dsa-storage/src/repo.rs`

**Interfaces:**
- Produces:
```rust
pub struct Storage { /* conn */ }
impl Storage {
    pub fn open(path: &Path) -> anyhow::Result<Self>;
    pub fn open_in_memory() -> anyhow::Result<Self>;
    // progress
    pub fn save_progress(&self, chapter_slug: &str, scroll_pct: f32, last_section_id: Option<&str>) -> anyhow::Result<()>;
    pub fn complete_chapter(&self, chapter_slug: &str, now: i64) -> anyhow::Result<()>;
    pub fn progress(&self, chapter_slug: &str) -> anyhow::Result<Option<LessonProgress>>;
    pub fn all_progress(&self) -> anyhow::Result<Vec<LessonProgress>>;
    // sheet
    pub fn set_sheet_solved(&self, problem_id: u32, solved: bool, now: i64) -> anyhow::Result<()>;
    pub fn sheet_statuses(&self) -> anyhow::Result<HashMap<u32, SheetStatus>>;
    pub fn solved_count(&self) -> anyhow::Result<u32>;
    // solve twice
    pub fn schedule_solve_twice(&self, problem_id: u32, now: i64) -> anyhow::Result<i64>; // active existing id or new 3d (due=now+3*86400)
    pub fn complete_solve_twice(&self, id: i64, now: i64) -> anyhow::Result<()>; // idempotent; 3d -> creates 14d row due now+14*86400; 14d closes
    pub fn active_solve_twice(&self) -> anyhow::Result<Vec<SolveTwiceItem>>; // completed_at IS NULL order due_at,id
    pub fn due_solve_twice(&self, now: i64) -> anyhow::Result<Vec<SolveTwiceItem>>;
    // mistakes
    pub fn add_mistake(&self, chapter_slug: Option<&str>, problem_id: Option<&str>, tag: MistakeTag, note: &str, now: i64) -> anyhow::Result<i64>;
    pub fn list_mistakes(&self) -> anyhow::Result<Vec<Mistake>>; // created_at DESC, id DESC; includes resolved_at
    pub fn resolve_mistake(&self, id: i64, now: i64) -> anyhow::Result<()>;
    pub fn delete_mistake(&self, id: i64) -> anyhow::Result<()>;
    // prefs & activity
    pub fn get_pref(&self, key: &str) -> anyhow::Result<Option<String>>;
    pub fn set_pref(&self, key: &str, value: &str) -> anyhow::Result<()>;
    pub fn record_activity(&self, date: CivilDate) -> anyhow::Result<u32>;
    pub fn activity_in_year(&self, year: i32) -> anyhow::Result<BTreeMap<CivilDate, u32>>;
}
pub struct LessonProgress { pub chapter_slug: String, pub scroll_pct: f32, pub completed_at: Option<i64>, pub last_section_id: Option<String> }
pub struct SheetStatus { pub problem_id: u32, pub solved: bool, pub solved_at: Option<i64>, pub attempts: u32 }
pub struct SolveTwiceItem { pub id: i64, pub problem_id: u32, pub interval_days: u32, pub due_at: i64, pub completed_at: Option<i64> }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)] #[serde(rename_all = "kebab-case")]
pub enum MistakeTag { OffByOne, Overflow, BaseCase, Stability, Complexity }
impl MistakeTag { pub const ALL: [MistakeTag;5]; pub fn label(self) -> &'static str; pub fn parse(s: &str) -> Option<Self>; }
pub struct Mistake { pub id: i64, pub chapter_slug: Option<String>, pub problem_id: Option<String>, pub tag: MistakeTag, pub note: String, pub created_at: i64, pub resolved_at: Option<i64> }
```
Rules: `save_progress` clamps pct to 0..=100 and upserts without clearing `completed_at`; `complete_chapter` sets `completed_at=now` (preserve if already set? set `COALESCE(completed_at, ?)`); `set_sheet_solved(true)` sets `solved=1`, `solved_at=now`, increments attempts; `false` sets solved 0, clears solved_at, keeps attempts; `record_activity` validates date and upserts count+1 returning new count; unknown pref keys allowed (UI stores fixed v1 keys only); `list_mistakes` errors if stored tag unknown.
- [ ] **Step 1: Write failing tests** in `repo.rs`: progress upsert preserves completion; sheet toggle attempts semantics; solve-twice lifecycle (schedule idempotent active, due filtering, complete 3d creates 14d due +14d, complete 14d closes, complete idempotent no duplicate); mistakes CRUD + resolve timestamp + tag roundtrip; prefs roundtrip/overwrite; activity increments and year filter excludes other years.
- [ ] **Step 2: Run** `cargo test -p dsa-storage repo`; expected: FAIL.
- [ ] **Step 3: Implement `repo.rs`** with rusqlite params/transactions; no unwraps on DB values.
- [ ] **Step 4: Run** `cargo test -p dsa-storage`; expected: PASS.
- [ ] **Step 5: Commit** `dsa-storage: progress, sheet, solve-twice, mistakes, prefs, activity`.

---

### Task 13: dsa-storage Month-Wise Heatmap Aggregation

**Files:**
- Create: `crates/dsa-storage/src/heatmap.rs`

**Interfaces:**
- Produces:
```rust
pub const MONTH_LABELS: [&str; 12] = ["Jan","Feb","Mar","Apr","May","Jun","Jul","Aug","Sep","Oct","Nov","Dec"];
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub struct HeatmapDay { pub date: CivilDate, pub count: u32, pub intensity: u8 } // 0..=4
#[derive(Debug, Clone, PartialEq, Eq)] pub struct HeatmapMonth { pub month: u8, pub label: &'static str, pub weeks: Vec<[Option<HeatmapDay>; 7]> } // col=week, row=Sun..Sat
#[derive(Debug, Clone, PartialEq, Eq)] pub struct HeatmapMonthwise { pub year: i32, pub months: Vec<HeatmapMonth>, pub total_sessions: u32, pub active_days: u32, pub max_streak: u32, pub current_streak: u32 }
pub fn intensity_for(count: u32) -> u8; // 0; 1..=2=>1; 3..=5=>2; 6..=9=>3; >=10=>4
pub fn build_heatmap(year: i32, activity: &BTreeMap<CivilDate, u32>, today: CivilDate) -> HeatmapMonthwise;
pub fn day_label(day: &HeatmapDay) -> String; // "Dec 30, 2026: 2 sessions" | "...: 1 session" | "...: no sessions"
```
Layout: exactly 12 months Jan–Dec for `year`; each month uses week columns starting Sunday, `weeks[col][weekday_sun0]` = Some(day) for days in that month else None (leading/trailing None, no days from adjacent months); 31-day month starting Sunday has 5 weeks, starting Saturday has 6, Feb can have 4/5/6. Stats: `total_sessions`=sum counts in year; `active_days`=days count>0 in year; `max_streak`=longest consecutive calendar-day run with count>0 within year; `current_streak`=consecutive active days ending on `today` (0 if today not in `year` or today inactive).
- [ ] **Step 1: Write failing tests**: intensity thresholds 0,1,2,3,5,6,9,10,11; leap Feb 2024 has 29 days & 5 weeks (Feb 1 2024 Thursday); Dec 2026 layout offset/weeks; monthly blanks never contain other-month days; streak across Jan→Feb and Dec 31; current_streak zero when today outside year/inactive; day_label singular/plural/zero; totals ignore adjacent-year activity.
- [ ] **Step 2: Run** `cargo test -p dsa-storage heatmap`; expected: FAIL.
- [ ] **Step 3: Implement `heatmap.rs`**.
- [ ] **Step 4: Run** `cargo test -p dsa-storage`; expected: PASS.
- [ ] **Step 5: Commit** `dsa-storage: month-wise heatmap aggregation`.

---

### Task 14: dsa-app Theme, State & Keymap Foundations

**Files:**
- Create: `crates/dsa-app/src/theme.rs`, `crates/dsa-app/src/state.rs`, `crates/dsa-app/src/keymap.rs`; Modify: `crates/dsa-app/src/main.rs` (module declarations)

**Interfaces:**
- Produces:
```rust
// theme.rs
pub const FONT_DISPLAY: &str = "Bricolage Grotesque";
pub const FONT_SANS: &str = "IBM Plex Sans";
pub const FONT_MONO: &str = "JetBrains Mono";
pub const MIN_FONT_PX: f32 = 12.0;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)] #[serde(rename_all = "lowercase")]
pub enum ThemeMode { #[default] Dark, Light }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThemeTokens { pub bg: u32, pub bg_rail: u32, pub surface: u32, pub surface_2: u32, pub surface_code: u32, pub line: u32, pub control_border: u32, pub ink: u32, pub ink_secondary: u32, pub ink_muted: u32, pub accent: u32, pub accent_text: u32, pub warn: u32, pub success: u32, pub danger: u32, pub heatmap: [u32;5] }
impl ThemeMode { pub fn tokens(self) -> ThemeTokens; }
pub fn contrast_ratio(a: u32, b: u32) -> f32;
// state.rs
pub enum Route { Hub, Topics, Lesson, Sheet, Mistakes } // as_str/parse lowercase; default Hub
pub struct SplitRatio(f32); // clamped 0.36..=0.62; new/as_f32; step(delta), home(), end()
pub enum SplitKey { Left, Right, Home, End }
pub fn apply_split_key(key: SplitKey, shift: bool, current: SplitRatio) -> SplitRatio; // Left/Right ±0.02 (Shift ±0.05), Home 0.36, End 0.62
pub struct SheetFilter { pub query: String, pub difficulty: Option<Difficulty>, pub tag: Option<String>, pub volume: Option<String> }
pub fn filter_sheet<'a>(problems: &'a [SheetProblem], filter: &SheetFilter) -> Vec<&'a SheetProblem>;
pub fn heatmap_nav(date: CivilDate, key: HeatmapKey, year: i32) -> CivilDate; // Up=-1d, Down=+1d, Left=-7d, Right=+7d clamped to Jan 1..Dec 31 of year
pub enum HeatmapKey { Up, Down, Left, Right }
pub fn clamp_route(route: Route) -> Route;
// keymap.rs (uses gpui_kit::actions! or manual Action derive)
pub fn app_bindings() -> Vec<gpui_kit::KeyBinding>; // secondary-/ QuickRef; secondary-b Sidebar; secondary-1..5 routes; escape CloseOverlay; Lesson context: left/right step, space play; SplitHandle context: left/right/home/end; Heatmap context: arrows
```
Theme tokens exact spec §6.1 hex values (surface-hover optional computed); heatmap ramps exact: dark `[0x2B2B2B,0x4F1912,0x852619,0xBF2E1A,0xE7A34B]`, light `[0xE9E3DC,0xF4C3BC,0xDF7E70,0xBF2E1A,0x7F1D10]`. `contrast_ratio` per WCAG 2.1 relative luminance. `secondary` resolves Cmd on macOS / Ctrl elsewhere via GPUI alias.
- [ ] **Step 1: Write failing unit tests**: contrast ratios dark & light (`ink/bg ≥7`, `ink_secondary/bg ≥4.5`, `ink_muted/bg ≥4.5`, `accent_text/bg ≥4.5`, `accent_ink/accent ≥4.5` use white 0xFFFFFF, `control_border/surface ≥3.0`, `warn`/`success`/`danger` on bg ≥4.5); heatmap exact arrays; SplitRatio clamp/step/home/end (0.36,0.62,shift 0.05); `apply_split_key` all Left/Right/Home/End + shift cases; heatmap_nav clamps/wraps within year; filter_sheet by query/difficulty/tag/volume; `app_bindings` includes all spec §7.5 chords with distinct (keystroke, context) pairs.
- [ ] **Step 2: Run** `cargo test -p dsa-app`; expected: FAIL (app compiles gpui-kit).
- [ ] **Step 3: Implement `theme.rs`, `state.rs`, `keymap.rs`** (pure logic only; `Route` persists lowercase; include `SplitKey` and `apply_split_key`).
- [ ] **Step 4: Run** `cargo test -p dsa-app`; expected: PASS.
- [ ] **Step 5: Commit** `dsa-app: theme tokens, state logic, keymap`.

---

### Task 15: App Bootstrap, Root Shell, Sidebar & Top Bar

**Files:**
- Create: `crates/dsa-app/src/shell/mod.rs`, `crates/dsa-app/src/shell/sidebar.rs`, `crates/dsa-app/src/shell/topbar.rs`; Modify: `main.rs`

**Interfaces:**
- Consumes: `ContentPaths`, `load_curriculum`, `load_sheet_validated`, `Storage`, `ThemeMode`, `Track`, `Route`, `app_bindings`.
- Produces: `DiskAssets { paths: ContentPaths }` implementing `gpui::AssetSource` (`load` reads `data_root.join(path)` via `std::fs::read` → `Cow::Owned`; `list` returns immediate sorted filenames); `RustyLeetApp` entity owning `AppState` (fields: paths, curriculum, sheet, storage, theme, track, route, active_chapter, sidebar_collapsed, overlay_sidebar_open, quick_ref_open, split_ratio, lesson, sheet_filter, mistakes_query, toasts/errors). `SidebarLayout::for_width(width: f32, collapsed: bool, overlay_open: bool) -> SidebarLayout` (enum `Hidden | Docked | Overlay`) breakpoint `OVERLAY_BREAKPOINT = 820.0`. `main()`: parse `--smoke`; `resolve()` paths; load curriculum + validated sheet (or error exit 1 with actionable stderr); `Storage::open(default_db_path())`; restore prefs `theme`, `track`, `sidebar_collapsed`, `split_ratio`, `last_route` with fallbacks; register bundled fonts via `include_bytes!("../../../assets/fonts/…")` + `cx.text_system().add_fonts(...)`; `gpui_kit::application().with_assets(DiskAssets { paths }).run(|cx| { gpui_kit::init(cx); cx.bind_keys(app_bindings()); open_window(...) })`. In smoke mode spawn a task that waits ~300ms (`cx.background_executor().timer`) then calls `cx.quit()` and prints `smoke ok`.
- Shell render: root flex row (sidebar + main column), main column = topbar 54px + active view; sidebar 244px docked when expanded, `bg_rail`, brand hero logo SVG 30×30 (`svg().path("assets/brand/rustyleet-logo.svg")`) + `RustyLeet` wordmark + collapse button; Track switch Complete/Sprint segmented buttons (sync + persist pref `track`); `COURSE` header with `completed / visible_total`; collapsible volume tree (volume header + chapter rows, ADV badge for advanced chapters, active row highlight, completed check icon from `icons/svg/check.svg`), Sprint hides advanced chapters and omits empty volumes; footer `shield-local.svg` + exact text `Local runner (not sandboxed)`. At ≤820px docked sidebar hidden; toggle opens overlay with scrim; Escape/scrim closes. No Hub/Topics/Sheet/Mistakes links in sidebar. Topbar: sidebar toggle, breadcrumb `<volume title> / <chapter title>` or `Study Hub`/`Topics`/`DSA Sheet`/`Mistake Log`, pill nav Hub/Topics/Lesson/Sheet/Mistakes with active state + icon + counters (Topics visible count, Sheet 520, Mistakes unresolved/total), Quick-Ref button with `Ctrl+/`/`Cmd+/` hint, theme toggle sun/moon (`icons/svg/sun.svg`,`moon.svg`) that switches tokens and persists `theme`. Use `icons/svg/*` for all controls; ensure 12px minimum; use `ThemeTokens`.
- [ ] **Step 1: Write failing tests**: `sidebar_layout_breakpoint` (820.0 → Overlay when open, 821.0 → Docked, collapsed → Hidden); `restore_prefs` maps valid/invalid stored values to defaults; `DiskAssets::load` reads temp data root icon bytes and returns None for missing. (GPUI render compiles; interaction covered by smoke + later view tasks.)
- [ ] **Step 2: Run** `cargo test -p dsa-app`; expected: FAIL.
- [ ] **Step 3: Implement `main.rs`, `shell/mod.rs`, `shell/sidebar.rs`, `shell/topbar.rs`**; wire nav clicks to state route + save `last_route`; wire complete/sprint switch visible in both sidebar and Hub.
- [ ] **Step 4: Verify build & tests:** `cargo test -p dsa-app && cargo clippy -p dsa-app --all-targets -- -D warnings`; expected: PASS.
- [ ] **Step 5: Commit** `dsa-app: bootstrap, sidebar, topbar shell`.

---

### Task 16: Quick-Reference Slide-Over Drawer

**Files:**
- Create: `crates/dsa-app/src/shell/quick_ref.rs`

**Interfaces:**
- Produces: `pub struct ConstraintRow { pub input_size: &'static str, pub max_time: &'static str, pub approach: &'static str }`; `pub const COMPLEXITY_ROWS: [ConstraintRow; 7]` exact rows from spec mockup (`n ≤ 10`→`O(n!)`→Permutations/backtracking; `n ≤ 20`→`O(2ⁿ)`→Subsets/bitmask DP; `n ≤ 500`→`O(n³)`→Floyd-Warshall/interval DP; `n ≤ 5×10³`→`O(n²)`→2D DP/nested pair checks; `n ≤ 2×10⁵`→`O(n log n)`→Sorting/heaps/segment tree; `n ≤ 10⁷`→`O(n)`→Two pointers/sliding window/hash; `n ≤ 10¹⁸`→`O(log n)`→Binary search/fast power); `pub const IDIOM_LANGS: [Language;4]`; `pub fn idioms(lang: Language) -> &'static str` containing portable stdlib snippets (vector/sort/lower_bound, qsort/bsearch, bisect/heapq/Counter/deque, Arrays.sort/PriorityQueue/HashMap). Render right slide-over width 500px, scrim, title `Quick Reference`, Escape closes, toggled by Quick-Ref button + `secondary-/`; tabbed language pills; close button; no focus trap crash; draggable? no. Data lives in this module; tests assert 7 rows, 4 non-empty idioms, all language labels.
- [ ] **Step 1: Write failing test** `quick_ref_data_complete` + `quick_ref_escape_closes` state flag test.
- [ ] **Step 2: Run** `cargo test -p dsa-app quick_ref`; expected: FAIL.
- [ ] **Step 3: Implement `quick_ref.rs`** and wire into root shell overlay; persist nothing.
- [ ] **Step 4: Verify:** `cargo test -p dsa-app`; expected: PASS.
- [ ] **Step 5: Commit** `dsa-app: Quick-Reference drawer`.

---

### Task 17: Study Hub & Month-Wise Heatmap Widget

**Files:**
- Create: `crates/dsa-app/src/views/mod.rs`, `crates/dsa-app/src/views/hub.rs`

**Interfaces:**
- Consumes: `Storage`, `HeatmapMonthwise`, `build_heatmap`, `CivilDate::today_utc`, `ThemeTokens`.
- Produces: `pub struct HeatmapFocus { pub selected: CivilDate, pub year: i32 }` with `pub fn new(year, today) -> Self`, `pub fn apply_key(&mut self, key: HeatmapKey) -> CivilDate`, `pub fn label(&self, activity) -> String`; `HubView` entity/helper: Continue card (choose chapter from most recent incomplete lesson progress, else first Complete chapter; shows title, summary, progress bar, `Continue` button → Lesson; if all complete shows 100% + "Review" still opens lesson), Solve Twice queue (active items joined to sheet titles; due badge; `Done` button completes via `Storage::complete_solve_twice(id, now)` and refreshes; empty state "No re-solves scheduled yet"), Track combo card with three labelled progress bars: Complete Course (`completed Complete chapters / total Complete chapters`), Placement Sprint (`completed non-adv chapters / total non-adv chapters`), DSA Sheet (`solved_count / 520`) with text percentages/counts; heatmap card: year `today_utc().year`, 12 month blocks Jan–Dec in a horizontal row, each month grid `grid-template` 7 rows × week columns using 11×11px cells, 3px gap, 2.5px radius, 10px between months, intensity from `ThemeTokens.heatmap`, month labels 12px, inline stats `sessions / active days / max streak` from `HeatmapMonthwise`, each day cell focusable with role Button + accessible label from `day_label`, roving focus (`tab_index` 0 only selected day), arrow keys call `heatmap_nav` and update selected + live readout (`heatmap_label` text rendered with `Role::Status`/aria-live equivalent); clicking month? no. Persist activity? Hub reads `storage.activity_in_year(year)`; record activity when lessons/sheet actions occur (handled in later views; Hub exposes refresh).
- [ ] **Step 1: Write failing tests** (`hub.rs`): `heatmap_focus_arrows_stay_in_year` (Dec 31 Right stays Dec 31; Jan 1 Left stays Jan 1; Down from Feb 28 2023 → Mar 1), `focus_defaults_to_today_or_dec31`, `day_label_readout_matches`; layout constants test `HEATMAP_CELL_PX == 11.0`, `HEATMAP_GAP_PX == 3.0`, `HEATMAP_RADIUS_PX == 2.5`.
- [ ] **Step 2: Run** `cargo test -p dsa-app hub`; expected: FAIL.
- [ ] **Step 3: Implement `views/mod.rs` and `views/hub.rs`** with GPUI elements using theme tokens; compute stats fresh each render from Storage; handle empty activity (all 0 cells, stats zeros) gracefully.
- [ ] **Step 4: Verify:** `cargo test -p dsa-app && cargo clippy -p dsa-app --all-targets -- -D warnings`; expected: PASS.
- [ ] **Step 5: Commit** `dsa-app: Study Hub with compact month-wise heatmap`.

---

### Task 18: Topics Grid View

**Files:**
- Create: `crates/dsa-app/src/views/topics.rs`

**Interfaces:**
- Consumes: `Curriculum`, `Track::filtered_topics`, `Storage::all_progress`, `SheetFilter`.
- Produces: `pub struct TopicFilterState { pub query: String }`, `pub fn visible_topics<'a>(curriculum: &'a Curriculum, track: Track, query: &str) -> Vec<&'a TopicCard>` (case-insensitive title/blurb match; Sprint excludes `advanced`), `pub fn topic_volume_progress(volume: &Volume, progress: &[LessonProgress], track: Track) -> (usize, usize, u32)` (completed / visible chapters, percent 0..=100). Render full-width responsive card grid: each card has numbered index `${num:02}` (12px mono), ADV badge when advanced, static SVG art loaded from `content/topics.json` `art` path via DiskAssets (`svg().path(format!("content/{}", t.art))` — paths stored as `figures/topic-XX.svg`), title, blurb, progress bar with accessible label, percent, `Start`/`Continue` primary button navigating Lesson to first incomplete visible chapter in linked volume (or first visible), `Sheet` outline button navigating Sheet and setting `volume = Some(topic.volume_slug)`. Header search input with `search.svg`; empty state shows `No topics match "<query>"` + `Clear filter` button resetting query. Hide advanced topic cards in Sprint.
- [ ] **Step 1: Write failing tests**: `sprint_hides_advanced_topic_cards`; `filter_matches_title_or_blurb_case_insensitive`; `topic_progress_uses_visible_denominator_in_sprint`.
- [ ] **Step 2: Run** `cargo test -p dsa-app topics`; expected: FAIL.
- [ ] **Step 3: Implement `views/topics.rs`** and wire route in root shell.
- [ ] **Step 4: Verify:** `cargo test -p dsa-app && cargo clippy -p dsa-app --all-targets -- -D warnings`; expected: PASS.
- [ ] **Step 5: Commit** `dsa-app: Topics grid with track filter`.

---

### Task 19: Split-Pane Lesson IDE

**Files:**
- Create: `crates/dsa-app/src/views/lesson.rs`; Modify: `state.rs` (`LessonSession`), `main.rs`/shell routing.

**Interfaces:**
- Consumes: `load_lesson`, `load_trace`, `Storage`, `dsa_runner::{run_snippet, probe_toolchains, ExecLimits, RunRequest, CompilerChoice, Language}`, `Track`, `ThemeTokens`, `SplitKey`/`apply_split_key` from `state.rs`.
- Produces:
```rust
pub struct LoadedLesson {
    pub chapter_slug: String, pub doc: LessonDoc, pub trace: Trace,
    pub sources: BTreeMap<Language, String>, // solution.cpp/.c/.py/Solution.java
    pub first_case: Option<TestCase>,
}
pub struct LessonSession {
    pub loaded: LoadedLesson, pub language: Language, pub step: usize,
    pub playing: bool, pub speed_idx: usize, // SPEEDS = [0.5, 1.0, 1.5, 2.0]
    pub run_state: RunState, pub toc_section: Option<String>, pub progress_pct: f32,
}
pub enum RunState { Idle, Running, Done { language: Language, passed: Option<bool>, stdout: String, stderr: String, compiler: String, duration_ms: u128 }, Failed(String) }
pub fn load_lesson_session(paths: &ContentPaths, chapter_slug: &str) -> anyhow::Result<LessonSession>;
pub fn line_for_language(line_map: &LineMap, language: Language) -> usize;
pub fn apply_trace_step(session: &mut LessonSession, delta: i32); // clamped
pub fn advance_run_state(session: &mut LessonSession, result: Result<RunResult, RunnerError>, expected: Option<&str>);
pub fn build_markdown_blocks(text: &str) -> Vec<ProseBlock>; // pure parser for headings? paragraphs, bullet lists, fenced code, inline code/bold, images
```
Layout: left prose pane width `split_ratio` (36–62%) with scroll container, H1 title, frontmatter meta chips (est minutes, ADV), visible sections filtered by track (hide `advanced` sections in Sprint), inline TOC strip (single horizontal row of section pills; click scrolls/anchors & saves `last_section_id`), `Block::Markdown` rendered with 68ch measure via `build_markdown_blocks` (image `![alt](figures/x.svg)` rendered with `svg().path("content/"+src)`), `Block::Visualizer` rendered as an inline callout card with kind + title and "Step in lab" hint, `Block::Callout` rendered with warning-pitfall icon + title + body, `Block::Proof` rendered with accent border + title + body. Vertical separator width ~6px focusable (`Role::Separator`, aria min/max/now) with drag handling clamping and keyboard Left/Right/Home/End via `apply_split_key`; persist `split_ratio` on release/keyup. Right lab: language tabs `C++20`/`C17`/`Python 3.12`/`Java` (role Tab, selected state), step badge `Step i / n`, visualizer stage: dot-grid background (`surface_code` with dot pattern), visualization via `viz::render_trace(&trace, step, tokens)` (Task 20–22), non-color cues legend (`i·cmp`, `j·cmp`, `set`, `ok`), narration line from `StepMeta.narration` with live region, variables chips, code pane showing current language source with 1-based line numbers min 12px mono, active line highlighted via `line_for_language`; transport single row: Reset, Prev, Play/Pause button min-width 78px, Next, scrubber showing step slider, second row: speed button cycling `SPEEDS`, Run locally button toggles Run drawer; keyboard Lesson context Left/Right step, Space play/pause (outside inputs/buttons; don't hijack while typing in sheet/mistakes); playback loop advances step at `400ms / speed` using GPUI background timer task canceled on pause/end; reaching last step stops playing. Prose scroll updates progress pct (estimated from scroll offset / max) throttled, saves `Storage::save_progress`; reaching bottom (>=95%) calls `complete_chapter` and `record_activity(today)`; initial load with no progress starts at section 0. Run locally: builds `RunRequest` for current language from `loaded.sources` temp? Runner takes source path from disk snippet dir (`snippet_dir/solution.{cpp,c,py}` / `Solution.java`); stdin = first test case stdin or empty; `sanitize=false`; spawn via `cx.background_spawn` (or background thread running `smol::block_on`) so UI is not blocked; on completion compare trimmed stdout to expected stdout (if first case exists) → `RunState::Done`; drawer shows compiler, duration, PASS/FAIL text (not color-only), stdout/stderr in mono scroll area, actionable error text for `RunnerError`.
- [ ] **Step 1: Write failing tests**: `line_for_language_maps_all_four`; `trace_step_clamps_at_ends`; `apply_split_key_all_bindings`; `sprint_hides_advanced_lesson_sections`; `run_state_pass_fail_compares_expected`; `markdown_blocks_parse_paragraph_list_code_and_image`; playback speed array constant.
- [ ] **Step 2: Run** `cargo test -p dsa-app lesson`; expected: FAIL.
- [ ] **Step 3: Implement `lesson.rs`** (load session, render panes, separator, code pane, transport, run drawer; call viz stage). Register route loading when navigating via sidebar/topics/continue; handle load errors with inline message + retry.
- [ ] **Step 4: Verify:** `cargo test -p dsa-app && cargo clippy -p dsa-app --all-targets -- -D warnings`; expected: PASS.
- [ ] **Step 5: Commit** `dsa-app: split-pane Lesson IDE with trace player and local run`.

---

### Task 20: Visualizer Framework + Array1D & Grid2D

**Files:**
- Create: `crates/dsa-app/src/viz/mod.rs`, `crates/dsa-app/src/viz/array_1d.rs`, `crates/dsa-app/src/viz/grid_2d.rs`

**Interfaces:**
- Consumes: `dsa_core::trace::{Trace, Array1DStep, Grid2DStep}`, `ThemeTokens`.
- Produces: `pub fn render_trace(trace: &Trace, step: usize, tokens: &ThemeTokens) -> gpui::AnyElement` dispatching to six modules; `pub mod array_1d { pub fn render(step: &Array1DStep, tokens: &ThemeTokens) -> AnyElement }`, etc. Shared helpers in `viz/mod.rs`: `pub struct VizPalette` (active, compare, write, sorted, dim, border colors from tokens), `pub fn dot_grid_canvas(tokens) -> Div` (surface_code bg + dot grid using GPUI background pattern or repeated tiny dots), `pub fn state_badge(label: &str) -> Div` (text label non-color cue), `pub fn var_chips(variables: &BTreeMap<String, Value>) -> Div`, `pub struct BarGeom { x, y, w, h, state }` pure layout `array_bars_layout(values: &[i64], width: f32, height: f32) -> Vec<BarGeom>` testable.
Array1D render: bars scaled from values (handle negatives by min baseline and labels), above each bar index label (12px) + value label, state derived: compare pair → dashed warn border + text badge `cmp`; active indices → accent border; markers (e.g. `l`, `r`, `i`, `j`) rendered as pointer chips under bar; sorted/active classes from `active`; aux array rendered as secondary smaller bars when present; zero-length array shows "empty array" text; non-color cues: each bar shows text state tag (`cmp`, `set`, `ok`, `l`) and dashed border for compare. Grid2D render: cells sized to fit width (clamped min 22px), value centered 12px mono, states visited (surface_2), active (accent), frontier (warn dashed), path (`ok` tag/accent fill), row/col indices, empty grid message; pure layout helper `grid_cell_rect`.
- [ ] **Step 1: Write failing tests**: `array_bar_layout_handles_negative_and_empty`; `array_bar_states_compare_dashed_and_sorted`; `grid_cell_rect_fits_bounds`; `render_trace_dispatches_correct_kind` (construct minimal trace and call render in GPUI test? avoid window; test `Trace::kind` dispatch via helper `active_viz_kind`).
- [ ] **Step 2: Run** `cargo test -p dsa-app viz`; expected: FAIL.
- [ ] **Step 3: Implement `viz/mod.rs`, `array_1d.rs`, `grid_2d.rs`**; temporary stubs in `render_trace` for other 4 variants compile with "visualizer pending" placeholder until Tasks 21–22 (or implement dispatch to modules added next; coordinate to keep compile green: create empty module files in Tasks 21–22 then wire; simplest add all 6 module files in this task with placeholder `render` returning label, then Tasks 21–22 replace bodies).
- [ ] **Step 4: Verify:** `cargo test -p dsa-app && cargo clippy -p dsa-app --all-targets -- -D warnings`; expected: PASS.
- [ ] **Step 5: Commit** `dsa-app: visualizer framework, Array1D and Grid2D`.

---

### Task 21: LinearNode & TreeHeapTrie Visualizers

**Files:**
- Modify: `crates/dsa-app/src/viz/linear_node.rs`, `crates/dsa-app/src/viz/tree_heap_trie.rs` (create placeholder stubs in Task 20)

**Interfaces:**
- Produces: `linear_node::render(step: &LinearNodeStep, tokens) -> AnyElement`; `tree_heap_trie::render(step: &TreeHeapTrieStep, tokens) -> AnyElement`; pure layout functions: `pub fn node_positions(count: usize, width: f32) -> Vec<(f32,f32)>` and `pub fn tree_layout(nodes: &[VisNode], root: Option<usize>, width: f32, height: f32) -> Vec<NodeRect>` with `NodeRect { index, x, y, w, h }` (binary heap/trie: compute depth per node from parent, x spread at depth using subtree leaf slots, cycle-safe).
LinearNode render: horizontal chain of rounded node boxes showing id/label and next pointer stub; arrows between consecutive nodes following `next` (including cycles drawn as curved/dashed return hint with `cycle` text badge); active node accent border + `active` label, visited nodes `ok` label; pointers map rendered as labeled chips under nodes (`prev`, `slow`, `fast`, etc.); `next=None` renders `null` terminator box; empty nodes message. TreeHeapTrie render: parent→children edges with edge labels (trie chars) drawn as line segments; node boxes/circles with label + optional value; active accent border + `active` text, highlighted warn dashed + `set`/`cmp` badge, compare warn; heap index/trie end marker text; empty message. No color-only states (text tags + border styles).
- [ ] **Step 1: Write failing tests**: `linear_node_positions_spaced_within_width`; `tree_layout_depth_and_sibling_order_no_overlap`; `tree_layout_handles_cycle_safely`; `linear_node_cycle_pointer_detected` (helper following next returns cycle bool).
- [ ] **Step 2: Run** `cargo test -p dsa-app viz`; expected: FAIL.
- [ ] **Step 3: Implement both renderers + layouts**.
- [ ] **Step 4: Verify:** `cargo test -p dsa-app && cargo clippy -p dsa-app --all-targets -- -D warnings`; expected: PASS.
- [ ] **Step 5: Commit** `dsa-app: LinearNode and TreeHeapTrie visualizers`.

---

### Task 22: Graph & RecursionTree Visualizers

**Files:**
- Modify: `crates/dsa-app/src/viz/graph.rs`, `crates/dsa-app/src/viz/recursion_tree.rs`

**Interfaces:**
- Produces: `graph::render(step: &GraphStep, tokens) -> AnyElement`; `recursion_tree::render(step: &RecursionTreeStep, tokens) -> AnyElement`; pure layout helpers: `pub fn graph_bounds(nodes: &[GraphNode]) -> (f32,f32)`; `pub fn frame_layout(frames: &[RecursionFrame], width: f32) -> Vec<(f32,f32,f32)>` (depth via parent chain cycle-safe, sibling x spacing); `pub fn edge_geometry(from: (f32,f32), to: (f32,f32), directed: bool) -> (f32,f32,f32,f32)`. Graph render: canvas dot-grid, edges drawn as lines (directed arrowheads) in dim; active edge highlighted accent/warn with `edge` badge; weight label on edge (12px); visited nodes `ok` text + accent border; frontier warn dashed; active node accent fill + `active`; distances map shown as chips; node labels inside circles; empty graph message. RecursionTree render: frames laid out by depth rows, edges parent→child, labels + args summary (truncated) + return value when Returned; frame state cues: Pending dim border, Active accent border + `active` badge, Returned success border + `done` + return value; call_stack as chips/underline; cycle-safe; empty message.
- [ ] **Step 1: Write failing tests**: `graph_bounds_nonempty_and_empty`; `frame_layout_depth_rows_and_cycle_safe`; `edge_geometry_directed_flag`; state derived helper tests (active/visited/frontier badges).
- [ ] **Step 2: Run** `cargo test -p dsa-app viz`; expected: FAIL.
- [ ] **Step 3: Implement both renderers + layouts**.
- [ ] **Step 4: Verify:** `cargo test -p dsa-app`; expected: PASS.
- [ ] **Step 5: Commit** `dsa-app: Graph and RecursionTree visualizers`.

---

### Task 23: DSA Sheet View

**Files:**
- Create: `crates/dsa-app/src/views/sheet.rs`

**Interfaces:**
- Consumes: `filter_sheet`, `SheetFilter`, `Storage::{sheet_statuses, set_sheet_solved, schedule_solve_twice, record_activity}`, `open::that`, `Difficulty`, `CivilDate`.
- Produces: `pub fn toggle_solved(storage: &Storage, problem: &SheetProblem, now: i64, today: CivilDate) -> anyhow::Result<()>` (if marking solved: `set_sheet_solved(true, now)`, `schedule_solve_twice(problem.id, now)`, `record_activity(today)`; if unsolving: `set_sheet_solved(false, now)`; does not re-schedule if active row exists); `pub fn platform_label(platform: Platform) -> &'static str`; `pub fn display_url(problem: &SheetProblem) -> &str` (primary free URL); render table header `DSA Sheet — 520 Problems`, subtext explaining free-first redirects, search input, difficulty pills All/Easy/Medium/Hard, tag chips (derived from filter or fixed top tags? implement clickable tag chip for each tag in selected volume/first 12 unique tags? Simpler: tag selectable via chips from unique tags list in filtered volume; add `tag` active chip with clear; when routed from Topics with `volume` set show active volume chip with clear), table with columns: checkbox (32×32 hit, visual 16×16 check box, role Checkbox pressed state), Problem (title + tags + description? show title and description tooltip? Show title + description snippet 12px muted), Difficulty pill with text (`Easy` success, `Medium` warn, `Hard` danger + text), Platform/status (primary platform label + `Premium → free` badge when `is_premium_redirect` + free link button with external-link icon; primary click opens browser via `open::that`), alternate links as small buttons if any. Checkbox toggling calls `toggle_solved`, updates row state + Hub immediately (state storage shared; refresh list). Filter updates via `filter_sheet`; shows `Showing X of 520`; empty state with `Clear filters` resetting query/difficulty/tag/volume. Rows scroll efficiently (GPUI vs list virtualization: use scrollable table with all 520 rows acceptable? Plan note use `uniform_list` if available; else scroll container). Ensure row height compact, 12px floor.
- [ ] **Step 1: Write failing tests**: `toggle_solved_schedules_solve_twice_once` (in-memory storage; second toggle does not duplicate active row); `filter_sheet_integration_volume_and_tag`; `premium_redirect_shows_free_primary`; `platform_labels`.
- [ ] **Step 2: Run** `cargo test -p dsa-app sheet`; expected: FAIL.
- [ ] **Step 3: Implement `views/sheet.rs`** and route.
- [ ] **Step 4: Verify:** `cargo test -p dsa-app && cargo clippy -p dsa-app --all-targets -- -D warnings`; expected: PASS.
- [ ] **Step 5: Commit** `dsa-app: searchable 520-problem DSA Sheet view`.

---

### Task 24: Mistake Log View

**Files:**
- Create: `crates/dsa-app/src/views/mistakes.rs`

**Interfaces:**
- Consumes: `Storage::{add_mistake, list_mistakes, resolve_mistake, delete_mistake}`, `MistakeTag`.
- Produces: `pub struct MistakeForm { pub topic_problem: String, pub problem_id: String, pub tag: MistakeTag, pub note: String }`; `pub fn validate_mistake_form(form: &MistakeForm) -> Result<(&str, Option<&str>, &str), &'static str>` (requires non-empty topic_problem and note; problem_id trimmed optional; returns errors "Add a topic or problem." / "Add a short note."); `pub fn filter_mistakes(mistakes: &[Mistake], tag: Option<MistakeTag>) -> Vec<&Mistake>`. Render inline form at top: Topic/Problem text input, Problem ID optional? Spec inline form fields Topic/Problem, Tag dropdown (Off-by-one / Overflow / Base case / Stability / Complexity labels via `MistakeTag::label`), Note input, `Save mistake` primary button with inline validation error; tag filter pills `All` + 5 tags with counts; chronological entries (created desc) showing topic/problem, tag pill, note, ISO date from `created_at` (UTC date via CivilDate::from_days(created_at.div_euclid(86400))), `Resolved` badge when resolved, `Resolve` button (persists now, hides/changes to Resolved) and `Delete` button. Empty state "No mistakes logged yet" / filter empty "No mistakes with this tag" + Clear. Persist via Storage; counts update topbar badge (unresolved count).
- [ ] **Step 1: Write failing tests**: `form_validation_requires_topic_and_note`; `filter_mistakes_by_tag_and_preserves_order`; `resolve_and_delete_roundtrip` (in-memory storage).
- [ ] **Step 2: Run** `cargo test -p dsa-app mistakes`; expected: FAIL.
- [ ] **Step 3: Implement `views/mistakes.rs`** and route.
- [ ] **Step 4: Verify:** `cargo test -p dsa-app && cargo clippy -p dsa-app --all-targets -- -D warnings`; expected: PASS.
- [ ] **Step 5: Commit** `dsa-app: Mistake Log view`.

---

### Task 25: App Integration, Shortcuts, Persistence & Smoke Mode

**Files:**
- Modify: `crates/dsa-app/src/main.rs`, `shell/sidebar.rs`, `shell/topbar.rs`, `shell/quick_ref.rs`, `views/*.rs`, `keymap.rs`; Modify `README.md` (run instructions + lavapipe note + updated status)

**Interfaces:**
- Consumes: all prior app modules.
- Produces: full keybinding dispatch wired in root view:
  - `ToggleQuickRef` (`secondary-/`), `ToggleSidebar` (`secondary-b`), route actions (`secondary-1..5` sets Route + persists `last_route`; opening Lesson loads active/last chapter), `CloseOverlay` (`escape`: closes quick ref if open else overlay sidebar if open else no-op).
  - Lesson-focused actions only when Lesson route active and no text input focused: Left/Right step, Space play/pause; SplitHandle-focused Left/Right/Shift+Left/Right/Home/End changes `split_ratio` and persists; Heatmap-focused arrows update `HeatmapFocus` with roving focus; `prefers-reduced-motion` equivalent: GPUI has no CSS media query; read env `RUSTYLEET_REDUCED_MOTION` or OS setting? Spec says `prefers-reduced-motion` disables movement/scale jumps while preserving crisp fill/border updates. Implement helper `pub fn reduced_motion() -> bool` checking env `RUSTYLEET_REDUCED_MOTION=1` (documented; no animation library used beyond trace playback; playback remains manual stepping/auto step without transform jumps). Ensure trace playback uses fill/border updates only.
  - Track switch updates sidebar, topics, lesson sections, hub denominators immediately; persist `track`.
  - Theme switch updates all tokens; persist `theme`.
  - Sidebar collapse persist; split ratio persist; route persist. On boot restore all prefs with defaults (`dark`, `complete`, false, 0.48, `hub`).
  - Use GPUI accessibility roles/labels on interactive controls (tabs, tabpanels, separators, checkboxes, progress bars, buttons, status live regions) and hide decorative icons (`aria_hidden` equivalent / no accessible name). Focus rings visible ≥3:1 control border.
  - Smoke mode `--smoke`: window opens, prints `smoke ok`, quits after ~300 ms; also `--check`? Keep `--smoke`.
- [ ] **Step 1: Write failing tests** (`main.rs`/state helpers): `restore_prefs_defaults_and_invalid_fallback`; `route_switching_persists_last_route`; `toggle_track_filters_everywhere` (curriculum + lesson sections); `reduced_motion_env_parser`; `split_ratio_persisted_roundtrip`.
- [ ] **Step 2: Run** `cargo test -p dsa-app`; expected: FAIL.
- [ ] **Step 3: Implement wiring, keybinding dispatch, and README updates** (document `cargo run -p dsa-app`, `DSA_CONTENT_DIR`, Mesa lavapipe (`mesa-vulkan-drivers`, `VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.x86_64.json`), execution boundary, CI notes).
- [ ] **Step 4: Verify:** `cargo test --workspace && cargo clippy --workspace --all-targets -- -D warnings`; expected: PASS. If display/lavapipe available, run `timeout 20s cargo run -p dsa-app -- --smoke`; expected: `smoke ok` and exit 0 (otherwise note environment lacks Vulkan/X11 and defer to CI smoke).
- [ ] **Step 5: Commit** `dsa-app: wire shortcuts, persistence, accessibility, smoke mode`.

---

### Task 26: Course Metadata, Topic Catalog & Topic SVG Art

**Files:**
- Create: `content/curriculum.json`, `content/topics.json`, `content/figures/topic-01.svg` … `content/figures/topic-12.svg`

**Interfaces:**
- Produces: `content/curriculum.json` = `{"volumes":[ {"number":0,"slug":"foundations","title":"Foundations","summary":"…","chapters":[{"slug":"foundations/big-o-constraints","title":"Big-O & Constraints","summary":"…","est_minutes":12,"advanced":false,"snippet_dir":"foundations/big-o-constraints"}, …]}, … ]}` with exactly these 19 volumes (no Vol 17) and 59 chapters in order:
  - Vol 0 `foundations`: `foundations/big-o-constraints`, `foundations/memory-cache`
  - Vol 1 `complexity`: `complexity/amortized-analysis`, `complexity/recurrences`
  - Vol 2 `math`: `math/bit-manipulation`, `math/number-theory`, `math/modular-arithmetic`
  - Vol 3 `arrays`: `arrays/array-basics`, `arrays/prefix-sum`, `arrays/difference-arrays`
  - Vol 4 `two-pointers`: `two-pointers/opposite-ends`, `two-pointers/fixed-window`, `two-pointers/variable-window`
  - Vol 5 `strings`: `strings/string-basics`, `strings/hash-maps-sets`, `strings/prefix-hashing`
  - Vol 6 `binary-search`: `binary-search/sorted-arrays`, `binary-search/search-on-answer`, `binary-search/rotated-arrays`
  - Vol 7 `sorting`: `sorting/recursion-basics`, `sorting/merge-sort`, `sorting/quick-sort`, `sorting/inversions-count` (advanced)
  - Vol 8 `linked-list`: `linked-list/singly-list`, `linked-list/reversal-patterns`, `linked-list/fast-slow-cycle`
  - Vol 9 `stacks`: `stacks/stack-basics`, `stacks/monotonic-stack`, `stacks/expression-parsing`
  - Vol 10 `queues`: `queues/queue-deque`, `queues/sliding-window-maximum`
  - Vol 11 `trees`: `trees/binary-tree-traversals`, `trees/dfs-patterns`, `trees/bfs-level-order`, `trees/bst-operations`
  - Vol 12 `heaps-tries`: `heaps-tries/heap-basics`, `heaps-tries/top-k-patterns`, `heaps-tries/prefix-trie`
  - Vol 13 `advanced-trees`: `advanced-trees/segment-tree` (advanced), `advanced-trees/fenwick-tree` (advanced)
  - Vol 14 `greedy`: `greedy/greedy-exchange`, `greedy/interval-scheduling`, `greedy/merge-intervals`
  - Vol 15 `graphs`: `graphs/graph-representations`, `graphs/bfs-dfs`, `graphs/topological-sort`, `graphs/union-find`, `graphs/dijkstra-mst`
  - Vol 16 `dp`: `dp/1d-dp`, `dp/grid-dp`, `dp/knapsack`, `dp/lis-lcs`, `dp/bitmask-dp` (advanced)
  - Vol 18 `backtracking`: `backtracking/subsets-combinations`, `backtracking/permutations`, `backtracking/grid-search`
  - Vol 19 `revision`: `revision/pattern-checklist`, `revision/complexity-tradeoffs`, `revision/mock-interview-drills`
  `content/topics.json` = `{"topics":[12 cards]}` with ids `t01`..`t12`, original titles/blurbs matching the locked mockup topic set (Big-O & Complexity→`foundations`; Arrays & Sliding Window→`arrays`; Hash Tables→`strings`; Sorting & Merge Sort→`sorting`; Binary Search→`binary-search`; Linked Lists→`linked-list`; Stacks & Queues→`stacks`; Trees & Heaps→`trees`; Graphs & Shortest Paths→`graphs`; Dynamic Programming→`dp`; Greedy & Intervals→`greedy`; Strings & Tries→`heaps-tries` with `advanced:true`), `art` = `figures/topic-01.svg` … `topic-12.svg`. SVG art: 12 original 220×96 `viewBox` line diagrams matching mockup topic art motifs. Do NOT use dark-only `#F4F1EC` strokes or CSS `var(...)`. Prefer `currentColor` strokes/fills and set `svg().text_color(tokens.ink)` in the Topics view if GPUI 0.3 supports it (verify during implementation); otherwise use explicit mid-tone colors whose contrast is balanced and legible on both `#101010` and `#FAF9F7` (e.g. rust `#BF2E1A`, gold `#E7A34B`/`#8F5405`, slate `#7D7D7D` pairs), verified in Task 18/26.
  - All summaries/blurbs original wording; `est_minutes` 8–25; chapter titles match slugs in title case; `snippet_dir == slug`.
- [ ] **Step 1: Write failing metadata test** in `crates/dsa-content/tests/metadata.rs`: `load_curriculum` succeeds on repo `ContentPaths::new(repo_root)`; 19 volumes, 59 chapters, none starts with `17/`, all chapter slugs under parent volume, advanced flags count 4 (`sorting/inversions-count`, `advanced-trees/segment-tree`, `advanced-trees/fenwick-tree`, `dp/bitmask-dp`), 12 topics, every `art` file exists under `content_dir`.
- [ ] **Step 2: Run** `cargo test -p dsa-content metadata`; expected: FAIL (missing files).
- [ ] **Step 3: Author metadata + 12 SVG figures**; visually verify SVGs are well-formed XML (`python3 -c` xml parse).
- [ ] **Step 4: Verify:** `cargo test -p dsa-content metadata`; expected: PASS.
- [ ] **Step 5: Commit** `content: curriculum metadata, topic catalog, topic SVG art`.

---

### Task 27: Golden Chapter Checkpoint (`sorting/merge-sort`) & `verify_chapter.sh`

**Files:**
- Create: `content/sorting/merge-sort.md`, `snippets/sorting/merge-sort/solution.cpp`, `solution.c`, `solution.py`, `Solution.java`, `tests.json`, `trace.json`, `emit_trace.py`, `scripts/verify_chapter.sh`

**Interfaces:**
- Produces: stdin/stdout contract for all snippets: first line `n`, second line `n` space-separated integers (absent when `n=0`), output one line of sorted integers separated by single spaces followed by newline (empty input set prints blank line). `tests.json` = `{"cases":[{ "name": String, "stdin": String, "expected_stdout": String }]}` with cases: empty (`"0\n"`→`"\n"`), single, already sorted, reverse sorted, duplicates (stability), negatives, 100-element deterministic pseudo-random. `trace.json`: `Array1DTrace` for `[38,27,43,3,9,82,10]` with merge-sort steps (split/compare/write/done), snapshots, narration, variables, `active/compare/markers/aux`, and 1-based `line_map` matching each source; `emit_trace.py` regenerates identical JSON (deterministic, no timestamps/random) and supports `--check trace.json` comparing bytes. Lesson follows full chain: Why, `:::visualizer kind=array_1d title="Merge Sort in motion"`, Brute Force, Bottleneck, Optimal, Code (4 langs, same algorithm), Dry Run, `:::proof`, `:::callout` common pitfalls (midpoint overflow, `<=` stability), `:::advanced` bottom-up/TimSort section, Practice (sheet tag references); frontmatter slug `sorting/merge-sort`, volume `sorting`, advanced false, est_minutes ~12. C++ includes `<iostream>/<vector>/<algorithm>` etc. no banned patterns; C uses midpoint guard; Java class `Solution`; Python typed.
- `scripts/verify_chapter.sh <vol>/<slug>` (bash strict mode):
  1. resolve repo root from script dir; `slug="$1"`; run `cargo run -q -p dsa-content --bin dsa-validate -- chapter "$slug"`.
  2. if `emit_trace.py` exists, `python3 emit_trace.py --check trace.json`.
  3. temp dir trap cleanup; python3 helper embedded (`python3 - "$tests" ...`) runs program per case with 2 s timeout, stdin, compares stdout exactly (normalize? exact bytes; strip only nothing — define expected includes newline), prints `PASS <lang> <case>`.
  4. C++: compile with every available of `g++`, `clang++` at `-std=c++20 -O2 -Wall -Wextra`; fail if neither exists; run all cases. Debug ASan/UBSan: compile `-std=c++20 -O1 -g -fsanitize=address,undefined -fno-omit-frame-pointer -Wall -Wextra` with same compiler(s), run all cases with `ASAN_OPTIONS=detect_leaks=0:abort_on_error=1 UBSAN_OPTIONS=halt_on_error=1`.
  5. C17: same matrix for `gcc`, `clang` with `-std=c17 -O2 -Wall -Wextra` + sanitizer pass `-std=c17 -O1 -g -fsanitize=address,undefined -fno-omit-frame-pointer -Wall -Wextra`.
  6. Python: `python3 -m py_compile solution.py`, run all cases with `python3 -I solution.py`.
  7. Java: `javac -encoding UTF-8 -d "$tmp/java" Solution.java`, run `java -cp "$tmp/java" Solution` all cases.
  8. Print `verify_chapter: PASS <slug>` only after all checks succeed; any failure exits nonzero with compiler/test output.
- [ ] **Step 1: Write failing tests/check**: script does not exist yet; write golden chapter files + script; test intent is script self-check. First write `trace.json` expected shape test via `dsa-validate` (will fail until files complete).
- [ ] **Step 2: Author clean-room lesson + 4 snippets + tests.json + emit_trace.py**; generate `trace.json` with `python3 emit_trace.py --write trace.json`? Define interface: `emit_trace.py` with no args prints JSON to stdout; `--check trace.json` compares; `--write trace.json` writes. Use `python3 emit_trace.py > trace.json`.
- [ ] **Step 3: Write `scripts/verify_chapter.sh` executable (`chmod +x`)** with embedded case runner and both compiler parity + sanitizer passes.
- [ ] **Step 4: Run gate:** `scripts/verify_chapter.sh sorting/merge-sort`; expected: `verify_chapter: PASS sorting/merge-sort` with all 4 languages × 7 cases, C/C++ sanitizer passes.
- [ ] **Step 5: Commit** `golden chapter: merge sort + verify_chapter.sh`.
- [ ] **Step 6: Human checkpoint:** STOP after Task 27 and report gate results; wait for human confirmation before dispatching Task 28. Fix any `gpui 0.3`, `trace.json`, or sanitizer quirk uncovered here before fan-out.

---

### Task 28: Author Vol 0–2 (Foundations, Complexity, Math & Bits — 7 chapters)

**Files:**
- Create: `content/{foundations,complexity,math}/<chapter>.md` and `snippets/{foundations,complexity,math}/<chapter>/{solution.cpp,solution.c,solution.py,Solution.java,tests.json,trace.json}` for the 7 slugs in Task 26 (`foundations/big-o-constraints`, `foundations/memory-cache`, `complexity/amortized-analysis`, `complexity/recurrences`, `math/bit-manipulation`, `math/number-theory`, `math/modular-arithmetic`).

**Interfaces:**
- Consumes: Task 26 slugs/frontmatter; Task 27 stdin/stdout test protocol and trace schema; Task 7 validator rules.
- Produces: 7 verified chapters. Trace kinds (must equal `:::visualizer kind=`): `foundations/big-o-constraints` `array_1d` (growth comparison snapshots), `foundations/memory-cache` `grid_2d` (row-major vs column-major walk), `complexity/amortized-analysis` `array_1d`, `complexity/recurrences` `recursion_tree`, `math/bit-manipulation` `array_1d` (bit passes/popcount via std::popcount/`<bit>`), `math/number-theory` `recursion_tree` (Euclid call tree), `math/modular-arithmetic` `recursion_tree` (fast exponentiation). Each test suite 5–8 cases including edge inputs; snippets must be genuinely algorithmic (no fake constant output — compute from stdin). Every lesson follows full authoring chain with `:::visualizer kind=<match trace>`, `:::proof`, `:::callout`, Practice section; at least one `:::advanced` section in `foundations/memory-cache` and `math/number-theory`. Clean-room original.
- [ ] **Step 1: Fan out per chapter (subagents allowed, one chapter each)** authoring lesson + 4 implementations + tests + trace emitter/trace; C++ uses `<bit>` where popcount/clz needed; Python typed; Java self-contained; C midpoint guard.
- [ ] **Step 2: Validate each via `scripts/verify_chapter.sh <slug>`** (7 invocations); expected: PASS each. Fix failures.
- [ ] **Step 3: Spot-check originality & chain:** grep each lesson for `:::visualizer`, `:::proof`, `:::callout`, `## Practice`; ensure no copied PDF/platform text.
- [ ] **Step 4: Commit** `content: volumes 0-2 foundations, complexity, math`.

---

### Task 29: Author Vol 3–5 (Arrays, Two Pointers/Windows, Strings & Hashing — 9 chapters)

**Files:**
- Create: lessons + snippet dirs for `arrays/array-basics`, `arrays/prefix-sum`, `arrays/difference-arrays`, `two-pointers/opposite-ends`, `two-pointers/fixed-window`, `two-pointers/variable-window`, `strings/string-basics`, `strings/hash-maps-sets`, `strings/prefix-hashing` (same per-chapter file set as Task 28).

**Interfaces:**
- Produces: 9 verified chapters. Trace kinds (must equal `:::visualizer kind=`): `array_1d` for all 9 chapters (prefix/difference arrays, pointers, windows, hash buckets, prefix-hash array snapshots). Include at least one `:::advanced` section in `two-pointers/variable-window` (at-most-K variant analysis). 5–8 tests each incl. empty/duplicates/boundaries.
- [ ] **Step 1: Fan out chapters** with clean-room chain and real algorithms.
- [ ] **Step 2: Run `scripts/verify_chapter.sh` on all 9 slugs**; expected: PASS each.
- [ ] **Step 3: Check chain directives/practice + grep C++ banned patterns** across new snippets.
- [ ] **Step 4: Commit** `content: volumes 3-5 arrays, windows, strings, hashing`.

---

### Task 30: Author Vol 6–7 (Binary Search, Sorting & Recursion — 6 remaining chapters)

**Files:**
- Create: lessons + snippet dirs for `binary-search/sorted-arrays`, `binary-search/search-on-answer`, `binary-search/rotated-arrays`, `sorting/recursion-basics`, `sorting/quick-sort`, `sorting/inversions-count` (advanced=true).

**Interfaces:**
- Produces: 6 verified chapters (`sorting/merge-sort` already done). Trace kinds: `array_1d` for the 3 binary-search chapters, `sorting/inversions-count`, and `sorting/quick-sort`; `recursion_tree` for `sorting/recursion-basics`. `sorting/inversions-count` counts inversions via merge-sort cross comparisons with `i64` result; include 100-element reversed input. `binary-search` chapters include duplicate/rotated/not-found and midpoint guard. Every lesson full chain; `sorting/inversions-count` is an advanced chapter and includes an `:::advanced` section.
- [ ] **Step 1: Fan out 6 chapters** (verify clean-room and full chain).
- [ ] **Step 2: Run `scripts/verify_chapter.sh` on all 6 slugs** (plus merge-sort regression); expected: PASS each.
- [ ] **Step 3: Commit** `content: volumes 6-7 binary search, sorting, recursion`.

---

### Task 31: Author Vol 8–10 (Linked Lists, Stacks, Queues — 8 chapters)

**Files:**
- Create: lessons + snippet dirs for `linked-list/singly-list`, `linked-list/reversal-patterns`, `linked-list/fast-slow-cycle`, `stacks/stack-basics`, `stacks/monotonic-stack`, `stacks/expression-parsing`, `queues/queue-deque`, `queues/sliding-window-maximum`.

**Interfaces:**
- Produces: 8 verified chapters. Trace kinds: `linear_node` for the 3 linked-list chapters (node snapshots, pointers `prev`/`slow`/`fast`), `array_1d` for the 5 stack/queue chapters. Tests cover empty/single/cycle/monotonic duplicates. `:::advanced` sections in `linked-list/reversal-patterns` (k-group reversal) and `queues/sliding-window-maximum` (amortized deque analysis). Practice section.
- [ ] **Step 1: Fan out 8 chapters** with full chain; Linked List chapters emulate nodes with index-based arrays in C17 and std::vector/unique_ptr nodes in C++ (keep portable, leak-free under ASan; Java/Python own nodes); tests printed from stdin to stdout.
- [ ] **Step 2: Run `scripts/verify_chapter.sh` on all 8 slugs**; expected: PASS each.
- [ ] **Step 3: Commit** `content: volumes 8-10 linked lists, stacks, queues`.

---

### Task 32: Author Vol 11–13 (Trees/BST, Heaps/Tries, ADV Segment/Fenwick — 9 chapters)

**Files:**
- Create: lessons + snippet dirs for `trees/binary-tree-traversals`, `trees/dfs-patterns`, `trees/bfs-level-order`, `trees/bst-operations`, `heaps-tries/heap-basics`, `heaps-tries/top-k-patterns`, `heaps-tries/prefix-trie`, `advanced-trees/segment-tree` (advanced), `advanced-trees/fenwick-tree` (advanced).

**Interfaces:**
- Produces: 9 verified chapters. Trace kinds: `tree_heap_trie` for the 7 tree/BST/heap/trie chapters and `advanced-trees/segment-tree` (parent/children snapshots, root index, active/highlight); `array_1d` for `advanced-trees/fenwick-tree` (tree array updates). Input protocols encode tree/heap/trie operations in stdin and print results; tests cover empty tree, skewed tree, duplicates in BST, heap push/pop sequences, trie prefix queries, segment range sum/min queries, Fenwick range queries with `i64` sums. Full chain; `:::advanced` section in `trees/bst-operations` (balanced trees note) and both advanced chapters.
- [ ] **Step 1: Fan out 9 chapters** with full chain (parallel subagents allowed).
- [ ] **Step 2: Run `scripts/verify_chapter.sh` on all 9 slugs**; expected: PASS each.
- [ ] **Step 3: Commit** `content: volumes 11-13 trees, heaps, tries, advanced trees`.

---

### Task 33: Author Vol 14–15 (Greedy/Intervals, Graphs — 8 chapters)

**Files:**
- Create: lessons + snippet dirs for `greedy/greedy-exchange`, `greedy/interval-scheduling`, `greedy/merge-intervals`, `graphs/graph-representations`, `graphs/bfs-dfs`, `graphs/topological-sort`, `graphs/union-find`, `graphs/dijkstra-mst`.

**Interfaces:**
- Produces: 8 verified chapters. Traces: `array_1d` for greedy/interval chapters (interval array/sorted order), `graph` for all 5 graph chapters (nodes x/y coordinates, directed/weighted edges, visited/frontier/active, distances). Graph stdin encodings: node count, edge count, edges, source; outputs deterministic shortest paths/topo order/MST cost; tests include disconnected graphs, cycles (topo detection prints `cycle`), negative? Dijkstra non-negative weights only documented, multi-edge, singleton graph. `:::advanced` section in `graphs/union-find` (path compression + union by rank analysis) and `graphs/dijkstra-mst` (lazy heap vs indexed). Full chain + Practice.
- [ ] **Step 1: Fan out 8 chapters**.
- [ ] **Step 2: Run `scripts/verify_chapter.sh` on all 8 slugs**; expected: PASS each.
- [ ] **Step 3: Commit** `content: volumes 14-15 greedy, intervals, graphs`.

---

### Task 34: Author Vol 16 (Dynamic Programming — 5 chapters)

**Files:**
- Create: lessons + snippet dirs for `dp/1d-dp`, `dp/grid-dp`, `dp/knapsack`, `dp/lis-lcs`, `dp/bitmask-dp` (advanced).

**Interfaces:**
- Produces: 5 verified chapters. Trace kinds: `array_1d` for `dp/1d-dp`, `dp/knapsack`, `dp/bitmask-dp`; `grid_2d` for `dp/grid-dp`, `dp/lis-lcs`. Tests include zero states, unreachable states, large-ish values with `i64`, duplicate values; bitmask DP deterministic small n ≤ 8. Every lesson has brute force → bottleneck → optimal transition table + proof/callout; include an `:::advanced` space-optimization section in `dp/knapsack`. Full chain.
- [ ] **Step 1: Fan out 5 chapters**.
- [ ] **Step 2: Run `scripts/verify_chapter.sh` on all 5 slugs**; expected: PASS each.
- [ ] **Step 3: Commit** `content: volume 16 dynamic programming`.

---

### Task 35: Author Vol 18–19 (Backtracking, Interview Revision — 6 chapters)

**Files:**
- Create: lessons + snippet dirs for `backtracking/subsets-combinations`, `backtracking/permutations`, `backtracking/grid-search`, `revision/pattern-checklist`, `revision/complexity-tradeoffs`, `revision/mock-interview-drills`.

**Interfaces:**
- Produces: 6 verified chapters. Trace kinds: `recursion_tree` for `backtracking/subsets-combinations` and `backtracking/permutations`; `grid_2d` for `backtracking/grid-search`; `array_1d` for `revision/pattern-checklist` and `revision/mock-interview-drills`; `recursion_tree` for `revision/complexity-tradeoffs`. Backtracking outputs deterministic sorted ordering (lexicographic for subsets/permutations with sorted input; grid search prints path coordinates or `no path`). Revision chapters still code real reference snippets demonstrating pattern selection (e.g., binary search boundary, monotonic stack, BFS grid, DP transition) and full chain. Tests 5–8 cases each. `:::advanced` section in `revision/mock-interview-drills` (follow-up constraints).
- [ ] **Step 1: Fan out 6 chapters**.
- [ ] **Step 2: Run `scripts/verify_chapter.sh` on all 6 slugs**; expected: PASS each.
- [ ] **Step 3: Commit** `content: volumes 18-19 backtracking, revision`.

---

### Task 36: 520-Problem DSA Sheet & `scripts/verify_sheet.py`

**Files:**
- Create: `sheet/problems.json`, `scripts/verify_sheet.py`

**Interfaces:**
- Consumes: `dsa_core::sheet` schema (`SheetProblem`, `Difficulty`, `Platform`, `PlatformLink`) and all 59 chapter slugs from Task 26.
- Produces: `sheet/problems.json` bare JSON array of exactly 520 `SheetProblem` objects. Target mix ~130 Easy / ~260 Medium / ~130 Hard; `id` 1..=520 unique; kebab-case unique `slug`; original titles/descriptions (1–2 original sentences each, never copied from platforms) and 2–4 kebab-case tags; `related_chapter` one of the 59 slugs; free-first primary links: `LeetCode` (free) → `GeeksforGeeks` → `Code360` (host `naukri.com/code360` or `codingninjas.com/code360`) → `NeetCode`; all URLs HTTPS unique across primary + alternate links, host matching platform enum. Every LeetCode-Premium-only problem has `is_premium_redirect: true`, `primary_link.platform != LeetCode`, `primary_link.is_free == true` pointing to a live-verified free Code360/NeetCode/GeeksforGeeks page, and may include the LeetCode URL (with `is_free: false`) in `alternate_links`. All `primary_link.is_free == true`.
- `scripts/verify_sheet.py`: standard library only; CLI flags `--file <path>` (default `sheet/problems.json`), `--offline` (skip network), `--strict-gated` (optional: treat gated as failure). Loads `content/curriculum.json` for chapter slugs; validates: count 520, unique ids/slugs/titles/URLs, schema fields, Difficulty enum strings, chapters valid, host/platform match, https, free-fallback rules (mirrors `dsa_core::sheet::validate_sheet`); default runs online URL check concurrently (`concurrent.futures.ThreadPoolExecutor`, 16 workers) using urllib GET with browser UA, 15 s timeout, follow redirects, 2 attempts. Status policy: final `200` = OK; final `404`/`410`, DNS failures, connection errors, 5xx, 3xx loops/dead redirects = HARD FAIL; HTTP `403`/`429` or anti-bot/Cloudflare challenge responses = `GATED` warning (reported distinctly with URL + status, not counted as dead, and not a hard failure unless `--strict-gated`). Subagents verify gated LeetCode URLs via normal browser/GET checks (never bypass CAPTCHAs or bot checks) and replace only genuinely dead or Premium-locked links. Exit nonzero if any hard failure or schema error; print summary `PASS 520 ... (N gated)`. 
- Authoring execution: spawn parallel subagents partitioned by topic (~40–60 problems per batch, e.g., 10 batches covering arrays/strings/hashing, two pointers/sliding window, binary search/sorting, linked lists/stacks/queues, trees/heaps/tries, graphs, DP, greedy/intervals, backtracking/revision, math/bits/foundations); each subagent verifies every URL live with HTTP GET (not just HEAD) and records Premium routing; merge batches into one sorted array; run schema + online verification.
- [ ] **Step 1: Write `scripts/verify_sheet.py` first** with self-tests? It can validate itself via `--offline` on fixture? Add `--file <path>` option to test against temp fixture; unit test not required but run on temporary small JSON manually. Implement and test error output on a tiny fixture.
- [ ] **Step 2: Spawn parallel subagents** by topic (minimum 10, ~40–60 problems each) using `subagent` with exact schema + URL verification instructions; merge results preserving unique IDs 1..=520 assigned in final order (subagents can return list without IDs; parent assigns IDs, or allocate ID ranges per batch to avoid collisions: allocate 1–55, 56–110, etc.). Each batch must be schema-valid and URLs live; verify with script on merged file.
- [ ] **Step 3: Run `python3 scripts/verify_sheet.py`** (online); expected: `PASS ... 520 problems` with zero hard failures; gated 403/429 URLs are listed distinctly and verified manually/by subagent without bypassing anti-bot checks. Replace genuinely dead or Premium-locked links only; rerun.
- [ ] **Step 4: Run `cargo test --workspace`** (sheet not loaded in tests unless fixture; app loads on boot — ensure 520 count passes through `load_sheet_validated` via a temp/real test? Add test in dsa-content tests/metadata.rs `repo_sheet_validates` calling `load_sheet_validated` on repo paths; expected PASS).
- [ ] **Step 5: Commit** `sheet: 520-problem DSA Sheet with verified free-first links`.

---

### Task 37: CI Matrix, Packaging Config & Final Verification Gate

**Files:**
- Create: `.github/workflows/ci.yml`, `scripts/package_macos.sh`; Modify: `crates/dsa-app/Cargo.toml` (`[package.metadata.bundle]` for macOS with `name = "RustyLeet"`, `identifier = "dev.rustyleet.app"`, `resources = ["../../content", "../../snippets", "../../sheet", "../../assets", "../../icons"]`, omit `icon` unless an ICNS is generated; do NOT point `icon` at `.svg`); Create: `wix/main.wxs` minimal WiX config for windows packaging (binary `dsa-app.exe` → installed as `RustyLeet.exe` + bundled data dirs `content`, `snippets`, `sheet`, `assets`, `icons` next to exe); Modify: `README.md` only if Task 25 missed final status.

**Interfaces:**
- Produces CI workflows:
  - `ubuntu` job (`ubuntu-latest`): checkout; install Rust 1.101.0 (`dtolnay/rust-toolchain@master` toolchain `1.101.0` with clippy/rustfmt); apt install `g++ gcc clang python3 default-jdk mesa-vulkan-drivers xvfb libxkbcommon-x11-dev libxkbcommon-dev libxcb1-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxcb-randr0-dev libfontconfig1-dev libwayland-dev libvulkan1 libvulkan-dev libx11-xcb-dev pkg-config`; cache cargo; `cargo fmt --check` (if fmt clean; format code); `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace`; loop every chapter slug from `content/curriculum.json` (python/path) running `scripts/verify_chapter.sh "$slug"` (both GCC and Clang are installed so script exercises parity); `python3 scripts/verify_sheet.py`; build app binary then headless smoke with lavapipe: `cargo build -p dsa-app` then `xvfb-run -a -s "-screen 0 1280x800x24" timeout 30s cargo run -p dsa-app -- --smoke` with `VK_ICD_FILENAMES` pointing at Mesa lavapipe ICD (discover via `ls /usr/share/vulkan/icd.d/*lvp*.json` and export; fallback `LIBGL_ALWAYS_SOFTWARE=1`).
  - `macos` job matrix `aarch64-apple-darwin`, `x86_64-apple-darwin` on `macos-latest`: install Rust 1.101.0 + target, `cargo build --release -p dsa-app --target ${{ matrix.target }}`, `cargo test --workspace`, install `cargo-bundle`; `scripts/package_macos.sh` builds the `.app` via `cargo bundle --release --format osx` (works with bundled resources), optionally generates `AppIcon.icns` from the logo when `rsvg-convert`+`sips`+`iconutil` are available and copies it into `Contents/Resources/` (otherwise omits icon cleanly), then builds `dist/RustyLeet.dmg` with `hdiutil create -volname RustyLeet -srcfolder <app> -ov -format UDZO`. CI asserts `.dmg` exists, mounts it, and verifies `RustyLeet.app/Contents/Resources/` (or bundle root per cargo-bundle layout) contains `content/curriculum.json`, `snippets/`, `sheet/problems.json`, `assets/`, `icons/svg/` before detaching.
  - `windows` job (`windows-latest`): install Rust 1.101.0, Python 3.12, JDK 17+, `cargo install cargo-wix`, `cargo test --workspace`, run `python3 scripts/verify_sheet.py --offline`? (online check can run too; keep online on ubuntu only to avoid duplicate external traffic; spec says validate full file; run offline schema + online ubuntu), run chapter verification for all chapters? C++/C on windows via MSVC? `gcc`/`g++` not available by default on windows-latest; verify config: script's compiler requirement would fail on Windows. Spec says Windows job builds binary + verifies `.msi`; not necessarily verify_chapter. So windows job: `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo build --release -p dsa-app`, `cargo wix --nocapture`, assert `.msi` exists. For chapter verify skip on Windows or install MSYS2? Keep scope: Ubuntu does chapter verification; Windows packaging job builds/tests/msi.
  - Ensure `verify_chapter.sh` on Linux finds g++/gcc and clang++/clang; debug sanitizer flags compile with clang too.
- [ ] **Step 1: Write CI workflow + packaging metadata/WiX** (`wix/main.wxs` with stable GUIDs, install dir `RustyLeet`, data folders recursive).
- [ ] **Step 2: Run full local verification:**
  - `cargo fmt --all` then `cargo fmt --all -- --check`
  - `cargo test --workspace`
  - `cargo clippy --workspace --all-targets -- -D warnings`
  - every chapter: `python3 -c` extract slugs from `content/curriculum.json` and loop `scripts/verify_chapter.sh "$slug"`; expected all PASS.
  - `python3 scripts/verify_sheet.py`; expected PASS 520 + all URLs.
  - If Xvfb/lavapipe present locally: headless smoke; else document CI-only smoke.
- [ ] **Step 3: Fix all reported warnings/failures and rerun the exact commands above** until clean.
- [ ] **Step 4: Commit** `ci: cross-platform matrix, packaging config, final verification`.

---

## Self-Review (completed before handoff)

- **Spec coverage:** Workspace & pinned deps (T1); core models/track/sheet/trace (T2–4); content paths/parser/loaders/validator (T5–7); runner probe/process/4 languages/sanitizer/errors (T8–10); SQLite migrations/progress/sheet/solve-twice/mistakes/prefs/heatmap (T11–13); theme/state/keymap/shell/Hub heatmap/Topics/Lesson/6 visualizers/Sheet/Mistakes/Quick-Ref/shortcuts/persistence/smoke (T14–25); curriculum 19 volumes 59 chapters no Vol 17, topics + SVG art (T26); golden merge-sort + verify script (T27); remaining 58 chapters across 8 volume tasks (T28–35); 520 sheet with parallel subagents + online verifier (T36); CI ubuntu/macos/windows + packaging + final gate (T37). v1 non-goals explicitly excluded.
- **Type consistency:** `ContentPaths`, `Curriculum/Track/Chapter/TopicCard`, `SheetProblem/Platform/Difficulty`, `Trace/TraceKind/LineMap/StepMeta`, `MarkdownError/LessonDoc/Block`, `Language/RunRequest/RunResult/RunnerError/Toolchain`, `Storage/*`, `CivilDate/HeatmapMonthwise`, `ThemeTokens/Route/SplitRatio/SheetFilter`, `HeatmapFocus`, `LessonSession/RunState`, `Viz` render signatures are used consistently across tasks. `apply_split_key` and `SplitKey` are defined with state tests in Task 14 and consumed in Task 19.
- **Review Focus tests:** all five failure classes have owning tests (T5, T9–10, T7+T27, T13+T17, T2/T3/T6/T11/T19/T36) and are embedded in those tasks' test steps.
- **No open placeholders:** every chapter slug, volume, schema, interface, command, and verification gate is pinned; chapter prose/code bodies are authored by the implementer per the locked authoring chain and validated by the scripts.
