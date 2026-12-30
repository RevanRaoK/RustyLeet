use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Track {
    #[default]
    Complete,
    Sprint,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chapter {
    pub slug: String,
    pub title: String,
    pub summary: String,
    pub est_minutes: u32,
    #[serde(default)]
    pub advanced: bool,
    pub snippet_dir: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Volume {
    pub number: u32,
    pub slug: String,
    pub title: String,
    pub summary: String,
    pub chapters: Vec<Chapter>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TopicCard {
    pub id: String,
    pub title: String,
    pub blurb: String,
    pub volume_slug: String,
    pub art: String,
    #[serde(default)]
    pub advanced: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Curriculum {
    pub volumes: Vec<Volume>,
    pub topics: Vec<TopicCard>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LessonSection {
    pub id: String,
    pub title: String,
    pub advanced: bool,
}

impl Track {
    pub fn includes_advanced(self) -> bool {
        matches!(self, Track::Complete)
    }

    pub fn filtered_chapters(self, volume: &Volume) -> Vec<&Chapter> {
        volume
            .chapters
            .iter()
            .filter(|ch| self.includes_advanced() || !ch.advanced)
            .collect()
    }

    pub fn filtered_volumes(self, curriculum: &Curriculum) -> Vec<Volume> {
        curriculum
            .volumes
            .iter()
            .filter_map(|vol| {
                let chapters: Vec<Chapter> =
                    self.filtered_chapters(vol).into_iter().cloned().collect();
                if chapters.is_empty() {
                    None
                } else {
                    Some(Volume {
                        number: vol.number,
                        slug: vol.slug.clone(),
                        title: vol.title.clone(),
                        summary: vol.summary.clone(),
                        chapters,
                    })
                }
            })
            .collect()
    }

    pub fn filtered_topics(self, curriculum: &Curriculum) -> Vec<&TopicCard> {
        curriculum
            .topics
            .iter()
            .filter(|t| self.includes_advanced() || !t.advanced)
            .collect()
    }

    pub fn chapter_count(self, curriculum: &Curriculum) -> usize {
        curriculum
            .volumes
            .iter()
            .flat_map(|vol| self.filtered_chapters(vol))
            .count()
    }
}

impl Curriculum {
    pub fn validate(&self) -> Result<(), Vec<String>> {
        let mut errors = Vec::new();
        let mut volume_slugs = HashSet::new();
        let mut chapter_slugs = HashSet::new();
        let mut topic_ids = HashSet::new();

        for vol in &self.volumes {
            if vol.title.trim().is_empty() {
                errors.push(format!("volume '{}' has empty title", vol.slug));
            }
            if !volume_slugs.insert(vol.slug.as_str()) {
                errors.push(format!("duplicate volume slug '{}'", vol.slug));
            }
            let prefix = format!("{}/", vol.slug);
            for ch in &vol.chapters {
                if ch.title.trim().is_empty() {
                    errors.push(format!("chapter '{}' has empty title", ch.slug));
                }
                if !chapter_slugs.insert(ch.slug.as_str()) {
                    errors.push(format!("duplicate chapter slug '{}'", ch.slug));
                }
                let suffix = ch.slug.strip_prefix(&prefix);
                if suffix.is_none_or(|s| s.is_empty()) {
                    errors.push(format!(
                        "chapter slug '{}' does not match volume '{}'",
                        ch.slug, vol.slug
                    ));
                }
                if ch.snippet_dir != ch.slug {
                    errors.push(format!(
                        "chapter '{}' snippet_dir '{}' must equal slug",
                        ch.slug, ch.snippet_dir
                    ));
                }
            }
        }

        for topic in &self.topics {
            if topic.title.trim().is_empty() {
                errors.push(format!("topic '{}' has empty title", topic.id));
            }
            if !topic_ids.insert(topic.id.as_str()) {
                errors.push(format!("duplicate topic id '{}'", topic.id));
            }
            if !volume_slugs.contains(topic.volume_slug.as_str()) {
                errors.push(format!(
                    "topic '{}' references unknown volume '{}'",
                    topic.id, topic.volume_slug
                ));
            }
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }

    pub fn find_chapter(&self, slug: &str) -> Option<(&Volume, &Chapter)> {
        self.volumes.iter().find_map(|vol| {
            vol.chapters
                .iter()
                .find(|ch| ch.slug == slug)
                .map(|ch| (vol, ch))
        })
    }

    pub fn next_chapter(&self, slug: &str) -> Option<&Chapter> {
        let chapters: Vec<&Chapter> = self.volumes.iter().flat_map(|v| &v.chapters).collect();
        let idx = chapters.iter().position(|ch| ch.slug == slug)?;
        chapters.get(idx + 1).copied()
    }

    pub fn prev_chapter(&self, slug: &str) -> Option<&Chapter> {
        let chapters: Vec<&Chapter> = self.volumes.iter().flat_map(|v| &v.chapters).collect();
        let idx = chapters.iter().position(|ch| ch.slug == slug)?;
        idx.checked_sub(1).and_then(|i| chapters.get(i).copied())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chapter(vol: &str, name: &str, advanced: bool) -> Chapter {
        let slug = format!("{vol}/{name}");
        Chapter {
            slug: slug.clone(),
            title: format!("Title {name}"),
            summary: String::from("Summary"),
            est_minutes: 15,
            advanced,
            snippet_dir: slug,
        }
    }

    fn sample() -> Curriculum {
        Curriculum {
            volumes: vec![
                Volume {
                    number: 0,
                    slug: String::from("basics"),
                    title: String::from("Basics"),
                    summary: String::from("Basic volume"),
                    chapters: vec![
                        chapter("basics", "one", false),
                        chapter("basics", "two", false),
                    ],
                },
                Volume {
                    number: 1,
                    slug: String::from("advanced"),
                    title: String::from("Advanced"),
                    summary: String::from("Advanced volume"),
                    chapters: vec![chapter("advanced", "three", true)],
                },
                Volume {
                    number: 2,
                    slug: String::from("sorting"),
                    title: String::from("Sorting"),
                    summary: String::from("Sorting volume"),
                    chapters: vec![
                        chapter("sorting", "merge-sort", false),
                        chapter("sorting", "intro-sort-adv", true),
                    ],
                },
            ],
            topics: vec![
                TopicCard {
                    id: String::from("t1"),
                    title: String::from("Basics Topic"),
                    blurb: String::from("Blurb"),
                    volume_slug: String::from("basics"),
                    art: String::from("topic-basics.svg"),
                    advanced: false,
                },
                TopicCard {
                    id: String::from("t2"),
                    title: String::from("Adv Topic"),
                    blurb: String::from("Blurb"),
                    volume_slug: String::from("advanced"),
                    art: String::from("topic-adv.svg"),
                    advanced: true,
                },
            ],
        }
    }

    #[test]
    fn sprint_hides_advanced_and_empty_volumes() {
        let c = sample();
        let volumes = Track::Sprint.filtered_volumes(&c);
        assert_eq!(volumes.len(), 2);
        assert!(volumes.iter().all(|v| v.slug != "advanced"));
        assert_eq!(volumes[1].chapters.len(), 1);
        assert_eq!(volumes[1].chapters[0].slug, "sorting/merge-sort");
        assert_eq!(Track::Complete.chapter_count(&c), 5);
        assert_eq!(Track::Sprint.chapter_count(&c), 3);
        assert!(!Track::Sprint.includes_advanced());
        assert!(Track::Complete.includes_advanced());
    }

    #[test]
    fn complete_includes_all() {
        let c = sample();
        let volumes = Track::Complete.filtered_volumes(&c);
        assert_eq!(volumes, c.volumes);
        assert_eq!(
            Track::Complete.filtered_topics(&c),
            c.topics.iter().collect::<Vec<_>>()
        );
    }

    #[test]
    fn validate_rejects_duplicate_slug_and_bad_prefix() {
        let mut c = sample();
        assert_eq!(c.validate(), Ok(()));

        let mut dup = c.clone();
        dup.volumes[0]
            .chapters
            .push(chapter("basics", "one", false));
        assert!(dup.validate().is_err());

        let mut bad = c.clone();
        bad.volumes[0].chapters[0].slug = String::from("wrong/one");
        bad.volumes[0].chapters[0].snippet_dir = String::from("wrong/one");
        assert!(bad.validate().is_err());

        let mut empty_title = c.clone();
        empty_title.volumes[0].title.clear();
        assert!(empty_title.validate().is_err());

        let mut unknown_topic = c.clone();
        unknown_topic.topics[0].volume_slug = String::from("missing");
        assert!(unknown_topic.validate().is_err());

        c.volumes[0].chapters[0].snippet_dir = String::from("elsewhere");
        assert!(c.validate().is_err());
    }

    #[test]
    fn next_prev_walk_in_order() {
        let c = sample();
        assert_eq!(
            c.find_chapter("basics/one").map(|(_, ch)| ch.slug.as_str()),
            Some("basics/one")
        );
        assert_eq!(
            c.next_chapter("basics/one").map(|ch| ch.slug.as_str()),
            Some("basics/two")
        );
        assert_eq!(
            c.next_chapter("basics/two").map(|ch| ch.slug.as_str()),
            Some("advanced/three")
        );
        assert_eq!(c.next_chapter("sorting/intro-sort-adv"), None);
        assert_eq!(c.prev_chapter("basics/one"), None);
        assert_eq!(
            c.prev_chapter("advanced/three").map(|ch| ch.slug.as_str()),
            Some("basics/two")
        );
        assert_eq!(c.find_chapter("missing"), None);
        assert_eq!(c.next_chapter("missing"), None);
        assert_eq!(c.prev_chapter("missing"), None);
    }

    #[test]
    fn topic_filter_hides_adv_in_sprint() {
        let c = sample();
        let topics = Track::Sprint.filtered_topics(&c);
        assert_eq!(topics.len(), 1);
        assert_eq!(topics[0].id, "t1");
        assert_eq!(Track::Complete.filtered_topics(&c).len(), 2);
    }
}
