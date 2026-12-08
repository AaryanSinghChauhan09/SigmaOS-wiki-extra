#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WikiArticle {
    pub title: String,
    pub tags: Vec<String>,
    pub content: String,
}

#[derive(Debug, Default)]
pub struct WikiIndex {
    articles: Vec<WikiArticle>,
}

/// Extract `[[wikilinks]]` from content.
pub fn extract_wikilinks(content: &str) -> Vec<String> {
    let mut out = Vec::new();
    let b = content.as_bytes();
    let mut i = 0;
    while i + 1 < b.len() {
        if b[i] == b'[' && b[i + 1] == b'[' {
            if let Some(end) = content[i + 2..].find("]]") {
                out.push(content[i + 2..i + 2 + end].trim().to_string());
                i += 2 + end + 2;
                continue;
            }
        }
        i += 1;
    }
    out
}

/// Extract `#tag` tokens (not inside words).
pub fn extract_tags(content: &str) -> Vec<String> {
    let mut out = Vec::new();
    for word in content.split(|c: char| c.is_whitespace() || c == ',' || c == ';') {
        if let Some(t) = word.strip_prefix('#') {
            if !t.is_empty()
                && t.chars()
                    .all(|c| c.is_alphanumeric() || c == '-' || c == '_')
            {
                out.push(t.to_lowercase());
            }
        }
    }
    out
}

impl WikiIndex {
    pub fn new() -> Self {
        Self {
            articles: Vec::new(),
        }
    }

    pub fn index_article(&mut self, title: &str, tags: &[&str]) {
        self.articles.push(WikiArticle {
            title: title.into(),
            tags: tags.iter().map(|s| s.to_string()).collect(),
            content: String::new(),
        });
    }

    pub fn add_article(&mut self, title: &str, content: &str) {
        let mut tags: Vec<String> = extract_tags(content);
        for l in extract_wikilinks(content) {
            if !tags.contains(&l.to_lowercase()) {
                tags.push(l.to_lowercase());
            }
        }
        self.articles.push(WikiArticle {
            title: title.into(),
            tags,
            content: content.to_string(),
        });
    }

    pub fn articles(&self) -> &[WikiArticle] {
        &self.articles
    }

    pub fn search_by_tag(&self, tag: &str) -> Vec<&WikiArticle> {
        self.articles
            .iter()
            .filter(|a| a.tags.iter().any(|t| t == tag))
            .collect()
    }

    /// Search title/content substring, case-insensitive.
    pub fn search(&self, query: &str) -> Vec<&WikiArticle> {
        let q = query.to_lowercase();
        self.articles
            .iter()
            .filter(|a| {
                a.title.to_lowercase().contains(&q) || a.content.to_lowercase().contains(&q)
            })
            .collect()
    }

    /// All distinct tags with article counts.
    pub fn tag_cloud(&self) -> Vec<(String, usize)> {
        let mut counts: std::collections::BTreeMap<String, usize> = Default::default();
        for a in &self.articles {
            for t in &a.tags {
                *counts.entry(t.clone()).or_default() += 1;
            }
        }
        counts.into_iter().collect()
    }

    /// Broken wikilinks: [[target]] with no matching title.
    pub fn broken_links(&self) -> Vec<(String, String)> {
        let titles: std::collections::BTreeSet<String> = self
            .articles
            .iter()
            .map(|a| a.title.to_lowercase())
            .collect();
        let mut bad = Vec::new();
        for a in &self.articles {
            for l in extract_wikilinks(&a.content) {
                let key = l.split('|').next().unwrap_or(&l).trim().to_lowercase();
                if !titles.contains(&key) {
                    bad.push((a.title.clone(), l));
                }
            }
        }
        bad
    }

    /// Articles not linked from anywhere (orphans).
    pub fn orphans(&self) -> Vec<&WikiArticle> {
        let linked: std::collections::BTreeSet<String> = self
            .articles
            .iter()
            .flat_map(|a| extract_wikilinks(&a.content))
            .map(|l| l.split('|').next().unwrap_or(&l).trim().to_lowercase())
            .collect();
        self.articles
            .iter()
            .filter(|a| !linked.contains(&a.title.to_lowercase()))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_wiki_index_search_aaa() {
        // Arrange
        let mut index = WikiIndex::new();
        index.index_article("Security Model", &["security", "kernel"]);
        index.index_article("Desktop Usability", &["desktop", "ui"]);
        // Act
        let results = index.search_by_tag("security");
        // Assert
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].title, "Security Model");
    }
}

#[cfg(test)]
mod extra_tests {
    use super::*;

    #[test]
    fn wikilinks_and_tags() {
        let mut w = WikiIndex::new();
        w.add_article("Install", "See [[Partitioning]] and #install guide.");
        w.add_article("Partitioning", "Disk layout #advanced");
        assert_eq!(w.articles()[0].tags.len(), 2);
        assert!(w.broken_links().is_empty());
        assert_eq!(w.search_by_tag("install").len(), 1);
        assert_eq!(w.orphans().len(), 1); // Partitioning not linked? actually linked
    }

    #[test]
    fn detects_broken_and_orphans() {
        let mut w = WikiIndex::new();
        w.add_article("A", "links to [[Missing]] only.");
        w.add_article("B", "standalone #x");
        assert_eq!(w.broken_links().len(), 1);
        assert_eq!(w.orphans().len(), 2);
    }
}
