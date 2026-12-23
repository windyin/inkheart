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
    extract_covers(&mut lookup, &cover_root, &pdfium, cover_width);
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
) {
    let mut failed_pdfs = Vec::new();
    let mut success_count = 0;
    let total_items = lookup.get_map().len();

    for (_, item) in lookup.get_map() {
        if !item.is_dir {
            match extract_pdf_cover(
                &cover_root.to_string(),
                &item.cover_name,
                &item.file_path,
                pdfium.clone(),
                Some(&item.cover_name_legacy),
                cover_width,
            ) {
                Ok(_) => {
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
                    failed_pdfs.push((item.file_path.clone(), e));
                }
            }
        }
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
