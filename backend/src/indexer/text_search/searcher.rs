use std::collections::HashMap;

use serde::Serialize;
use tantivy::{TantivyDocument, collector::TopDocs, query::QueryParser, schema::document::Value};

use super::TextSearchIndex;

#[derive(Clone, Serialize, Debug)]
pub struct FullTextResult {
    pub doc_id: String,
    pub page_num: u64,
    pub title: String,
    pub cover_name: String,
    pub match_count: usize,
}

impl TextSearchIndex {
    pub fn search(&self, query_str: &str, limit: usize) -> Result<Vec<FullTextResult>, String> {
        if query_str.trim().is_empty() {
            return Ok(Vec::new());
        }

        let searcher = self.reader.searcher();

        let mut query_parser = QueryParser::for_index(
            &self.index,
            vec![
                self.content_field,
                self.headings_field,
                self.bookmarks_field,
                self.title_field,
            ],
        );

        // Bookmaks gets the highest boost since they are explicitly created by users to point to important sections.
        // Headings are detected from body text using heuristics.
        query_parser.set_field_boost(self.bookmarks_field, 10.0);
        query_parser.set_field_boost(self.headings_field, 5.0);

        let query = query_parser
            .parse_query(query_str)
            .map_err(|e| format!("Failed to parse query: {}", e))?;

        let top_docs = searcher
            .search(&query, &TopDocs::with_limit(limit * 5).order_by_score())
            .map_err(|e| format!("Search failed: {}", e))?;

        let mut best_per_doc: HashMap<String, (f32, usize, FullTextResult)> = HashMap::new();

        for (score, doc_address) in top_docs {
            let doc: TantivyDocument = searcher
                .doc(doc_address)
                .map_err(|e| format!("Failed to retrieve document: {}", e))?;

            let doc_id = doc
                .get_first(self.doc_id_field)
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();

            let page_num = doc
                .get_first(self.page_num_field)
                .and_then(|v| v.as_u64())
                .unwrap_or(0);

            let title = doc
                .get_first(self.title_field)
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();

            let cover_name = doc
                .get_first(self.cover_name_field)
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();

            let result = FullTextResult {
                doc_id: doc_id.clone(),
                page_num,
                title,
                cover_name,
                match_count: 1,
            };

            best_per_doc
                .entry(doc_id)
                .and_modify(|(best_score, count, best_result)| {
                    *count += 1;

                    if score > *best_score {
                        *best_score = score;
                        *best_result = result.clone();
                    }
                })
                .or_insert((score, 1, result));
        }

        let mut results: Vec<(f32, FullTextResult)> = best_per_doc
            .into_values()
            .map(|(score, count, mut result)| {
                result.match_count = count;
                (score, result)
            })
            .collect();

        results.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        results.truncate(limit);

        Ok(results.into_iter().map(|(_, r)| r).collect())
    }
}

#[cfg(test)]
mod tests {
    use tantivy::{Term, doc};
    use tempfile::TempDir;

    use super::*;
    use crate::indexer::text_search::TextSearchIndex;

    fn create_test_index() -> (TempDir, TextSearchIndex) {
        let tmp = TempDir::new().unwrap();
        let index = TextSearchIndex::open_or_create(tmp.path()).unwrap();
        (tmp, index)
    }

    fn add_page(
        index: &TextSearchIndex,
        writer: &mut tantivy::IndexWriter,
        doc_id: &str,
        page_num: u64,
        title: &str,
        content: &str,
        cover_name: &str,
    ) {
        add_page_with_fields(
            index, writer, doc_id, page_num, title, content, "", "", cover_name,
        );
    }

    fn add_page_with_headings(
        index: &TextSearchIndex,
        writer: &mut tantivy::IndexWriter,
        doc_id: &str,
        page_num: u64,
        title: &str,
        content: &str,
        headings: &str,
        cover_name: &str,
    ) {
        add_page_with_fields(
            index, writer, doc_id, page_num, title, content, headings, "", cover_name,
        );
    }

    fn add_page_with_fields(
        index: &TextSearchIndex,
        writer: &mut tantivy::IndexWriter,
        doc_id: &str,
        page_num: u64,
        title: &str,
        content: &str,
        headings: &str,
        bookmarks: &str,
        cover_name: &str,
    ) {
        writer
            .add_document(doc!(
                index.doc_id_field => doc_id.to_string(),
                index.page_num_field => page_num,
                index.title_field => title.to_string(),
                index.content_field => content.to_string(),
                index.headings_field => headings.to_string(),
                index.bookmarks_field => bookmarks.to_string(),
                index.cover_name_field => cover_name.to_string(),
            ))
            .unwrap();
    }

