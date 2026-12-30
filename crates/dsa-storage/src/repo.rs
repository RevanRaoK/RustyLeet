//! Storage repository queries over the migrated SQLite schema.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use anyhow::{Context, Result, anyhow};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};

use crate::date::CivilDate;
use crate::migrations;

pub struct Storage {
    conn: Connection,
}

pub struct LessonProgress {
    pub chapter_slug: String,
    pub scroll_pct: f32,
    pub completed_at: Option<i64>,
    pub last_section_id: Option<String>,
}

pub struct SheetStatus {
    pub problem_id: u32,
    pub solved: bool,
    pub solved_at: Option<i64>,
    pub attempts: u32,
}

pub struct SolveTwiceItem {
    pub id: i64,
    pub problem_id: u32,
    pub interval_days: u32,
    pub due_at: i64,
    pub completed_at: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MistakeTag {
    OffByOne,
    Overflow,
    BaseCase,
    Stability,
    Complexity,
}

impl MistakeTag {
    pub const ALL: [MistakeTag; 5] = [
        MistakeTag::OffByOne,
        MistakeTag::Overflow,
        MistakeTag::BaseCase,
        MistakeTag::Stability,
        MistakeTag::Complexity,
    ];

    pub fn label(self) -> &'static str {
        match self {
            MistakeTag::OffByOne => "Off-by-one",
            MistakeTag::Overflow => "Overflow",
            MistakeTag::BaseCase => "Base case",
            MistakeTag::Stability => "Stability",
            MistakeTag::Complexity => "Complexity",
        }
    }

    fn storage_key(self) -> &'static str {
        match self {
            MistakeTag::OffByOne => "off-by-one",
            MistakeTag::Overflow => "overflow",
            MistakeTag::BaseCase => "base-case",
            MistakeTag::Stability => "stability",
            MistakeTag::Complexity => "complexity",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|tag| tag.storage_key() == s)
    }
}

pub struct Mistake {
    pub id: i64,
    pub chapter_slug: Option<String>,
    pub problem_id: Option<String>,
    pub tag: MistakeTag,
    pub note: String,
    pub created_at: i64,
    pub resolved_at: Option<i64>,
}

impl Storage {
    pub fn open(path: &Path) -> Result<Self> {
        Ok(Self {
            conn: migrations::open(path)?,
        })
    }

    pub fn open_in_memory() -> Result<Self> {
        Ok(Self {
            conn: migrations::open_in_memory()?,
        })
    }

    pub fn save_progress(
        &self,
        chapter_slug: &str,
        scroll_pct: f32,
        last_section_id: Option<&str>,
    ) -> Result<()> {
        let pct = if scroll_pct.is_nan() {
            0.0
        } else {
            scroll_pct.clamp(0.0, 100.0)
        };
        self.conn
            .execute(
                "INSERT INTO lesson_progress(chapter_slug, scroll_pct, last_section_id)
                 VALUES (?1, ?2, ?3)
                 ON CONFLICT(chapter_slug) DO UPDATE SET
                    scroll_pct = excluded.scroll_pct,
                    last_section_id = excluded.last_section_id",
                params![chapter_slug, pct, last_section_id],
            )
            .with_context(|| format!("saving progress for {chapter_slug}"))?;
        Ok(())
    }

    pub fn complete_chapter(&self, chapter_slug: &str, now: i64) -> Result<()> {
        self.conn
            .execute(
                "INSERT INTO lesson_progress(chapter_slug, scroll_pct, completed_at)
                 VALUES (?1, 0, ?2)
                 ON CONFLICT(chapter_slug) DO UPDATE SET
                    completed_at = COALESCE(lesson_progress.completed_at, excluded.completed_at)",
                params![chapter_slug, now],
            )
            .with_context(|| format!("completing chapter {chapter_slug}"))?;
        Ok(())
    }

    pub fn progress(&self, chapter_slug: &str) -> Result<Option<LessonProgress>> {
        self.conn
            .query_row(
                "SELECT chapter_slug, scroll_pct, completed_at, last_section_id
                 FROM lesson_progress WHERE chapter_slug = ?1",
                [chapter_slug],
                |r| {
                    Ok(LessonProgress {
                        chapter_slug: r.get(0)?,
                        scroll_pct: r.get::<_, f64>(1)? as f32,
                        completed_at: r.get(2)?,
                        last_section_id: r.get(3)?,
                    })
                },
            )
            .optional()
            .with_context(|| format!("reading progress for {chapter_slug}"))
    }

