//! Sheet JSON loading and validation against the curriculum.

use std::path::Path;

use anyhow::{Context, Result, anyhow};
use dsa_core::sheet::{SheetProblem, validate_sheet};

/// Parse `sheet/problems.json` (a bare JSON array).
pub fn load_sheet(path: &Path) -> Result<Vec<SheetProblem>> {
    let source = std::fs::read_to_string(path)
        .with_context(|| format!("failed to read sheet {}", path.display()))?;
    serde_json::from_str(&source)
        .with_context(|| format!("failed to parse sheet {}", path.display()))
}

/// Load a sheet and run all core sheet validations, collecting every failure.
pub fn load_and_validate_sheet(
    path: &Path,
    valid_chapters: &[String],
    expected_count: usize,
) -> Result<Vec<SheetProblem>> {
    let problems = load_sheet(path)?;
    validate_sheet(&problems, valid_chapters, expected_count).map_err(|errors| {
        anyhow!(
            "sheet validation failed for {}:\n{}",
            path.display(),
            errors
                .iter()
                .map(|err| format!("  - {err}"))
                .collect::<Vec<_>>()
                .join("\n")
        )
    })?;
    Ok(problems)
}
