use std::{
    path::{Path, PathBuf},
    sync::{Arc, mpsc},
    thread,
};

use tantivy::{IndexWriter, Term, doc};

use crate::{pdfium::bindings::BindingsWrapper, server::state::AppState};

use super::{ChangeTracker, TextSearchIndex, path_facet};

pub enum TextIndexJob {
    IndexPdf {
        doc_id: String,
        title: String,
        cover_name: String,
        file_path: String,
        last_modified: u64,
    },
    RemoveDoc {
        doc_id: String,
    },
    Flush,
    #[allow(dead_code)]
    Shutdown,
}

pub type TextIndexSender = mpsc::Sender<TextIndexJob>;

fn index_pdf(
    doc_id: &str,
    title: &str,
    cover_name: &str,
    file_path: &str,
    last_modified: u64,
    text_index: &TextSearchIndex,
    writer: &mut IndexWriter,
    tracker: &mut ChangeTracker,
    pdfium: &Arc<BindingsWrapper>,
) {
    let term = Term::from_field_text(text_index.doc_id_field, doc_id);
    writer.delete_term(term);

    match extract_pdf_text(pdfium, file_path) {
        Ok(pages) => {
            let page_count = pages.len();
            let mut indexed_pages = 0;
            let facet = path_facet(file_path);

            for (page_num, page) in pages.into_iter().enumerate() {
                if !page.content.trim().is_empty() {
                    writer
                        .add_document(doc!(
                            text_index.doc_id_field => doc_id.to_string(),
                            text_index.page_num_field => (page_num + 1) as u64,
                            text_index.title_field => title.to_string(),
                            text_index.content_field => page.content,
                            text_index.headings_field => page.headings,
                            text_index.bookmarks_field => page.bookmarks,
                            text_index.cover_name_field => cover_name.to_string(),
                            text_index.path_field => facet.clone(),
                        ))
                        .ok();

                    indexed_pages += 1;
                }
            }

            tracker.mark_indexed(doc_id.to_string(), last_modified);
            println!(
                "Text indexed: {} ({}/{} pages)",
                title, indexed_pages, page_count
            );
        }
        Err(e) => {
            eprintln!("Text extraction failed for '{}': {}", file_path, e);
        }
    }
}

pub fn start_text_indexer(
    index_dir: PathBuf,
    config_dir: PathBuf,
    pdfium: Arc<BindingsWrapper>,
    state: AppState,
) -> TextIndexSender {
    let (tx, rx) = mpsc::channel::<TextIndexJob>();

    thread::spawn(move || {
        let text_index = match TextSearchIndex::open_or_create(&index_dir) {
            Ok(idx) => idx,
            Err(e) => {
                eprintln!("Text indexer failed to open index: {}", e);
                return;
            }
        };

        let mut writer = match text_index.index.writer(50_000_000) {
            Ok(w) => w,
            Err(e) => {
                eprintln!("Text indexer failed to create writer: {}", e);
                return;
            }
        };

        let mut tracker = ChangeTracker::load(&config_dir);

        for job in rx {
            match job {
                TextIndexJob::IndexPdf {
                    doc_id,
                    title,
                    cover_name,
                    file_path,
                    last_modified,
                } => {
                    index_pdf(
                        &doc_id,
                        &title,
                        &cover_name,
                        &file_path,
                        last_modified,
                        &text_index,
                        &mut writer,
                        &mut tracker,
                        &pdfium,
                    );

                    if let Err(e) = writer.commit() {
                        eprintln!("Text index commit failed: {}", e);
                    }

                    if let Err(e) = tracker.save() {
                        eprintln!("Failed to save change tracker: {}", e);
                    }

                    let _ = state.increment_text_index_processed();
                }

                TextIndexJob::RemoveDoc { doc_id } => {
                    let term = Term::from_field_text(text_index.doc_id_field, &doc_id);
                    writer.delete_term(term);
                    tracker.remove(&doc_id);
                }

                TextIndexJob::Flush => {
                    let _ = state.set_text_indexer_status(false);
                }

                TextIndexJob::Shutdown => {
                    let _ = writer.commit();
                    let _ = tracker.save();
                    break;
                }
            }
        }

        println!("Text indexer thread exiting");
    });

    tx
}

#[derive(Debug)]
pub struct PageContent {
    pub content: String,
    pub headings: String,
    pub bookmarks: String,
}

fn extract_pdf_text(
    pdfium: &Arc<BindingsWrapper>,
    file_path: &str,
) -> Result<Vec<PageContent>, String> {
    let path = Path::new(file_path);

    if !path.exists() {
        return Err(format!("File not found: {}", file_path));
    }

    pdfium.with_pdfium(|p| -> Result<Vec<PageContent>, String> {
        let document = p
            .load_pdf_from_file(path, None)
            .map_err(|e| format!("Failed to load PDF '{}': {:?}", file_path, e))?;

        let bookmarks_by_page = collect_bookmarks_by_page(&document);

        let mut pages = Vec::new();

        for (page_idx, page) in document.pages().iter().enumerate() {
            let text = page
                .text()
                .map_err(|e| format!("Failed to get text from page: {:?}", e))?
                .all();

            let headings = detect_headings(&text);
            let bookmarks = bookmarks_by_page
                .get(&(page_idx as i32))
                .map(|titles| titles.join("\n"))
                .unwrap_or_default();

            pages.push(PageContent {
                content: text,
                headings,
                bookmarks,
            });
        }

        Ok(pages)
    })
}