    pub fn all_progress(&self) -> Result<Vec<LessonProgress>> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT chapter_slug, scroll_pct, completed_at, last_section_id
                 FROM lesson_progress ORDER BY chapter_slug",
            )
            .context("preparing all_progress query")?;
        let rows = stmt
            .query_map([], |r| {
                Ok(LessonProgress {
                    chapter_slug: r.get(0)?,
                    scroll_pct: r.get::<_, f64>(1)? as f32,
                    completed_at: r.get(2)?,
                    last_section_id: r.get(3)?,
                })
            })
            .context("querying all_progress")?;
        rows.collect::<rusqlite::Result<Vec<_>>>()
            .context("reading all_progress rows")
    }

    pub fn set_sheet_solved(&self, problem_id: u32, solved: bool, now: i64) -> Result<()> {
        if solved {
            self.conn
                .execute(
                    "INSERT INTO sheet_status(problem_id, solved, solved_at, attempts)
                     VALUES (?1, 1, ?2, 1)
                     ON CONFLICT(problem_id) DO UPDATE SET
                        solved = 1,
                        solved_at = excluded.solved_at,
                        attempts = sheet_status.attempts + 1",
                    params![problem_id, now],
                )
                .with_context(|| format!("marking problem {problem_id} solved"))?;
        } else {
            self.conn
                .execute(
                    "INSERT INTO sheet_status(problem_id, solved, solved_at, attempts)
                     VALUES (?1, 0, NULL, 0)
                     ON CONFLICT(problem_id) DO UPDATE SET
                        solved = 0,
                        solved_at = NULL",
                    [problem_id],
                )
                .with_context(|| format!("marking problem {problem_id} unsolved"))?;
        }
        Ok(())
    }

    pub fn sheet_statuses(&self) -> Result<HashMap<u32, SheetStatus>> {
        let mut stmt = self
            .conn
            .prepare("SELECT problem_id, solved, solved_at, attempts FROM sheet_status")
            .context("preparing sheet_statuses query")?;
        let rows = stmt
            .query_map([], |r| {
                let problem_id: i64 = r.get(0)?;
                let solved: i64 = r.get(1)?;
                let attempts: i64 = r.get(3)?;
                Ok(SheetStatus {
                    problem_id: u32::try_from(problem_id).map_err(|_| {
                        rusqlite::Error::IntegralValueOutOfRange(0, problem_id)
                    })?,
                    solved: solved != 0,
                    solved_at: r.get(2)?,
                    attempts: u32::try_from(attempts).map_err(|_| {
                        rusqlite::Error::IntegralValueOutOfRange(3, attempts)
                    })?,
                })
            })
            .context("querying sheet_statuses")?;
        let mut map = HashMap::new();
        for row in rows {
            let status = row.context("reading sheet_status row")?;
            map.insert(status.problem_id, status);
        }
        Ok(map)
    }

    pub fn solved_count(&self) -> Result<u32> {
        let count: i64 = self
            .conn
            .query_row(
                "SELECT COUNT(*) FROM sheet_status WHERE solved = 1",
                [],
                |r| r.get(0),
            )
            .context("counting solved problems")?;
        Ok(count.max(0) as u32)
    }

    pub fn schedule_solve_twice(&self, problem_id: u32, now: i64) -> Result<i64> {
        let tx = self
            .conn
            .unchecked_transaction()
            .context("starting schedule_solve_twice transaction")?;
        let existing: Option<i64> = tx
            .query_row(
                "SELECT id FROM solve_twice_queue
                 WHERE problem_id = ?1 AND completed_at IS NULL
                 ORDER BY id LIMIT 1",
                [problem_id],
                |r| r.get(0),
            )
            .optional()
            .context("checking active solve-twice rows")?;
        if let Some(id) = existing {
            return Ok(id);
        }
        tx.execute(
            "INSERT INTO solve_twice_queue(problem_id, interval_days, due_at, completed_at)
             VALUES (?1, 3, ?2, NULL)",
            params![problem_id, now + 3 * 86_400],
        )
        .with_context(|| format!("scheduling solve-twice for problem {problem_id}"))?;
        let id = tx.last_insert_rowid();
        tx.commit().context("committing schedule_solve_twice")?;
        Ok(id)
    }

    pub fn complete_solve_twice(&self, id: i64, now: i64) -> Result<()> {
        let tx = self
            .conn
            .unchecked_transaction()
            .context("starting complete_solve_twice transaction")?;
        let row: Option<(i64, i64, Option<i64>)> = tx
            .query_row(
                "SELECT problem_id, interval_days, completed_at
                 FROM solve_twice_queue WHERE id = ?1",
                [id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()
            .with_context(|| format!("looking up solve-twice item {id}"))?;
        let Some((problem_id, interval_days, completed_at)) = row else {
            return Err(anyhow!("solve-twice item {id} not found"));
        };
        if completed_at.is_some() {
            return Ok(());
        }
        match interval_days {
            3 => {
                tx.execute(
                    "UPDATE solve_twice_queue SET completed_at = ?1 WHERE id = ?2",
                    params![now, id],
                )
                .with_context(|| format!("completing solve-twice item {id}"))?;
                let has_14: bool = tx
                    .query_row(
                        "SELECT EXISTS(
                            SELECT 1 FROM solve_twice_queue
                            WHERE problem_id = ?1 AND interval_days = 14
                              AND completed_at IS NULL
                        )",
                        [problem_id],
                        |r| r.get(0),
                    )
                    .context("checking for active 14-day solve-twice row")?;
                if !has_14 {
                    tx.execute(
                        "INSERT INTO solve_twice_queue(problem_id, interval_days, due_at, completed_at)
                         VALUES (?1, 14, ?2, NULL)",
                        params![problem_id, now + 14 * 86_400],
                    )
                    .with_context(|| {
                        format!("scheduling 14-day solve-twice for problem {problem_id}")
                    })?;
                }
            }
            14 => {
                tx.execute(
                    "UPDATE solve_twice_queue SET completed_at = ?1 WHERE id = ?2",
                    params![now, id],
                )
                .with_context(|| format!("completing solve-twice item {id}"))?;
            }
            other => {
                return Err(anyhow!(
                    "invalid solve-twice interval {other} on item {id}"
                ));
            }
        }
        tx.commit().context("committing complete_solve_twice")?;
        Ok(())
    }

    fn query_solve_twice(&self, sql: &str, now: Option<i64>) -> Result<Vec<SolveTwiceItem>> {
        let map_row = |r: &rusqlite::Row<'_>| -> rusqlite::Result<SolveTwiceItem> {
            let problem_id: i64 = r.get(1)?;
            let interval_days: i64 = r.get(2)?;
            Ok(SolveTwiceItem {
                id: r.get(0)?,
                problem_id: u32::try_from(problem_id)
                    .map_err(|_| rusqlite::Error::IntegralValueOutOfRange(1, problem_id))?,
                interval_days: u32::try_from(interval_days)
                    .map_err(|_| rusqlite::Error::IntegralValueOutOfRange(2, interval_days))?,
                due_at: r.get(3)?,
                completed_at: r.get(4)?,
            })
        };
        let mut stmt = self
            .conn
            .prepare(sql)
            .context("preparing solve-twice query")?;
        let rows = match now {
            Some(now) => stmt
                .query_map([now], map_row)
                .context("querying due solve-twice items")?,
            None => stmt
                .query_map([], map_row)
                .context("querying active solve-twice items")?,
        };
        rows.collect::<rusqlite::Result<Vec<_>>>()
            .context("reading solve-twice rows")
    }

    pub fn active_solve_twice(&self) -> Result<Vec<SolveTwiceItem>> {
        self.query_solve_twice(
            "SELECT id, problem_id, interval_days, due_at, completed_at
             FROM solve_twice_queue
             WHERE completed_at IS NULL
             ORDER BY due_at, id",
            None,
        )
    }

    pub fn due_solve_twice(&self, now: i64) -> Result<Vec<SolveTwiceItem>> {
        self.query_solve_twice(
            "SELECT id, problem_id, interval_days, due_at, completed_at
             FROM solve_twice_queue
             WHERE completed_at IS NULL AND due_at <= ?1
             ORDER BY due_at, id",
            Some(now),
        )
    }

    pub fn add_mistake(
        &self,
        chapter_slug: Option<&str>,
        problem_id: Option<&str>,
        tag: MistakeTag,
        note: &str,
        now: i64,
    ) -> Result<i64> {
        self.conn
            .execute(
                "INSERT INTO mistake_log(chapter_slug, problem_id, tag, note, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![chapter_slug, problem_id, tag.storage_key(), note, now],
            )
            .context("adding mistake")?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn list_mistakes(&self) -> Result<Vec<Mistake>> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, chapter_slug, problem_id, tag, note, created_at, resolved_at
                 FROM mistake_log
                 ORDER BY created_at DESC, id DESC",
            )
            .context("preparing list_mistakes query")?;
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, Option<String>>(1)?,
                    r.get::<_, Option<String>>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, i64>(5)?,
                    r.get::<_, Option<i64>>(6)?,
                ))
            })
            .context("querying mistakes")?
            .collect::<rusqlite::Result<Vec<_>>>()
            .context("reading mistake rows")?;
        rows.into_iter()
            .map(
                |(id, chapter_slug, problem_id, tag, note, created_at, resolved_at)| {
                    let tag = MistakeTag::parse(&tag)
                        .ok_or_else(|| anyhow!("unknown mistake tag '{tag}' for mistake {id}"))?;
                    Ok(Mistake {
                        id,
                        chapter_slug,
                        problem_id,
                        tag,
                        note,
                        created_at,
                        resolved_at,
                    })
                },
            )
            .collect()
    }

    pub fn resolve_mistake(&self, id: i64, now: i64) -> Result<()> {
        self.conn
            .execute(
                "UPDATE mistake_log SET resolved_at = COALESCE(resolved_at, ?1) WHERE id = ?2",
                params![now, id],
            )
            .with_context(|| format!("resolving mistake {id}"))?;
        Ok(())
    }

    pub fn delete_mistake(&self, id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM mistake_log WHERE id = ?1", [id])
            .with_context(|| format!("deleting mistake {id}"))?;
        Ok(())
    }

    pub fn get_pref(&self, key: &str) -> Result<Option<String>> {
        self.conn
            .query_row("SELECT value FROM prefs WHERE key = ?1", [key], |r| {
                r.get(0)
            })
            .optional()
            .with_context(|| format!("reading pref {key}"))
    }

    pub fn set_pref(&self, key: &str, value: &str) -> Result<()> {
        self.conn
            .execute(
                "INSERT INTO prefs(key, value) VALUES (?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                params![key, value],
            )
            .with_context(|| format!("writing pref {key}"))?;
        Ok(())
    }

    pub fn record_activity(&self, date: CivilDate) -> Result<u32> {
        if CivilDate::new(date.year, date.month, date.day).is_none() {
            return Err(anyhow!(
                "invalid activity date {}-{:02}-{:02}",
                date.year,
                date.month,
                date.day
            ));
        }
        let iso = date.to_iso();
        let count: i64 = self
            .conn
            .query_row(
                "INSERT INTO activity_log(date_iso, count) VALUES (?1, 1)
                 ON CONFLICT(date_iso) DO UPDATE SET count = activity_log.count + 1
                 RETURNING count",
                [&iso],
                |r| r.get(0),
            )
            .with_context(|| format!("recording activity for {iso}"))?;
        Ok(count.max(0) as u32)
    }

    pub fn activity_in_year(&self, year: i32) -> Result<BTreeMap<CivilDate, u32>> {
        let mut stmt = self
            .conn
            .prepare("SELECT date_iso, count FROM activity_log")
            .context("preparing activity_in_year query")?;
        let rows = stmt
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))
            .context("querying activity_log")?
            .collect::<rusqlite::Result<Vec<_>>>()
            .context("reading activity_log rows")?;
        let mut map = BTreeMap::new();
        for (iso, count) in rows {
            if let Some(date) = CivilDate::parse_iso(&iso)
                && date.year == year
            {
                map.insert(date, count.max(0) as u32);
            }
        }
        Ok(map)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::date::CivilDate;

    #[test]
    fn progress_upsert_preserves_completion() {
        let s = Storage::open_in_memory().unwrap();
        assert!(s.progress("arrays/two-sum").unwrap().is_none());

        s.save_progress("arrays/two-sum", 25.0, Some("intro"))
            .unwrap();
        let p = s.progress("arrays/two-sum").unwrap().unwrap();
        assert_eq!(p.chapter_slug, "arrays/two-sum");
        assert_eq!(p.scroll_pct, 25.0);
        assert_eq!(p.completed_at, None);
        assert_eq!(p.last_section_id.as_deref(), Some("intro"));

        s.save_progress("arrays/two-sum", 150.0, Some("optimal"))
            .unwrap();
        assert_eq!(s.progress("arrays/two-sum").unwrap().unwrap().scroll_pct, 100.0);
        s.save_progress("arrays/two-sum", -10.0, None).unwrap();
        let p = s.progress("arrays/two-sum").unwrap().unwrap();
        assert_eq!(p.scroll_pct, 0.0);
        assert_eq!(p.last_section_id, None);

        s.complete_chapter("arrays/two-sum", 1_000).unwrap();
        assert_eq!(
            s.progress("arrays/two-sum").unwrap().unwrap().completed_at,
            Some(1_000)
        );
        // Second completion preserves the first timestamp.
        s.complete_chapter("arrays/two-sum", 2_000).unwrap();
        assert_eq!(
            s.progress("arrays/two-sum").unwrap().unwrap().completed_at,
            Some(1_000)
        );
        // Saving progress after completion does not clear completed_at.
        s.save_progress("arrays/two-sum", 50.0, Some("outro"))
            .unwrap();
        let p = s.progress("arrays/two-sum").unwrap().unwrap();
        assert_eq!(p.scroll_pct, 50.0);
        assert_eq!(p.last_section_id.as_deref(), Some("outro"));
        assert_eq!(p.completed_at, Some(1_000));

        // Completing an unknown chapter creates the row.
        s.complete_chapter("sorting/merge-sort", 3_000).unwrap();
        let p = s.progress("sorting/merge-sort").unwrap().unwrap();
        assert_eq!(p.completed_at, Some(3_000));
        assert_eq!(s.all_progress().unwrap().len(), 2);
    }

    #[test]
    fn sheet_toggle_attempts_semantics() {
        let s = Storage::open_in_memory().unwrap();
        assert_eq!(s.solved_count().unwrap(), 0);
        assert!(s.sheet_statuses().unwrap().is_empty());

        s.set_sheet_solved(10, false, 100).unwrap();
        let st = s.sheet_statuses().unwrap().remove(&10).unwrap();
        assert!(!st.solved);
        assert_eq!(st.solved_at, None);
        assert_eq!(st.attempts, 0);

        s.set_sheet_solved(10, true, 100).unwrap();
        let st = s.sheet_statuses().unwrap().remove(&10).unwrap();
        assert!(st.solved);
        assert_eq!(st.solved_at, Some(100));
        assert_eq!(st.attempts, 1);

        s.set_sheet_solved(10, true, 200).unwrap();
        let st = s.sheet_statuses().unwrap().remove(&10).unwrap();
        assert!(st.solved);
        assert_eq!(st.solved_at, Some(200));
        assert_eq!(st.attempts, 2);
        assert_eq!(s.solved_count().unwrap(), 1);

        s.set_sheet_solved(10, false, 300).unwrap();
        let st = s.sheet_statuses().unwrap().remove(&10).unwrap();
        assert!(!st.solved);
        assert_eq!(st.solved_at, None);
        assert_eq!(st.attempts, 2);
        assert_eq!(s.solved_count().unwrap(), 0);

        s.set_sheet_solved(10, true, 400).unwrap();
        s.set_sheet_solved(20, true, 500).unwrap();
        assert_eq!(s.solved_count().unwrap(), 2);
        let all = s.sheet_statuses().unwrap();
        assert_eq!(all.len(), 2);
        assert_eq!(all.get(&10).unwrap().attempts, 3);
        assert_eq!(all.get(&10).unwrap().solved_at, Some(400));
    }

    #[test]
    fn solve_twice_lifecycle() {
        let s = Storage::open_in_memory().unwrap();
        let day = 86_400i64;

        let id3 = s.schedule_solve_twice(7, 1_000).unwrap();
        let active = s.active_solve_twice().unwrap();
        assert_eq!(active.len(), 1);
        let item = &active[0];
        assert_eq!(item.id, id3);
        assert_eq!(item.problem_id, 7);
        assert_eq!(item.interval_days, 3);
        assert_eq!(item.due_at, 1_000 + 3 * day);
        assert_eq!(item.completed_at, None);

        // Scheduling while an incomplete row exists returns that same id.
        assert_eq!(s.schedule_solve_twice(7, 2_000).unwrap(), id3);
        assert_eq!(s.active_solve_twice().unwrap().len(), 1);

        assert!(s.due_solve_twice(1_000 + 3 * day - 1).unwrap().is_empty());
        assert_eq!(
            s.due_solve_twice(1_000 + 3 * day).unwrap()[0].id,
            id3
        );

        // Completing the 3-day item closes it and schedules a 14-day item.
        s.complete_solve_twice(id3, 5_000).unwrap();
        let active = s.active_solve_twice().unwrap();
        assert_eq!(active.len(), 1);
        let id14 = active[0].id;
        assert_ne!(id14, id3);
        assert_eq!(active[0].problem_id, 7);
        assert_eq!(active[0].interval_days, 14);
        assert_eq!(active[0].due_at, 5_000 + 14 * day);
        assert_eq!(active[0].completed_at, None);

        // Completing an already-completed row is an idempotent no-op (no duplicate 14d row).
        s.complete_solve_twice(id3, 6_000).unwrap();
        let active = s.active_solve_twice().unwrap();
        assert_eq!(active.len(), 1);
        assert_eq!(active[0].id, id14);

        assert!(s.due_solve_twice(5_000 + 14 * day - 1).unwrap().is_empty());
        assert_eq!(
            s.due_solve_twice(5_000 + 14 * day).unwrap()[0].id,
            id14
        );

        // Completing the 14-day item closes it permanently.
        s.complete_solve_twice(id14, 9_000).unwrap();
        assert!(s.active_solve_twice().unwrap().is_empty());
        assert!(s.due_solve_twice(i64::MAX / 2).unwrap().is_empty());
        // Idempotent close.
        s.complete_solve_twice(id14, 9_500).unwrap();
        assert!(s.active_solve_twice().unwrap().is_empty());

        // Missing id errors.
        assert!(s.complete_solve_twice(99_999, 1).is_err());

        // Other problems and due_at ordering.
        let id_b = s.schedule_solve_twice(8, 50_000).unwrap();
        let id_c = s.schedule_solve_twice(9, 100_000).unwrap();
        let ids: Vec<i64> = s
            .active_solve_twice()
            .unwrap()
            .into_iter()
            .map(|i| i.id)
            .collect();
        assert_eq!(ids, vec![id_b, id_c]);
    }

    #[test]
    fn mistakes_crud_resolve_and_tag_roundtrip() {
        assert_eq!(MistakeTag::ALL.len(), 5);
        assert_eq!(
            MistakeTag::ALL.map(MistakeTag::label),
            [
                "Off-by-one",
                "Overflow",
                "Base case",
                "Stability",
                "Complexity",
            ]
        );
        for tag in MistakeTag::ALL {
            assert_eq!(MistakeTag::parse(tag.storage_key()), Some(tag));
            // Display labels are not storage keys.
            assert_eq!(MistakeTag::parse(tag.label()), None);
            let json = serde_json::to_string(&tag).unwrap();
            assert_eq!(json, format!("\"{}\"", tag.storage_key()));
            let back: MistakeTag = serde_json::from_str(&json).unwrap();
            assert_eq!(back, tag);
        }
        assert_eq!(MistakeTag::parse("off-by-one"), Some(MistakeTag::OffByOne));
        assert_eq!(MistakeTag::parse("base-case"), Some(MistakeTag::BaseCase));
        assert_eq!(MistakeTag::parse("nope"), None);

        let s = Storage::open_in_memory().unwrap();
        let id1 = s
            .add_mistake(Some("ch/one"), Some("p1"), MistakeTag::OffByOne, "edge", 100)
            .unwrap();
        let id2 = s
            .add_mistake(None, None, MistakeTag::BaseCase, "empty", 100)
            .unwrap();
        let id3 = s
            .add_mistake(Some("ch/two"), None, MistakeTag::Overflow, "big", 200)
            .unwrap();

        // created_at DESC, then id DESC for ties.
        let list = s.list_mistakes().unwrap();
        assert_eq!(list.len(), 3);
        assert_eq!(
            list.iter().map(|m| m.id).collect::<Vec<_>>(),
            vec![id3, id2, id1]
        );
        assert_eq!(list[2].chapter_slug.as_deref(), Some("ch/one"));
        assert_eq!(list[2].problem_id.as_deref(), Some("p1"));
        assert_eq!(list[2].tag, MistakeTag::OffByOne);
        assert_eq!(list[2].note, "edge");
        assert_eq!(list[2].created_at, 100);
        assert_eq!(list[2].resolved_at, None);
        // Stored tag remains the kebab-case storage key.
        let stored_tag: String = s
            .conn
            .query_row("SELECT tag FROM mistake_log WHERE id = ?1", [id1], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(stored_tag, "off-by-one");

        s.resolve_mistake(id1, 500).unwrap();
        s.resolve_mistake(id1, 900).unwrap();
        s.resolve_mistake(id2, 700).unwrap();
        let list = s.list_mistakes().unwrap();
        let m1 = list.iter().find(|m| m.id == id1).unwrap();
        assert_eq!(m1.resolved_at, Some(500));
        let m2 = list.iter().find(|m| m.id == id2).unwrap();
        assert_eq!(m2.resolved_at, Some(700));

        s.delete_mistake(id3).unwrap();
        let list = s.list_mistakes().unwrap();
        assert_eq!(list.len(), 2);
        assert!(list.iter().all(|m| m.id != id3));

        // Unknown stored tag surfaces an error.
        s.conn
            .execute(
                "INSERT INTO mistake_log(chapter_slug, problem_id, tag, note, created_at) \
                 VALUES (NULL, NULL, 'bogus', 'x', 1)",
                [],
            )
            .unwrap();
        assert!(s.list_mistakes().is_err());
    }

    #[test]
    fn prefs_roundtrip_and_overwrite() {
        let s = Storage::open_in_memory().unwrap();
        assert_eq!(s.get_pref("theme").unwrap(), None);
        s.set_pref("theme", "dark").unwrap();
        assert_eq!(s.get_pref("theme").unwrap().as_deref(), Some("dark"));
        s.set_pref("theme", "light").unwrap();
        assert_eq!(s.get_pref("theme").unwrap().as_deref(), Some("light"));
        s.set_pref("some_unknown_key", "value").unwrap();
        assert_eq!(
            s.get_pref("some_unknown_key").unwrap().as_deref(),
            Some("value")
        );
    }

    #[test]
    fn activity_increments_and_year_filter() {
        let s = Storage::open_in_memory().unwrap();
        let d1 = CivilDate::new(2026, 12, 30).unwrap();
        let d2 = CivilDate::new(2026, 1, 1).unwrap();
        let d3 = CivilDate::new(2025, 12, 31).unwrap();

        assert_eq!(s.record_activity(d1).unwrap(), 1);
        assert_eq!(s.record_activity(d1).unwrap(), 2);
        assert_eq!(s.record_activity(d2).unwrap(), 1);
        assert_eq!(s.record_activity(d3).unwrap(), 1);

        let y2026 = s.activity_in_year(2026).unwrap();
        assert_eq!(y2026.len(), 2);
        assert_eq!(y2026.get(&d1), Some(&2));
        assert_eq!(y2026.get(&d2), Some(&1));

        let y2025 = s.activity_in_year(2025).unwrap();
        assert_eq!(y2025.len(), 1);
        assert_eq!(y2025.get(&d3), Some(&1));
        assert!(s.activity_in_year(2024).unwrap().is_empty());

        // Invalid CivilDate is rejected.
        let bad = CivilDate {
            year: 2026,
            month: 2,
            day: 30,
        };
        assert!(s.record_activity(bad).is_err());

        // Malformed rows in the table are ignored, not fatal.
        s.conn
            .execute(
                "INSERT INTO activity_log(date_iso, count) VALUES ('not-a-date', 5)",
                [],
            )
            .unwrap();
        s.conn
            .execute(
                "INSERT INTO activity_log(date_iso, count) VALUES ('2026-02-30', 5)",
                [],
            )
            .unwrap();
        let y2026 = s.activity_in_year(2026).unwrap();
        assert_eq!(y2026.len(), 2);
    }
}
