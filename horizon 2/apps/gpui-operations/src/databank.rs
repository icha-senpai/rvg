//! Preview fixtures with the Horizon 1 archive shape. Direct entries can sit
//! beside topics; a topic has a readable page of its own and may contain entries.

use crabtime_studio::document::{Block, BlockKind, Document, Span};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Page(&'static str);

impl Page {
    pub const HOME: Self = Self("");

    #[cfg(any(test, target_arch = "wasm32"))]
    pub fn parse(path: &str) -> Option<Self> {
        if path.is_empty() {
            return Some(Self::HOME);
        }
        areas().flat_map(Area::pages).find(|page| page.0 == path)
    }

    pub fn path(self) -> &'static str {
        self.0
    }

    pub fn contains(self, page: Self) -> bool {
        self == page
            || page
                .0
                .strip_prefix(self.0)
                .is_some_and(|tail| tail.starts_with('/'))
    }
}

pub struct Area {
    pub page: Page,
    pub title: &'static str,
    pub intro: &'static str,
    pub entries: &'static [Article],
    pub topics: &'static [Topic],
}

#[derive(Clone, Copy)]
pub enum Child<'a> {
    Entry(&'a Article),
    Topic(&'a Topic),
}

impl<'a> Child<'a> {
    pub fn article(self) -> &'a Article {
        match self {
            Self::Entry(article) => article,
            Self::Topic(topic) => &topic.article,
        }
    }
}

impl Area {
    pub fn children(&self) -> Vec<Child<'_>> {
        let mut children: Vec<_> = self
            .entries
            .iter()
            .map(Child::Entry)
            .chain(self.topics.iter().map(Child::Topic))
            .collect();
        children.sort_by_key(|child| child.article().sort_order);
        children
    }

    fn articles(&self) -> impl Iterator<Item = &Article> {
        self.entries.iter().chain(
            self.topics
                .iter()
                .flat_map(|topic| std::iter::once(&topic.article).chain(topic.entries)),
        )
    }

    #[cfg(any(test, target_arch = "wasm32"))]
    fn pages(&self) -> impl Iterator<Item = Page> {
        std::iter::once(self.page).chain(self.articles().map(|article| article.page))
    }

    pub fn matches(&self, query: &str, matches_article: impl FnMut(&Article) -> bool) -> bool {
        self.title.to_lowercase().contains(query) || self.articles().any(matches_article)
    }
}

pub struct Topic {
    pub article: Article,
    pub entries: &'static [Article],
}

pub struct Article {
    pub page: Page,
    pub title: &'static str,
    sort_order: u16,
    // Paragraphs, with line breaks retained inside a group (e.g. a rules list).
    pub paragraphs: &'static [&'static str],
}

impl Article {
    const fn ordered(self, sort_order: u16) -> Self {
        Self { sort_order, ..self }
    }

    pub fn matches(&self, query: &str) -> bool {
        self.title.to_lowercase().contains(query)
            || self
                .paragraphs
                .iter()
                .any(|text| text.to_lowercase().contains(query))
    }

    pub fn document(&self) -> Document {
        let mut blocks = Vec::new();
        for paragraph in self.paragraphs {
            for (line_index, line) in paragraph.lines().enumerate() {
                let numbered = line
                    .split_once(". ")
                    .filter(|(number, _)| number.parse::<u32>().is_ok());
                let (kind, text) = if let Some((_, item)) = numbered {
                    (BlockKind::Numbered, item)
                } else if paragraph.contains('\n') && line_index == 0 {
                    (BlockKind::Subheading, line)
                } else {
                    (BlockKind::Paragraph, line)
                };
                blocks.push(Block {
                    kind,
                    spans: vec![Span {
                        text: text.into(),
                        marks: Default::default(),
                        link: None,
                    }],
                    ..Block::default()
                });
            }
        }
        Document { blocks }
    }
}

const fn article(
    path: &'static str,
    title: &'static str,
    paragraphs: &'static [&'static str],
) -> Article {
    Article {
        page: Page(path),
        title,
        sort_order: 0,
        paragraphs,
    }
}

pub const GROUPS: [(&str, &[Area]); 2] = [("Organization", ORGANIZATION), ("Branches", BRANCHES)];

pub fn areas() -> impl Iterator<Item = &'static Area> {
    GROUPS.into_iter().flat_map(|(_, areas)| areas)
}

pub fn area_for(page: Page) -> Option<&'static Area> {
    areas().find(|area| area.page.contains(page))
}

pub fn article_for(page: Page) -> Option<&'static Article> {
    area_for(page)?
        .articles()
        .find(|article| article.page == page)
}

