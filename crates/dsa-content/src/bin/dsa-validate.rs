//! CLI validator for curriculum, chapters, and the DSA sheet.

use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Result, anyhow, bail};
use dsa_content::sheet_loader::load_and_validate_sheet;
use dsa_content::{ContentPaths, load_curriculum, validate_chapter};

const USAGE: &str = "Usage:
  dsa-validate chapter <slug> [--data-root <path>]
  dsa-validate curriculum [--data-root <path>]
  dsa-validate sheet <problems.json> [--expected <n>]
  dsa-validate --help";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("{USAGE}");
        return ExitCode::from(1);
    }
    if args[0] == "--help" || args[0] == "-h" {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    match run(&args) {
        Ok(message) => {
            println!("PASS {message}");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("FAIL: {err}");
            ExitCode::from(1)
        }
    }
}

fn parse_single_positional_and_data_root(
    args: &[String],
    missing_message: &str,
) -> Result<(String, Option<PathBuf>)> {
    let mut positional = None;
    let mut data_root = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--data-root" => {
                i += 1;
                let value = args
                    .get(i)
                    .ok_or_else(|| anyhow!("--data-root requires a path"))?;
                data_root = Some(PathBuf::from(value));
            }
            other if other.starts_with('-') => bail!("unknown option '{other}'"),
            other => {
                if positional.replace(other.to_string()).is_some() {
                    bail!("unexpected argument '{other}'");
                }
            }
        }
        i += 1;
    }
    let positional = positional.ok_or_else(|| anyhow!("{missing_message}"))?;
    Ok((positional, data_root))
}

fn resolve_paths(data_root: Option<PathBuf>) -> Result<ContentPaths> {
    match data_root {
        Some(root) => Ok(ContentPaths::new(root)),
        None => dsa_content::paths::resolve(),
    }
}

fn run(args: &[String]) -> Result<String> {
    match args[0].as_str() {
        "chapter" => {
            let (slug, data_root) =
                parse_single_positional_and_data_root(&args[1..], "missing chapter slug")?;
            let paths = resolve_paths(data_root)?;
            let report = validate_chapter(&paths, &slug)?;
            Ok(format!(
                "chapter {slug}: {} checks passed",
                report.checks.len()
            ))
        }
        "curriculum" => {
            let rest = &args[1..];
            let mut data_root = None;
            let mut i = 0;
            while i < rest.len() {
                match rest[i].as_str() {
                    "--data-root" => {
                        i += 1;
                        let value = rest
                            .get(i)
                            .ok_or_else(|| anyhow!("--data-root requires a path"))?;
                        data_root = Some(PathBuf::from(value));
                    }
                    other => bail!("unexpected argument '{other}'"),
                }
                i += 1;
            }
            let paths = resolve_paths(data_root)?;
            let curriculum = load_curriculum(&paths)?;
            let chapters: usize = curriculum.volumes.iter().map(|v| v.chapters.len()).sum();
            Ok(format!(
                "curriculum: {} volumes, {chapters} chapters, {} topics",
                curriculum.volumes.len(),
                curriculum.topics.len()
            ))
        }
        "sheet" => {
            let rest = &args[1..];
            let mut sheet_path = None;
            let mut expected = 520usize;
            let mut i = 0;
            while i < rest.len() {
                match rest[i].as_str() {
                    "--expected" => {
                        i += 1;
                        let value = rest
                            .get(i)
                            .ok_or_else(|| anyhow!("--expected requires a number"))?;
                        expected = value
                            .parse::<usize>()
                            .map_err(|_| anyhow!("invalid --expected value '{value}'"))?;
                    }
                    other if other.starts_with('-') => bail!("unknown option '{other}'"),
                    other => {
                        if sheet_path.replace(PathBuf::from(other)).is_some() {
                            bail!("unexpected argument '{other}'");
                        }
                    }
                }
                i += 1;
            }
            let sheet_path = sheet_path.ok_or_else(|| anyhow!("missing problems.json path"))?;
            let paths = dsa_content::paths::resolve()?;
            let curriculum = load_curriculum(&paths)?;
            let chapters: Vec<String> = curriculum
                .volumes
                .iter()
                .flat_map(|vol| vol.chapters.iter().map(|ch| ch.slug.clone()))
                .collect();
            let problems = load_and_validate_sheet(&sheet_path, &chapters, expected)?;
            Ok(format!("sheet: {} problems validated", problems.len()))
        }
        other => bail!("unknown command '{other}'\n{USAGE}"),
    }
}
