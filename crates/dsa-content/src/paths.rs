//! Content root resolution for bundled and repo development layouts.

use std::env;
use std::path::{Component, Path, PathBuf};

use anyhow::{Result, bail};

/// Resolved locations of on-disk lesson content and related assets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContentPaths {
    data_root: PathBuf,
    content_dir: PathBuf,
}

impl ContentPaths {
    pub fn new(data_root: PathBuf) -> Self {
        let content_dir = data_root.join("content");
        Self {
            data_root,
            content_dir,
        }
    }

    pub fn from_parts(data_root: PathBuf, content_dir: PathBuf) -> Self {
        Self {
            data_root,
            content_dir,
        }
    }

    pub fn data_root(&self) -> &Path {
        &self.data_root
    }

    pub fn content_dir(&self) -> &Path {
        &self.content_dir
    }

    pub fn snippets_dir(&self) -> PathBuf {
        self.data_root.join("snippets")
    }

    pub fn sheet_path(&self) -> PathBuf {
        self.data_root.join("sheet").join("problems.json")
    }

    pub fn assets_dir(&self) -> PathBuf {
        self.data_root.join("assets")
    }

    pub fn icons_dir(&self) -> PathBuf {
        self.data_root.join("icons")
    }

    pub fn lesson_path(&self, chapter_slug: &str) -> PathBuf {
        self.content_dir.join(format!("{chapter_slug}.md"))
    }

    pub fn snippet_dir(&self, chapter_slug: &str) -> PathBuf {
        self.snippets_dir().join(chapter_slug)
    }
}

fn has_curriculum(data_root: &Path) -> bool {
    data_root.join("content").join("curriculum.json").is_file()
}

