use std::{collections::HashMap, path::Path, sync::Arc};

use crate::{
    indexer::{
        LookupMap,
        pdf_extract::{count_pdf_pages, extract_pdf_cover},
        text_search::queue_text_indexing,
    },
    pdfium::bindings::BindingsWrapper,
    server::state::AppState,
    user_settings::PinConfig,
};

struct IndexerStatusGuard(AppState);

impl Drop for IndexerStatusGuard {
    fn drop(&mut self) {
        let _ = self.0.set_indexer_status(false);
    }
}

pub fn scan_library(state: AppState) -> Result<(), String> {
    {
        let mut data = state
            .lock()
            .map_err(|e| format!("Failed to lock state: {}", e))?;

        if data.is_indexer_running {
            println!("Indexer already running; skipping this scan.");
            return Ok(());
        }

        data.is_indexer_running = true;
    }

    let guard = IndexerStatusGuard(state.clone());

    println!("Running indexer...");

    let (mut lookup, cover_root, pdfium, cover_width) = update_lookup_table(&state)?;
    let config = state.get_config().map_err(|e| e.to_string())?;

    reconcile_pins(&config.config_dir, &lookup);
    load_lazy_page_counts(&mut lookup, &config.config_dir);
    extract_covers(&mut lookup, &cover_root, &pdfium, cover_width, &config.config_dir);
    if config.page_count_enabled {
        fill_page_counts(&mut lookup, &pdfium);
    } else {
        println!("Page counting disabled by configuration; skipping.");
    }
    queue_text_indexing(&state, &lookup, &config.config_dir);

    if config.index_snapshot_enabled
        && let Err(e) = lookup.save_snapshot(&config.config_dir, &config.media_root)
    {
        eprintln!("Failed to save index snapshot: {}", e);
    }

    if let Err(e) = state.set_lookup(lookup) {
        eprintln!("Failed to save lookup table: {}", e);
    }

    drop(guard);
    println!("Indexer finished.");

    Ok(())
}

fn update_lookup_table(
    state: &AppState,
) -> Result<(LookupMap, String, Arc<BindingsWrapper>, i32), String> {
    let config = state
        .get_config()
        .map_err(|e| format!("Failed to acquire lock: {}", e))?;
    let pdfium = state
        .get_pdfium()
        .map_err(|e| format!("Failed to acquire lock: {}", e))?;
    let previous = state
        .get_lookup()
        .map_err(|e| format!("Failed to acquire lock: {}", e))?;

    println!("Update lookup table...");

    let mut lookup_table = LookupMap::from_dir(Path::new(&config.media_root));

    reuse_page_counts(&mut lookup_table, &previous);
    copy_page_counts_to_children(&mut lookup_table);

    state
        .set_lookup(lookup_table.clone())
        .map_err(|e| format!("Failed to acquire lock: {}", e))?;

    println!("Lookup table updated...");

    Ok((
        lookup_table,
        config.cover_root,
        pdfium,
        config.cover_width as i32,
    ))
}

fn reconcile_pins(config_dir: &str, lookup: &LookupMap) {
    println!("Reconciling pinned folders...");

    match PinConfig::load(config_dir) {
        Ok(mut pins) => {
            pins.reconcile_with_index(lookup);

            if let Err(e) = pins.save(config_dir) {
                eprintln!("Failed to save pins after reconciliation: {}", e);
            } else {
                println!("Pinned folders reconciled");
            }
        }
        Err(e) => {
            eprintln!("Failed to load pins for reconciliation: {}", e);
        }
    }
}

