use std::{path::Path, sync::Arc};

use crate::{
    indexer::{pdf_extract::extract_pdf_cover, text_search::queue_text_indexing, LookupMap},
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
    let config_dir = state.get_config_dir().map_err(|e| e.to_string())?;

    reconcile_pins(&config_dir, &lookup);
    extract_covers(&mut lookup, &cover_root, &pdfium, cover_width);
    queue_text_indexing(&state, &lookup, &config_dir);

    drop(guard);
    println!("Indexer finished.");

    Ok(())
}

fn update_lookup_table(
    state: &AppState,
) -> Result<(LookupMap, String, Arc<BindingsWrapper>, i32), String> {
    let mut data = state
        .lock()
        .map_err(|e| format!("Failed to acquire lock: {}", e))?;

    println!("Update lookup table...");

    let lookup_table = LookupMap::from_dir(Path::new(&data.config.media_root));
    let cover_root = data.config.cover_root.clone();
    let cover_width = data.config.cover_width as i32;
    let pdfium = data.pdfium.clone();

    data.lookup_table = lookup_table.clone();

    drop(data);

    println!("Lookup table updated...");

    Ok((lookup_table, cover_root, pdfium, cover_width))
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
    println!("✓ Successfully processed: {}", success_count);
    println!("✗ Failed: {}", failed_pdfs.len());

    if !failed_pdfs.is_empty() {
        println!("\nFailed PDFs:");

        for (path, error) in &failed_pdfs {
            println!("  - {}: {}", path, error);
        }
    }
}
