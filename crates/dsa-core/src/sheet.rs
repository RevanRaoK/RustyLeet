use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Difficulty {
    Easy,
    Medium,
    Hard,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Platform {
    LeetCode,
    GeeksforGeeks,
    Code360,
    NeetCode,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlatformLink {
    pub platform: Platform,
    pub url: String,
    pub is_free: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SheetProblem {
    pub id: u32,
    pub slug: String,
    pub title: String,
    pub description: String,
    pub difficulty: Difficulty,
    pub tags: Vec<String>,
    pub related_chapter: String,
    pub primary_link: PlatformLink,
    #[serde(default)]
    pub alternate_links: Vec<PlatformLink>,
    #[serde(default)]
    pub is_premium_redirect: bool,
}

impl PlatformLink {
    pub fn host_matches_platform(&self) -> bool {
        let Some((host, path)) = parse_https(&self.url) else {
            return false;
        };
        let host_ok = |domain: &str| host_is(host, domain);
        match self.platform {
            Platform::LeetCode => host_ok("leetcode.com"),
            Platform::GeeksforGeeks => host_ok("geeksforgeeks.org"),
            Platform::NeetCode => host_ok("neetcode.io"),
            Platform::Code360 => {
                (host_ok("naukri.com") || host_ok("codingninjas.com")) && code360_path(path)
            }
        }
    }
}

fn parse_https(url: &str) -> Option<(&str, &str)> {
    let rest = url.strip_prefix("https://")?;
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let host = &rest[..end];
    let path = &rest[end..];
    if host.is_empty()
        || host.contains('@')
        || host.contains(':')
        || !host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.')
    {
        return None;
    }
    Some((host, path))
}

fn host_is(host: &str, domain: &str) -> bool {
    let host = host.to_ascii_lowercase();
    host == domain || host.ends_with(&format!(".{domain}"))
}

fn code360_path(path: &str) -> bool {
    let Some(rest) = path
        .strip_prefix("/code360")
        .or_else(|| path.strip_prefix("/Code360"))
    else {
        return false;
    };
    rest.is_empty() || rest.starts_with(['/', '?', '#'])
}

fn is_lowercase_kebab(tag: &str) -> bool {
    !tag.is_empty()
        && !tag.starts_with('-')
        && !tag.ends_with('-')
        && !tag.contains("--")
        && tag
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn validate_link(link: &PlatformLink, label: &str, problem_id: u32, errors: &mut Vec<String>) {
    if !link.url.starts_with("https://") {
        errors.push(format!(
            "problem {problem_id}: {label} url '{}' must use https",
            link.url
        ));
    } else if parse_https(&link.url).is_none() {
        errors.push(format!(
            "problem {problem_id}: {label} url '{}' is not a valid host url",
            link.url
        ));
    } else if !link.host_matches_platform() {
        errors.push(format!(
            "problem {problem_id}: {label} url '{}' host does not match platform {:?}",
            link.url, link.platform
        ));
    }
}

pub fn validate_sheet(
    problems: &[SheetProblem],
    valid_chapters: &[String],
    expected_count: usize,
) -> Result<(), Vec<String>> {
    let mut errors = Vec::new();

    if problems.len() != expected_count {
        errors.push(format!(
            "expected {expected_count} problems, found {}",
            problems.len()
        ));
    }

    let valid_chapters: HashSet<&str> = valid_chapters.iter().map(String::as_str).collect();
    let mut ids = HashSet::new();
    let mut slugs = HashSet::new();
    let mut titles = HashSet::new();
    let mut urls = HashSet::new();

    for p in problems {
        let id = p.id;
        if id == 0 {
            errors.push(String::from("problem has zero id"));
        } else if !ids.insert(id) {
            errors.push(format!("duplicate problem id {id}"));
        }

        if p.slug.trim().is_empty() {
            errors.push(format!("problem {id}: empty slug"));
        } else if !slugs.insert(p.slug.as_str()) {
            errors.push(format!("problem {id}: duplicate slug '{}'", p.slug));
        }

        if p.title.trim().is_empty() {
            errors.push(format!("problem {id}: empty title"));
        } else if !titles.insert(p.title.as_str()) {
            errors.push(format!("problem {id}: duplicate title '{}'", p.title));
        }

        if p.description.trim().is_empty() {
            errors.push(format!("problem {id}: empty description"));
        }

        if p.tags.iter().any(|t| t.trim().is_empty()) {
            errors.push(format!("problem {id}: tags must be non-empty strings"));
        }
        if !(2..=4).contains(&p.tags.len()) {
            errors.push(format!(
                "problem {id}: tags must contain 2 to 4 entries, found {}",
                p.tags.len()
            ));
        }
        for tag in &p.tags {
            if !tag.trim().is_empty() && !is_lowercase_kebab(tag) {
                errors.push(format!(
                    "problem {id}: tag '{tag}' must be lowercase kebab-case"
                ));
            }
        }

        if !valid_chapters.contains(p.related_chapter.as_str()) {
            errors.push(format!(
                "problem {id}: related_chapter '{}' is not a known chapter",
                p.related_chapter
            ));
        }

        validate_link(&p.primary_link, "primary", id, &mut errors);

        if !p.primary_link.is_free {
            errors.push(format!("problem {id}: primary_link must be free"));
        }

        if p.is_premium_redirect && p.primary_link.platform == Platform::LeetCode {
            errors.push(format!(
                "problem {id}: is_premium_redirect requires a non-LeetCode primary platform"
            ));
        }

        if !p.primary_link.url.is_empty() && !urls.insert(p.primary_link.url.as_str()) {
            errors.push(format!(
                "problem {id}: duplicate url '{}'",
                p.primary_link.url
            ));
        }

        if p.alternate_links.len() > 2 {
            errors.push(format!(
                "problem {id}: alternate_links may contain at most 2 entries, found {}",
                p.alternate_links.len()
            ));
        }
        for (i, alt) in p.alternate_links.iter().enumerate() {
            let label = format!("alternate link {i}");
            validate_link(alt, &label, id, &mut errors);
            if !alt.url.is_empty() && !urls.insert(alt.url.as_str()) {
                errors.push(format!(
                    "problem {id}: duplicate url '{}' in {label}",
                    alt.url
                ));
            }
        }
    }

    let expected_ids: HashSet<u32> =
        (1..=u32::try_from(expected_count).unwrap_or(u32::MAX)).collect();
    if ids != expected_ids {
        errors.push(format!("ids must be contiguous 1..={expected_count}"));
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_problem(id: u32) -> SheetProblem {
        SheetProblem {
            id,
            slug: format!("problem-{id}"),
            title: format!("Problem {id}"),
            description: String::from("Original description for testing."),
            difficulty: Difficulty::Easy,
            tags: vec![String::from("arrays"), String::from("sorting")],
            related_chapter: String::from("sorting/merge-sort"),
            primary_link: PlatformLink {
                platform: Platform::LeetCode,
                url: format!("https://leetcode.com/problems/problem-{id}/"),
                is_free: true,
            },
            alternate_links: Vec::new(),
            is_premium_redirect: false,
        }
    }

    fn chapters() -> Vec<String> {
        vec![
            String::from("sorting/merge-sort"),
            String::from("basics/one"),
        ]
    }

    fn valid_set() -> Vec<SheetProblem> {
        vec![valid_problem(1), valid_problem(2)]
    }

    fn errors(problems: &[SheetProblem]) -> Vec<String> {
        validate_sheet(problems, &chapters(), problems.len())
            .expect_err("expected validation failure")
    }

    #[test]
    fn valid_set_passes() {
        assert_eq!(validate_sheet(&valid_set(), &chapters(), 2), Ok(()));
    }

    #[test]
    fn wrong_count_fails() {
        for expected in [1, 3] {
            let errs = validate_sheet(&valid_set(), &chapters(), expected).unwrap_err();
            assert!(
                errs.iter()
                    .any(|e| e.contains("count") || e.contains("expected")),
                "{errs:?}"
            );
        }
    }

    #[test]
    fn invalid_ids_slugs_titles_fail() {
        let mut dup_id = valid_set();
        dup_id[1].id = 1;
        dup_id[1].slug = String::from("other-slug");
        dup_id[1].title = String::from("Other Title");
        assert!(
            errors(&dup_id)
                .iter()
                .any(|e| e.contains("duplicate") && e.contains("id"))
        );

        let mut zero_id = valid_set();
        zero_id[0].id = 0;
        assert!(errors(&zero_id).iter().any(|e| e.contains("id")));

        let mut dup_slug = valid_set();
        dup_slug[1].slug = dup_slug[0].slug.clone();
        assert!(
            errors(&dup_slug)
                .iter()
                .any(|e| e.contains("duplicate") && e.contains("slug"))
        );

        let mut dup_title = valid_set();
        dup_title[1].title = dup_title[0].title.clone();
        assert!(
            errors(&dup_title)
                .iter()
                .any(|e| e.contains("duplicate") && e.contains("title"))
        );
    }

    #[test]
    fn duplicate_urls_fail() {
        let mut dup_primary = valid_set();
        dup_primary[1].primary_link.url = dup_primary[0].primary_link.url.clone();
        assert!(
            errors(&dup_primary)
                .iter()
                .any(|e| e.contains("duplicate") && e.contains("url"))
        );

        let mut dup_alt = valid_set();
        dup_alt[0].alternate_links.push(PlatformLink {
            platform: Platform::GeeksforGeeks,
            url: String::from("https://www.geeksforgeeks.org/problems/x/1"),
            is_free: true,
        });
        dup_alt[1].primary_link.platform = Platform::GeeksforGeeks;
        dup_alt[1].primary_link.url = String::from("https://www.geeksforgeeks.org/problems/x/1");
        assert!(errors(&dup_alt).iter().any(|e| e.contains("duplicate")));
    }

    #[test]
    fn contiguous_ids_tags_and_alternate_limits_are_enforced() {
        let mut gap = valid_set();
        gap[1].id = 3;
        assert!(
            errors(&gap)
                .iter()
                .any(|e| e.contains("contiguous") && e.contains("ids"))
        );

        let mut one_tag = valid_set();
        one_tag[0].tags = vec![String::from("arrays")];
        assert!(
            errors(&one_tag)
                .iter()
                .any(|e| e.contains("tags") && e.contains("2 to 4"))
        );

        let mut five_tags = valid_set();
        five_tags[0].tags = ["a", "b", "c", "d", "e"]
            .into_iter()
            .map(String::from)
            .collect();
        assert!(
            errors(&five_tags)
                .iter()
                .any(|e| e.contains("tags") && e.contains("2 to 4"))
        );

        for bad_tag in ["Arrays", "bad_tag", "-leading", "trailing-", "double--dash"] {
            let mut bad = valid_set();
            bad[0].tags = vec![String::from("arrays"), String::from(bad_tag)];
            assert!(
                errors(&bad).iter().any(|e| e.contains("kebab-case")),
                "expected {bad_tag} to fail"
            );
        }

        let mut too_many_alts = valid_set();
        for suffix in ["a", "b", "c"] {
            too_many_alts[0].alternate_links.push(PlatformLink {
                platform: Platform::GeeksforGeeks,
                url: format!("https://www.geeksforgeeks.org/problems/{suffix}/1"),
                is_free: true,
            });
        }
        assert!(
            errors(&too_many_alts)
                .iter()
                .any(|e| e.contains("alternate_links") && e.contains("at most 2"))
        );
    }

    #[test]
    fn empty_fields_and_bad_chapter_fail() {
        let mut empty = valid_set();
        empty[0].title = String::from("  ");
        empty[0].description.clear();
        empty[0].tags.clear();
        empty[0].slug.clear();
        empty[0].related_chapter = String::from("missing/chapter");
        let errs = errors(&empty);
        assert!(errs.iter().any(|e| e.contains("title")));
        assert!(errs.iter().any(|e| e.contains("description")));
        assert!(errs.iter().any(|e| e.contains("tags")));
        assert!(errs.iter().any(|e| e.contains("slug")));
        assert!(
            errs.iter()
                .any(|e| e.contains("related_chapter") || e.contains("chapter"))
        );
    }

    #[test]
    fn premium_redirect_rejects_leetcode_primary() {
        let mut p = valid_set();
        p[0].is_premium_redirect = true;
        let errs = errors(&p);
        assert!(errs.iter().any(|e| e.contains("is_premium_redirect")));

        let mut ok = valid_set();
        ok[0].is_premium_redirect = true;
        ok[0].primary_link.platform = Platform::Code360;
        ok[0].primary_link.url = String::from("https://www.naukri.com/code360/problems/x_123");
        assert_eq!(validate_sheet(&ok, &chapters(), 2), Ok(()));
    }

    #[test]
    fn primary_must_be_free() {
        let mut p = valid_set();
        p[0].primary_link.is_free = false;
        assert!(
            errors(&p)
                .iter()
                .any(|e| e.contains("is_free") || e.contains("free"))
        );
    }

    #[test]
    fn url_must_be_https_and_host_must_match_platform() {
        let mut http = valid_set();
        http[0].primary_link.url = String::from("http://leetcode.com/problems/problem-1/");
        assert!(!errors(&http).is_empty());

        let mut mismatch = valid_set();
        mismatch[0].primary_link.url = String::from("https://www.geeksforgeeks.org/problems/x/1");
        assert!(
            errors(&mismatch)
                .iter()
                .any(|e| e.contains("host") || e.contains("platform"))
        );

        let mut bad_c360 = valid_set();
        bad_c360[0].primary_link.platform = Platform::Code360;
        bad_c360[0].primary_link.url = String::from("https://www.naukri.com/other/x");
        assert!(
            errors(&bad_c360)
                .iter()
                .any(|e| e.contains("host") || e.contains("platform"))
        );

        let mut evil_host = valid_set();
        evil_host[0].primary_link.url =
            String::from("https://evil-leetcode.com/problems/problem-1/");
        assert!(
            errors(&evil_host)
                .iter()
                .any(|e| e.contains("host") || e.contains("platform"))
        );
    }

    #[test]
    fn alternate_links_are_validated() {
        let mut p = valid_set();
        p[0].primary_link.platform = Platform::Code360;
        p[0].primary_link.url = String::from("https://www.codingninjas.com/code360/problems/x_1");
        p[0].alternate_links.push(PlatformLink {
            platform: Platform::LeetCode,
            url: String::from("http://leetcode.com/problems/problem-1/"),
            is_free: false,
        });
        assert!(
            errors(&p)
                .iter()
                .any(|e| e.contains("alternate") || e.contains("https"))
        );

        let mut dup = valid_set();
        let primary = dup[0].primary_link.clone();
        dup[0].alternate_links.push(primary);
        assert!(
            errors(&dup)
                .iter()
                .any(|e| e.contains("duplicate") || e.contains("alternate"))
        );
    }

    #[test]
    fn host_matches_platform_supported_hosts() {
        let cases = [
            (
                Platform::LeetCode,
                "https://leetcode.com/problems/two-sum/",
                true,
            ),
            (
                Platform::LeetCode,
                "https://www.leetcode.com/problems/two-sum/",
                true,
            ),
            (
                Platform::LeetCode,
                "https://evil-leetcode.com/problems/two-sum/",
                false,
            ),
            (
                Platform::GeeksforGeeks,
                "https://www.geeksforgeeks.org/problems/x/1",
                true,
            ),
            (
                Platform::GeeksforGeeks,
                "https://practice.geeksforgeeks.org/problems/x/1",
                true,
            ),
            (
                Platform::Code360,
                "https://www.naukri.com/code360/problems/x_1",
                true,
            ),
            (
                Platform::Code360,
                "https://www.codingninjas.com/code360/problems/x_1",
                true,
            ),
            (Platform::Code360, "https://www.naukri.com/other/x", false),
            (
                Platform::NeetCode,
                "https://neetcode.io/problems/two-sum",
                true,
            ),
        ];
        for (platform, url, expected) in cases {
            let link = PlatformLink {
                platform,
                url: String::from(url),
                is_free: true,
            };
            assert_eq!(link.host_matches_platform(), expected, "{url}");
        }
    }

    #[test]
    fn returns_all_errors_together() {
        let mut p = valid_set();
        p[0].title.clear();
        p[0].description.clear();
        p[0].primary_link.is_free = false;
        p[0].related_chapter = String::from("nope");
        let errs = errors(&p);
        assert!(errs.len() >= 4, "expected multiple errors, got {errs:?}");
    }

    #[test]
    fn serde_defaults_and_roundtrip() {
        let mut p = valid_problem(7);
        p.alternate_links.clear();
        p.is_premium_redirect = false;
        let json = serde_json::to_string(&p).unwrap();
        let back: SheetProblem = serde_json::from_str(&json).unwrap();
        assert_eq!(back, p);

        let minimal = r#"{"id":1,"slug":"s","title":"T","description":"D","difficulty":"Easy",
            "tags":["a"],"related_chapter":"sorting/merge-sort",
            "primary_link":{"platform":"LeetCode","url":"https://leetcode.com/problems/s/","is_free":true}}"#;
        let parsed: SheetProblem = serde_json::from_str(minimal).unwrap();
        assert!(parsed.alternate_links.is_empty());
        assert!(!parsed.is_premium_redirect);
    }
}