const ORGANIZATION: &[Area] = &[
    Area {
        page: Page("horizon-interstellar"),
        title: "Horizon Interstellar",
        intro: "Start here for an introduction to Horizon, the Discord rules, and how operations are organized.",
        entries: &[
            article("horizon-interstellar/introduction", "Introduction to Horizon", &[
                "Welcome to Horizon Interstellar. Use the Databank to find guides, community rules, branch information, and background reading.",
                "Some articles live directly under a category, like this introduction. Others are grouped inside a topic.",
            ]),
            article("horizon-interstellar/operation-breakdown", "Operation Breakdown", &[
                "An operation brings members together around a shared objective. Read the briefing, check the rendezvous and time, and review the crew roles before signing up.",
            ]).ordered(20),
        ],
        topics: &[Topic {
            article: article("horizon-interstellar/discord-code-of-conduct", "Discord Code of Conduct", &[
                "When it comes to our Discord server, we want to provide an environment in which we can all enjoy the game we love with respect and kindness. There will be times we will have disagreements or we won’t see each other eye to eye when it comes to in-game or real life matters.",
                "Horizon Interstellar trusts its members to handle those instances in a mature and respectful way. However, we know things can get out of hand, more so with the constant influx of new players coming into the organization.",
                "When texting in Discord or in a voice chat, you must keep to the following rules at all times.",
                "1. Respect All Members. Don’t be a jerk. Treat others the way you want to be treated: no harassment, slurs, or personal attacks.",
                "2. No Over Talking or Shouting. Give others a chance to finish.",
                "3. Speak and write English only.",
                "4. No Politics or Religion. We operate beyond ideology. Keep real world debates off the comms.",
                "5. Do not break Discord Terms of Service.",
                "6. NSFW content is strictly prohibited.",
                "7. No Spamming or Self-Promotion. Keep comms clear of noise. Ask permission before advertising other servers or content.",
                "8. Do not argue with officers. If you are told to stop a discussion or move it into DMs or another channel, do so without arguing.",
                "9. Follow all Rules in good faith. Trying to bend the rules can still lead to repercussions.",
                "10. Ignorance is not a defense for breaking rules.",
                "Disciplinary Actions\nTo maintain order and uphold our standards, these rules apply equally to all members, including leadership, officers, and guests within the Discord server.",
                "All incidents and disciplinary actions must be documented by the appropriate commanding officer. Proper record keeping allows leadership to review cases fairly and enforce the rules consistently.",
            ]).ordered(10),
            entries: &[article("horizon-interstellar/discord-code-of-conduct/members", "Members", &[
                "Treat fellow members, guests, and leadership with respect. Report problems privately through the appropriate channel and give others room to be heard.",
                "This entry is filed under Discord Code of Conduct. The topic and this entry can both be opened independently.",
            ])],
        }],
    },
    Area {
        page: Page("vision"),
        title: "Vision of Horizon",
        intro: "Mission and direction for Horizon Interstellar.",
        entries: &[article("vision/mission", "Our Mission", &[
            "Build a welcoming community that can work together across different kinds of gameplay.",
        ])],
        topics: &[],
    },
    Area {
        page: Page("academy"),
        title: "Academy",
        intro: "Orientation and reference guides for members.",
        entries: &[article("academy/getting-started", "Getting Started", &[
            "Check your member profile, read the community rules, and introduce yourself before joining your first operation.",
        ])],
        topics: &[],
    },
    Area {
        page: Page("lore"),
        title: "Lore",
        intro: "Stories and background from the Horizon archive.",
        entries: &[article("lore/field-notes", "Field Notes", &[
            "A collection of sample dispatches for exploring the lore section of the Databank.",
        ])],
        topics: &[],
    },
];

const BRANCHES: &[Area] = &[
    Area {
        page: Page("defence"),
        title: "Defence",
        intro: "Escort, security, and combat operations.",
        entries: &[article(
            "defence/escort",
            "Escort Operations",
            &["Review the route, protected ships, and comms plan before departure."],
        )],
        topics: &[],
    },
    Area {
        page: Page("industries"),
        title: "Industries",
        intro: "Production, logistics, and resource operations.",
        entries: &[article(
            "industries/logistics",
            "Logistics Basics",
            &["Confirm your cargo, pickup and delivery points, and route with the operation lead."],
        )],
        topics: &[],
    },
    Area {
        page: Page("frontiers"),
        title: "Frontiers",
        intro: "Exploration, discovery, and survey operations.",
        entries: &[article(
            "frontiers/survey",
            "Survey Briefing",
            &[
                "Log coordinates, environmental hazards, and points of interest so the crew can find them again.",
            ],
        )],
        topics: &[],
    },
    Area {
        page: Page("lifelines"),
        title: "Lifelines",
        intro: "Medical, rescue, and support operations.",
        entries: &[article(
            "lifelines/rescue",
            "Rescue Checklist",
            &[
                "Confirm the patient’s location and condition, the pickup plan, and the nearest safe care facility.",
            ],
        )],
        topics: &[],
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_canonical_page_is_unique_and_resolves() {
        let mut seen = HashSet::new();
        for area in areas() {
            for page in area.pages() {
                assert!(seen.insert(page));
                assert_eq!(Page::parse(page.path()), Some(page));
                assert!(area.page.contains(page));
                assert!(page == area.page || article_for(page).is_some());
            }
        }
        assert_eq!(Page::parse("horizon-interstellar/members"), None);
    }

    #[test]
    fn direct_articles_and_topic_entries_have_distinct_paths() {
        let area = &ORGANIZATION[0];
        let topic = &area.topics[0];
        let nested = &topic.entries[0];
        assert!(topic.article.page.contains(nested.page));
        assert!(area.page.contains(nested.page));
        assert!(!topic.article.page.contains(area.entries[0].page));
        assert!(article_for(topic.article.page).is_some());
        assert_eq!(article_for(nested.page).unwrap().title, "Members");
        assert!(matches!(
            area.children().as_slice(),
            [Child::Entry(_), Child::Topic(_), Child::Entry(_)]
        ));
    }

    #[test]
    fn child_matches_keep_its_topic_and_category_discoverable() {
        let area = &ORGANIZATION[0];
        let child_matches = |article: &Article| article.matches("filed under");
        assert!(area.matches("filed under", child_matches));
        assert!(!area.topics[0].article.matches("filed under"));
        assert!(!BRANCHES[0].matches("filed under", child_matches));
    }

    #[test]
    fn fixture_import_preserves_structure_and_validates() {
        let document = ORGANIZATION[0].topics[0].article.document();
        assert!(document.encode().is_ok());
        assert_eq!(
            document
                .blocks
                .iter()
                .filter(|block| block.kind == BlockKind::Numbered)
                .count(),
            10
        );
        assert!(
            document
                .blocks
                .iter()
                .any(|block| block.kind == BlockKind::Subheading)
        );
    }
}