    #[test]
    fn search_finds_indexed_document() {
        let (_tmp, index) = create_test_index();
        let mut writer = index.index.writer(15_000_000).unwrap();

        add_page(
            &index,
            &mut writer,
            "doc1",
            3,
            "My Book",
            "dragons and goblins attack the village",
            "cover.jpg",
        );
        writer.commit().unwrap();
        index.reader.reload().unwrap();

        let results = index.search("dragons", 10).unwrap();

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].doc_id, "doc1");
        assert_eq!(results[0].page_num, 3);
        assert_eq!(results[0].title, "My Book");
        assert_eq!(results[0].cover_name, "cover.jpg");
        assert_eq!(results[0].match_count, 1);
    }

    #[test]
    fn search_nonexistent_term_returns_empty() {
        let (_tmp, index) = create_test_index();
        let mut writer = index.index.writer(15_000_000).unwrap();

        add_page(
            &index,
            &mut writer,
            "doc1",
            1,
            "My Book",
            "some content here",
            "cover.jpg",
        );
        writer.commit().unwrap();
        index.reader.reload().unwrap();

        let results = index.search("nonexistent", 10).unwrap();

        assert!(results.is_empty());
    }

    #[test]
    fn search_empty_query_returns_empty() {
        let (_tmp, index) = create_test_index();
        let mut writer = index.index.writer(15_000_000).unwrap();

        add_page(
            &index,
            &mut writer,
            "doc1",
            1,
            "My Book",
            "some content",
            "cover.jpg",
        );
        writer.commit().unwrap();
        index.reader.reload().unwrap();

        assert!(index.search("", 10).unwrap().is_empty());
        assert!(index.search("   ", 10).unwrap().is_empty());
    }

    #[test]
    fn search_deduplicates_by_doc_id() {
        let (_tmp, index) = create_test_index();
        let mut writer = index.index.writer(15_000_000).unwrap();

        add_page(
            &index,
            &mut writer,
            "doc1",
            1,
            "My Book",
            "dragons on page one",
            "cover.jpg",
        );
        add_page(
            &index,
            &mut writer,
            "doc1",
            2,
            "My Book",
            "more dragons on page two",
            "cover.jpg",
        );
        add_page(
            &index,
            &mut writer,
            "doc1",
            3,
            "My Book",
            "even more dragons here",
            "cover.jpg",
        );
        writer.commit().unwrap();
        index.reader.reload().unwrap();

        let results = index.search("dragons", 10).unwrap();

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].doc_id, "doc1");
        assert_eq!(results[0].match_count, 3);
    }

    #[test]
    fn search_after_delete_returns_empty() {
        let (_tmp, index) = create_test_index();
        let mut writer = index.index.writer(15_000_000).unwrap();

        add_page(
            &index,
            &mut writer,
            "doc1",
            1,
            "My Book",
            "unique findable content",
            "cover.jpg",
        );
        writer.commit().unwrap();
        index.reader.reload().unwrap();

        assert_eq!(index.search("findable", 10).unwrap().len(), 1);

        let term = Term::from_field_text(index.doc_id_field, "doc1");
        writer.delete_term(term);
        writer.commit().unwrap();
        index.reader.reload().unwrap();

        assert!(index.search("findable", 10).unwrap().is_empty());
    }

    #[test]
    fn search_boosts_heading_matches_above_body_matches() {
        let (_tmp, index) = create_test_index();
        let mut writer = index.index.writer(15_000_000).unwrap();

        // Doc 1: term appears in body multiple times but not in headings
        add_page_with_headings(
            &index,
            &mut writer,
            "doc_body",
            1,
            "Body Doc",
            "the avowed are mentioned. the avowed appear here too. the avowed once more.",
            "SOMETHING ELSE",
            "body.jpg",
        );

        // Doc 2: term appears in a heading and once in body
        add_page_with_headings(
            &index,
            &mut writer,
            "doc_heading",
            1,
            "Heading Doc",
            "the section describes the avowed.",
            "THE AVOWED",
            "heading.jpg",
        );

        writer.commit().unwrap();
        index.reader.reload().unwrap();

        let results = index.search("the avowed", 10).unwrap();

        assert_eq!(results.len(), 2);
        assert_eq!(
            results[0].doc_id, "doc_heading",
            "Document with term in heading should rank first"
        );
        assert_eq!(results[1].doc_id, "doc_body");
    }

    #[test]
    fn search_boosts_bookmark_matches_above_heading_matches() {
        let (_tmp, index) = create_test_index();
        let mut writer = index.index.writer(15_000_000).unwrap();

        // Doc with term only in body
        add_page_with_fields(
            &index,
            &mut writer,
            "doc_body",
            1,
            "Body Doc",
            "candlekeep is mentioned in body text here.",
            "",
            "",
            "body.jpg",
        );

        // Doc with term in heading
        add_page_with_fields(
            &index,
            &mut writer,
            "doc_heading",
            1,
            "Heading Doc",
            "the section talks about it.",
            "CANDLEKEEP",
            "",
            "heading.jpg",
        );

        // Doc with term in bookmark
        add_page_with_fields(
            &index,
            &mut writer,
            "doc_bookmark",
            1,
            "Bookmark Doc",
            "the section talks about it.",
            "",
            "Candlekeep",
            "bookmark.jpg",
        );

        writer.commit().unwrap();
        index.reader.reload().unwrap();

        let results = index.search("candlekeep", 10).unwrap();

        assert_eq!(results.len(), 3);
        assert_eq!(
            results[0].doc_id, "doc_bookmark",
            "Bookmark match should rank first"
        );
        assert_eq!(
            results[1].doc_id, "doc_heading",
            "Heading match should rank second"
        );
        assert_eq!(
            results[2].doc_id, "doc_body",
            "Body-only match should rank last"
        );
    }
}