fn extract_covers(
    lookup: &mut LookupMap,
    cover_root: &str,
    pdfium: &Arc<BindingsWrapper>,
    cover_width: i32,
    config_dir: &str,
) {
    // Skip files whose cover extraction already failed at the same
    // modification time; retry only when the file changes. Without
    // this, a corrupt PDF is reopened on every scan.
    let failures_path = Path::new(config_dir).join("cover_failures.json");
    let mut failures: HashMap<String, u64> = std::fs::read_to_string(&failures_path)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    let mut skipped = 0;
    let mut failed_pdfs = Vec::new();
    let mut success_count = 0;
    let total_items = lookup.get_map().len();

    let mut cover_pages: Vec<(String, u32)> = Vec::new();
    for (id, item) in lookup.get_map() {
        if !item.is_dir {
            if failures.get(id) == Some(&item.last_modified) {
                skipped += 1;
                continue;
            }
            match extract_pdf_cover(
                &cover_root.to_string(),
                &item.cover_name,
                &item.file_path,
                pdfium.clone(),
                Some(&item.cover_name_legacy),
                cover_width,
            ) {
                Ok(pages) => {
                    failures.remove(id);
                    if let Some(pages) = pages {
                        cover_pages.push((id.clone(), pages));
                    }
                    success_count += 1;

                    if success_count % 10 == 0 {
                        println!(
                            "Progress: {}/{} covers extracted",
                            success_count, total_items
                        );
                    }
                }
                Err(e) => {
                    eprintln!("Failed to extract cover from '{}': {}", item.file_path, e);
                    failures.insert(id.clone(), item.last_modified);
                    failed_pdfs.push((item.file_path.clone(), e));
                }
            }
        }
    }

    for (id, pages) in cover_pages {
        if let Some(item) = lookup.get_map().get_mut(&id) {
            item.pages = Some(pages);
        }
    }
    copy_page_counts_to_children(lookup);

    if skipped > 0 {
        println!("Skipped {} previously failed covers.", skipped);
    }
    if let Ok(text) = serde_json::to_string(&failures) {
        let _ = std::fs::write(&failures_path, text);
    }

    println!("\n=== Indexer Results ===");
    println!("Successfully processed: {} documents", success_count);
    println!("Failed: {} documents", failed_pdfs.len());

    if !failed_pdfs.is_empty() {
        println!("\nFailed documents:");

        for (path, error) in &failed_pdfs {
            println!("  - {}: {}", path, error);
        }
    }
}

// Get page counts for basic metadata.
fn fill_page_counts(lookup: &mut LookupMap, pdfium: &Arc<BindingsWrapper>) {
    for (_, item) in lookup.get_map().iter_mut() {
        if item.is_dir || item.pages.is_some() {
            continue;
        }

        match count_pdf_pages(&item.file_path, pdfium.clone()) {
            Ok(pages) => {
                item.pages = Some(pages);
            }
            Err(e) => {
                eprintln!("Failed to count pages for '{}': {}", item.file_path, e);
            }
        }
    }

    copy_page_counts_to_children(lookup);
}

fn reuse_page_counts(lookup: &mut LookupMap, previous: &LookupMap) {
    let previous = previous.get_map_ref();

    for (id, item) in lookup.get_map().iter_mut() {
        if item.is_dir {
            continue;
        }

        if let Some(record) = previous.get(id)
            && record.last_modified == item.last_modified
        {
            item.pages = record.pages;
        }
    }
}

