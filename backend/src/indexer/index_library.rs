use std::{
    path::Path,
    sync::{Arc, Mutex},
};

use pdfium_render::prelude::Pdfium;

use crate::{
    indexer::{pdf_extract::extract_pdf_cover, LookupMap},
    server::state::AppData,
};

pub fn scan_library(state: Arc<Mutex<AppData>>) -> Result<(), String> {
    let mut lookup = None;
    let mut cover_root = String::new();
    println!("Running indexer...");
    if let Ok(data) = state.lock() {
        println!("Update lookup table...");
        let lookup_table = LookupMap::from_dir(Path::new(&data.config.media_root));
        lookup = Some(lookup_table.clone());
        cover_root = data.config.cover_root.clone();

        drop(data);
        println!("Lookup table updated...");
    }

    if let Some(mut lookup) = lookup {
        let pdfium =
            Pdfium::new(Pdfium::bind_to_statically_linked_library().map_err(|e| e.to_string())?);
        for (_, item) in lookup.get_map() {
            if !item.is_dir {
                extract_pdf_cover(&cover_root, &item.cover_name, &item.file_path, &pdfium)?;
            }
        }
    }
    println!("Indexer finished.");
    Ok(())
}
