use std::path::Path;

use crate::{
    indexer::{pdf_extract::extract_pdf_cover, LookupMap},
    server::state::AppState,
};

struct IndexerStatusGuard(AppState);

impl Drop for IndexerStatusGuard {
    fn drop(&mut self) {
        let _ = self.0.set_indexer_status(false);
    }
}

pub fn scan_library(state: AppState) -> Result<(), String> {
    // Ensure we only run one indexer at a time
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

    let (mut lookup, cover_root, pdfium, cover_width) = match state.lock() {
        Ok(mut data) => {
            println!("Update lookup table...");

            let lookup_table = LookupMap::from_dir(Path::new(&data.config.media_root));
            let cover_root = data.config.cover_root.clone();
            let cover_width = data.config.cover_width as i32;
            let pdfium = data.pdfium.clone();

            data.lookup_table = lookup_table.clone();

            drop(data);

            println!("Lookup table updated...");
            (lookup_table, cover_root, pdfium, cover_width)
        }
        Err(e) => {
            println!("Failed to acquire lock: {}", e);
            return Ok(()); // Or Err(e.to_string()) if you'd rather treat it as a failure
        }
    };

    for (_, item) in lookup.get_map() {
        if !item.is_dir {
            extract_pdf_cover(
                &cover_root,
                &item.cover_name,
                &item.file_path,
                pdfium.clone(),
                Some(&item.cover_name_legacy),
                cover_width,
            )?;
        }
    }

    drop(guard); // Explicitly reset indexer status here
    println!("Indexer finished.");

    Ok(())
}