fn copy_page_counts_to_children(lookup: &mut LookupMap) {
    let counts: HashMap<String, u32> = lookup
        .get_map_ref()
        .iter()
        .filter(|(_, item)| !item.is_dir)
        .filter_map(|(id, item)| item.pages.map(|pages| (id.clone(), pages)))
        .collect();

    for (_, item) in lookup.get_map().iter_mut() {
        if !item.is_dir {
            continue;
        }

        for child in item.children.iter_mut() {
            if let Some(pages) = counts.get(&child.id) {
                child.pages = Some(*pages);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    fn library() -> (TempDir, LookupMap) {
        let tmp = TempDir::new().unwrap();
        fs::create_dir(tmp.path().join("shelf")).unwrap();
        fs::write(tmp.path().join("shelf").join("a.pdf"), b"").unwrap();
        fs::write(tmp.path().join("shelf").join("b.pdf"), b"").unwrap();

        let lookup = LookupMap::from_dir(tmp.path());

        (tmp, lookup)
    }

    fn id_of(lookup: &LookupMap, filename: &str) -> String {
        lookup
            .get_map_ref()
            .values()
            .find(|item| item.filename == filename)
            .unwrap()
            .id
            .clone()
    }

    fn pages_of(lookup: &LookupMap, filename: &str) -> Option<u32> {
        let id = id_of(lookup, filename);

        lookup.get_map_ref().get(&id).unwrap().pages
    }

    #[test]
    fn reuses_count_for_unchanged_file() {
        let (_tmp, mut lookup) = library();
        let mut previous = lookup.clone();
        let id = id_of(&previous, "a.pdf");
        previous.get_map().get_mut(&id).unwrap().pages = Some(12);

        reuse_page_counts(&mut lookup, &previous);

        assert_eq!(pages_of(&lookup, "a.pdf"), Some(12));
        assert_eq!(pages_of(&lookup, "b.pdf"), None);
    }

    #[test]
    fn skips_count_for_changed_file() {
        let (_tmp, mut lookup) = library();
        let mut previous = lookup.clone();
        let id = id_of(&previous, "a.pdf");
        let record = previous.get_map().get_mut(&id).unwrap();
        record.pages = Some(12);
        record.last_modified += 1;

        reuse_page_counts(&mut lookup, &previous);

        assert_eq!(pages_of(&lookup, "a.pdf"), None);
    }

    #[test]
    fn skips_count_for_new_file() {
        let (_tmp, mut lookup) = library();
        let mut previous = lookup.clone();
        let id = id_of(&previous, "a.pdf");
        previous.get_map().remove(&id);

        reuse_page_counts(&mut lookup, &previous);

        assert_eq!(pages_of(&lookup, "a.pdf"), None);
    }

    #[test]
    fn keeps_failed_count_missing() {
        let (_tmp, mut lookup) = library();
        let previous = lookup.clone();

        reuse_page_counts(&mut lookup, &previous);

        assert_eq!(pages_of(&lookup, "a.pdf"), None);
    }

    #[test]
    fn copies_reused_counts_to_children() {
        let (_tmp, mut lookup) = library();
        let mut previous = lookup.clone();
        let id = id_of(&previous, "a.pdf");
        previous.get_map().get_mut(&id).unwrap().pages = Some(12);

        reuse_page_counts(&mut lookup, &previous);
        copy_page_counts_to_children(&mut lookup);

        let shelf = id_of(&lookup, "shelf");
        let children = &lookup.get_map_ref().get(&shelf).unwrap().children;
        let a = children.iter().find(|child| child.id == id).unwrap();
        let b = children
            .iter()
            .find(|child| child.filename == "b.pdf")
            .unwrap();

        assert_eq!(a.pages, Some(12));
        assert_eq!(b.pages, None);
    }
}

/// Page counts captured lazily when a document was opened for a
/// thumbnail (reader preview) are stored in page_counts.json in the
/// config dir; merge them here so they survive restarts via snapshot.
fn load_lazy_page_counts(lookup: &mut LookupMap, config_dir: &str) {
    let path = Path::new(config_dir).join("page_counts.json");
    let Ok(text) = std::fs::read_to_string(&path) else { return };
    let Ok(map) = serde_json::from_str::<HashMap<String, u32>>(&text) else { return };
    let mut merged = 0;
    for (id, pages) in map {
        if let Some(item) = lookup.get_map().get_mut(&id)
            && item.pages.is_none()
        {
            item.pages = Some(pages);
            merged += 1;
        }
    }
    if merged > 0 {
        println!("Merged {} lazily captured page counts.", merged);
        copy_page_counts_to_children(lookup);
    }
}