/// Walks the PDF outline and returns a map of page index to bookmark titles pointing at that page.
fn collect_bookmarks_by_page(
    document: &pdfium_render::prelude::PdfDocument,
) -> std::collections::HashMap<i32, Vec<String>> {
    let mut map: std::collections::HashMap<i32, Vec<String>> = std::collections::HashMap::new();

    for bookmark in document.bookmarks().iter() {
        let title = match bookmark.title() {
            Some(t) if !t.trim().is_empty() => t,
            _ => continue,
        };

        let page_index = match bookmark.destination().and_then(|d| d.page_index().ok()) {
            Some(idx) => idx as i32,
            None => continue,
        };

        map.entry(page_index).or_default().push(title);
    }

    map
}

/// Detects heading-like lines in extracted PDF text and returns them joined by newlines.
/// Heuristic: short, mostly-uppercase lines.
fn detect_headings(text: &str) -> String {
    text.lines()
        .filter(|line| is_heading_like(line))
        .collect::<Vec<_>>()
        .join("\n")
}

fn is_heading_like(line: &str) -> bool {
    let trimmed = line.trim();

    if trimmed.len() < 5 || trimmed.len() > 60 {
        return false;
    }

    let alphabetic: Vec<char> = trimmed.chars().filter(|c| c.is_alphabetic()).collect();

    if alphabetic.len() < 3 {
        return false;
    }

    let uppercase_count = alphabetic.iter().filter(|c| c.is_uppercase()).count();
    let uppercase_ratio = uppercase_count as f32 / alphabetic.len() as f32;

    uppercase_ratio >= 0.7
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pdfium::bindings::init_pdfium;

    #[test]
    fn extract_text_from_valid_pdf() {
        let pdfium = init_pdfium();
        let result = extract_pdf_text(&pdfium, "./test/sample.pdf");

        assert!(result.is_ok(), "Failed to extract text: {:?}", result);

        let pages = result.unwrap();
        assert!(!pages.is_empty(), "Expected at least one page");
    }

    #[test]
    fn extract_text_keeps_line_break_marker() {
        let pdfium = init_pdfium();
        let pages = extract_pdf_text(&pdfium, "./test/hyphenation.pdf").unwrap();

        assert!(pages[0].content.contains("information"));
        assert!(pages[0].content.contains("halforc"));
    }

    #[test]
    fn extract_text_nonexistent_file() {
        let pdfium = init_pdfium();
        let result = extract_pdf_text(&pdfium, "./test/does-not-exist.pdf");

        assert!(result.is_err());
        assert!(result.unwrap_err().contains("File not found"));
    }

    #[test]
    fn extract_text_broken_pdf() {
        let pdfium = init_pdfium();
        let result = extract_pdf_text(&pdfium, "./test/sample-broken.pdf");

        assert!(result.is_err());
    }

    #[test]
    fn heading_detection_all_caps_short_line() {
        assert!(is_heading_like("THE AVOWED"));
        assert!(is_heading_like("KEEPER OF TOMES"));
        assert!(is_heading_like("SAGES AND MASTER SAGES"));
        assert!(is_heading_like("READERS"));
    }

    #[test]
    fn heading_detection_rejects_too_short() {
        assert!(!is_heading_like("DM"));
        assert!(!is_heading_like("PCs"));
        assert!(!is_heading_like(""));
    }

    #[test]
    fn heading_detection_rejects_too_long() {
        let long = "THIS IS A VERY LONG LINE THAT SHOULDN'T REALLY COUNT AS A HEADING BECAUSE IT GOES ON AND ON";
        assert!(!is_heading_like(long));
    }

    #[test]
    fn heading_detection_rejects_lowercase_body_text() {
        assert!(!is_heading_like("The Keeper of Tomes appoints individuals"));
        assert!(!is_heading_like(
            "Roughly three hundred Avowed live in Candle-"
        ));
    }

    #[test]
    fn heading_detection_rejects_mixed_case() {
        assert!(!is_heading_like("Title Case Heading Here"));
    }

    #[test]
    fn heading_detection_extracts_multiple_from_text() {
        let sample = "
No fighting. All arguments must follow the rules.
SAGES AND MASTER SAGES
Candlekeep's resident lore experts are master sages.
THE AVOWED
Roughly three hundred Avowed live in Candlekeep.
KEEPER OF TOMES
The Keeper is the highest-ranking member.
";
        let headings = detect_headings(sample);
        assert!(headings.contains("SAGES AND MASTER SAGES"));
        assert!(headings.contains("THE AVOWED"));
        assert!(headings.contains("KEEPER OF TOMES"));
        assert!(!headings.contains("Roughly three hundred"));
    }

    #[test]
    fn heading_detection_empty_for_no_headings() {
        let sample =
            "Just some normal body text here.\nMore body text on this line.\nNothing all caps.";
        assert_eq!(detect_headings(sample), "");
    }
}