fn clean_path(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if matches!(out.components().next_back(), Some(Component::Normal(_))) {
                    out.pop();
                } else if !matches!(
                    out.components().next_back(),
                    Some(Component::RootDir | Component::Prefix(_))
                ) {
                    out.push("..");
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

fn is_blank(path: &Path) -> bool {
    path.as_os_str().is_empty() || path.to_str().is_some_and(|s| s.trim().is_empty())
}

fn resolve_override(raw: &Path, cwd: Option<&Path>) -> Result<ContentPaths> {
    if is_blank(raw) {
        bail!(
            "DSA_CONTENT_DIR is set but blank; point it at the RustyLeet data root \
             (containing content/curriculum.json) or content directory (containing curriculum.json)"
        );
    }
    let candidate = if raw.is_relative() {
        let base = cwd
            .map(Path::to_path_buf)
            .or_else(|| env::current_dir().ok())
            .unwrap_or_default();
        clean_path(&base.join(raw))
    } else {
        clean_path(raw)
    };
    if has_curriculum(&candidate) {
        return Ok(ContentPaths::new(candidate));
    }
    if candidate.join("curriculum.json").is_file() {
        let data_root = candidate
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| candidate.clone());
        return Ok(ContentPaths::from_parts(data_root, candidate));
    }
    bail!(
        "DSA_CONTENT_DIR does not point at a RustyLeet data root or content directory. \
         Checked {} (data root) and {} (content directory).",
        candidate.join("content").join("curriculum.json").display(),
        candidate.join("curriculum.json").display()
    );
}

pub fn resolve() -> Result<ContentPaths> {
    let env_override = env::var_os("DSA_CONTENT_DIR").map(PathBuf::from);
    let exe = env::current_exe().ok();
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let cwd = env::current_dir().ok();
    resolve_with(
        env_override.as_deref(),
        exe.as_deref(),
        Some(manifest_dir),
        cwd.as_deref(),
    )
}

pub fn resolve_with(
    env_override: Option<&Path>,
    exe: Option<&Path>,
    manifest_dir: Option<&Path>,
    cwd: Option<&Path>,
) -> Result<ContentPaths> {
    if let Some(raw) = env_override {
        return resolve_override(raw, cwd);
    }

    let mut attempted: Vec<PathBuf> = Vec::new();

    if let Some(exe) = exe
        && let Some(parent) = exe.parent()
    {
        let candidates = [
            parent.to_path_buf(),
            parent.join("..").join("Resources"),
            parent.join("..").join("Resources").join("app"),
            parent.join(".."),
        ];
        for candidate in candidates {
            let root = clean_path(&candidate);
            if has_curriculum(&root) {
                return Ok(ContentPaths::new(root));
            }
            attempted.push(root);
        }
    }

    for base in [manifest_dir, cwd].into_iter().flatten() {
        for ancestor in base.ancestors() {
            let root = clean_path(ancestor);
            if has_curriculum(&root) {
                return Ok(ContentPaths::new(root));
            }
            attempted.push(root);
        }
    }

    let list = attempted
        .iter()
        .map(|path| format!("  - {}", path.display()))
        .collect::<Vec<_>>()
        .join("\n");
    bail!(
        "could not locate the RustyLeet content data root. Set DSA_CONTENT_DIR to the data root \
         (containing content/curriculum.json) or content directory (containing curriculum.json). \
         Attempted roots:\n{list}"
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::Path;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_ID: AtomicU64 = AtomicU64::new(0);

    struct TempDir {
        path: PathBuf,
    }

    impl TempDir {
        fn new(tag: &str) -> Self {
            let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir()
                .join(format!("rustyleet-paths-{tag}-{}-{id}", std::process::id()));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).unwrap();
            Self { path }
        }

        fn path(&self) -> &Path {
            &self.path
        }

        fn write_curriculum(&self) -> PathBuf {
            let content = self.path.join("content");
            fs::create_dir_all(&content).unwrap();
            fs::write(content.join("curriculum.json"), "{}").unwrap();
            content
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    #[test]
    fn accessors_follow_layout() {
        let root = PathBuf::from("/data/rustyleet");
        let paths = ContentPaths::new(root.clone());
        assert_eq!(paths.data_root(), root.as_path());
        assert_eq!(paths.content_dir(), root.join("content").as_path());
        assert_eq!(paths.snippets_dir(), root.join("snippets"));
        assert_eq!(paths.sheet_path(), root.join("sheet").join("problems.json"));
        assert_eq!(paths.assets_dir(), root.join("assets"));
        assert_eq!(paths.icons_dir(), root.join("icons"));
        assert_eq!(
            paths.lesson_path("sorting/merge-sort"),
            root.join("content").join("sorting/merge-sort.md")
        );
        assert_eq!(
            paths.snippet_dir("sorting/merge-sort"),
            root.join("snippets").join("sorting/merge-sort")
        );

        let custom = ContentPaths::from_parts(root.clone(), PathBuf::from("/elsewhere/content"));
        assert_eq!(custom.data_root(), root.as_path());
        assert_eq!(custom.content_dir(), Path::new("/elsewhere/content"));
    }

    #[test]
    fn override_as_data_root() {
        let dir = TempDir::new("data-root");
        dir.write_curriculum();
        let paths = resolve_with(Some(dir.path()), None, None, None).unwrap();
        assert_eq!(paths.data_root(), dir.path());
        assert_eq!(paths.content_dir(), dir.path().join("content"));
    }

    #[test]
    fn override_as_content_dir() {
        let dir = TempDir::new("content-dir");
        let content = dir.write_curriculum();
        let paths = resolve_with(Some(&content), None, None, None).unwrap();
        assert_eq!(paths.data_root(), dir.path());
        assert_eq!(paths.content_dir(), content);
    }

    #[test]
    fn blank_override_errors_and_names_env() {
        let dir = TempDir::new("blank");
        dir.write_curriculum();
        let exe = dir.path().join("bin").join("rustyleet");
        let err = resolve_with(
            Some(Path::new("")),
            Some(&exe),
            Some(dir.path()),
            Some(dir.path()),
        )
        .unwrap_err()
        .to_string();
        assert!(err.contains("DSA_CONTENT_DIR"), "unexpected error: {err}");
    }

    #[test]
    fn missing_override_errors_and_names_env() {
        let dir = TempDir::new("missing-override");
        let missing = dir.path().join("does-not-exist");
        let err = resolve_with(Some(&missing), None, None, None)
            .unwrap_err()
            .to_string();
        assert!(err.contains("DSA_CONTENT_DIR"), "unexpected error: {err}");
        assert!(err.contains("does-not-exist"), "unexpected error: {err}");
    }

    #[test]
    fn relative_override_resolves_against_cwd() {
        let dir = TempDir::new("relative");
        dir.write_curriculum();
        let paths = resolve_with(Some(Path::new("content")), None, None, Some(dir.path())).unwrap();
        assert_eq!(paths.data_root(), dir.path());
        assert_eq!(paths.content_dir(), dir.path().join("content"));
    }

    #[test]
    fn exe_relative_parent_layout_beats_unrelated_cwd() {
        let root = TempDir::new("exe-parent");
        root.write_curriculum();
        let unrelated = TempDir::new("unrelated-cwd");
        let exe = root.path().join("bin").join("rustyleet");
        fs::create_dir_all(exe.parent().unwrap()).unwrap();
        let paths = resolve_with(
            None,
            Some(&exe),
            Some(unrelated.path()),
            Some(unrelated.path()),
        )
        .unwrap();
        assert_eq!(paths.data_root(), root.path());
    }

    #[test]
    fn exe_in_same_dir_as_content_resolves() {
        let root = TempDir::new("exe-same");
        root.write_curriculum();
        let exe = root.path().join("rustyleet");
        let paths = resolve_with(None, Some(&exe), None, None).unwrap();
        assert_eq!(paths.data_root(), root.path());
    }

    #[test]
    fn exe_macos_resources_layout_resolves() {
        let root = TempDir::new("macos-resources");
        let resources = root
            .path()
            .join("RustyLeet.app")
            .join("Contents")
            .join("Resources");
        fs::create_dir_all(resources.join("content")).unwrap();
        fs::write(resources.join("content").join("curriculum.json"), "{}").unwrap();
        let exe = root
            .path()
            .join("RustyLeet.app")
            .join("Contents")
            .join("MacOS")
            .join("rustyleet");
        let paths = resolve_with(
            None,
            Some(&exe),
            Some(exe.parent().unwrap()),
            Some(exe.parent().unwrap()),
        )
        .unwrap();
        assert_eq!(paths.data_root(), resources);
    }

    #[test]
    fn exe_macos_resources_app_layout_resolves() {
        let root = TempDir::new("macos-resources-app");
        let app = root
            .path()
            .join("RustyLeet.app")
            .join("Contents")
            .join("Resources")
            .join("app");
        fs::create_dir_all(app.join("content")).unwrap();
        fs::write(app.join("content").join("curriculum.json"), "{}").unwrap();
        let exe = root
            .path()
            .join("RustyLeet.app")
            .join("Contents")
            .join("MacOS")
            .join("rustyleet");
        let paths = resolve_with(None, Some(&exe), None, None).unwrap();
        assert_eq!(paths.data_root(), app);
    }

    #[test]
    fn manifest_ancestor_fallback_resolves() {
        let root = TempDir::new("manifest");
        root.write_curriculum();
        let unrelated = TempDir::new("unrelated-manifest-cwd");
        let manifest = root.path().join("crates").join("dsa-content");
        fs::create_dir_all(&manifest).unwrap();
        let exe = unrelated.path().join("bin").join("rustyleet");
        let paths =
            resolve_with(None, Some(&exe), Some(&manifest), Some(unrelated.path())).unwrap();
        assert_eq!(paths.data_root(), root.path());
    }

    #[test]
    fn cwd_ancestor_fallback_resolves() {
        let root = TempDir::new("cwd");
        root.write_curriculum();
        let unrelated = TempDir::new("unrelated-cwd-fallback");
        let cwd = root.path().join("a").join("b");
        fs::create_dir_all(&cwd).unwrap();
        let exe = unrelated.path().join("bin").join("rustyleet");
        let paths = resolve_with(None, Some(&exe), Some(unrelated.path()), Some(&cwd)).unwrap();
        assert_eq!(paths.data_root(), root.path());
    }

    #[test]
    fn missing_everything_lists_attempted_roots() {
        let exe_dir = TempDir::new("missing-exe");
        let manifest = TempDir::new("missing-manifest");
        let cwd = TempDir::new("missing-cwd");
        let exe = exe_dir.path().join("bin").join("rustyleet");
        let err = resolve_with(None, Some(&exe), Some(manifest.path()), Some(cwd.path()))
            .unwrap_err()
            .to_string();
        assert!(err.contains("DSA_CONTENT_DIR"), "unexpected error: {err}");
        let exe_dir_str = exe.parent().unwrap().display().to_string();
        let manifest_str = manifest.path().display().to_string();
        let cwd_str = cwd.path().display().to_string();
        assert!(err.contains(&exe_dir_str), "missing exe root in: {err}");
        assert!(
            err.contains(&manifest_str),
            "missing manifest root in: {err}"
        );
        assert!(err.contains(&cwd_str), "missing cwd root in: {err}");
    }
}
