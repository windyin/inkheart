// Scheduler, and trait for .seconds(), .minutes(), etc.
use clokwerk::{AsyncScheduler, TimeUnits};
// Import week days and WeekDay
use clokwerk::Interval::*;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use pdfium_render::prelude::*;

use crate::config::{self, Config};
use crate::lookup_map::LookupMap;
use crate::AppData;

pub fn start_schedule(state: Arc<Mutex<AppData>>, config: Config) -> () {
    // Create a new scheduler
    let mut scheduler = AsyncScheduler::new();

    //let s = state.clone();
    // Add some tasks to it
    scheduler.every(10.seconds()).run(move || {
        let s = state.clone();
        let lib_path = config.pdfium_dir.clone();
        async {
            match index_library(s, lib_path) {
                Ok(_) => (),
                Err(e) => println!("{}", e),
            };
        }
    });

    actix_web::rt::spawn(async move {
        actix_web::rt::time::sleep(Duration::from_secs(11)).await;
        scheduler.run_pending().await;
        loop {
            scheduler.run_pending().await;
            actix_web::rt::time::sleep(Duration::from_secs(config.scan_interval)).await;
        }
    });
}

fn index_library(state: Arc<Mutex<AppData>>, lib_path: String) -> Result<(), String> {
    let mut lookup = None;
    let mut cover_root = "".to_string();
    println!("Running indexer...");
    if let Ok(data) = state.lock() {
        println!("Update lookup table...");
        let mut lookup_table = LookupMap::fromDir(Path::new(&data.media_root));
        lookup.insert(lookup_table.clone());
        cover_root = data.cover_root.clone();

        /*let path = Path::new(&lib_path)
            .join(Pdfium::pdfium_platform_library_name_at_path(""))
            .to_string_lossy()
            .to_string();
        println!("pdfium path: {}", path);
        let lib = Pdfium::bind_to_library(path)
            .or_else(|_| Pdfium::bind_to_system_library())
            .map_err(|e| e.to_string())?;*/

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

pub fn extract_pdf_cover(
    cover_path: &String,
    cover_name: &String,
    file_path: &String,
    pdfium: &Pdfium,
) -> Result<(), String> {
    println!("Extracting page from {}", file_path);
    // Check if the cover image already exists in the root dir for covers
    let cover_file = std::path::Path::new(cover_path).join(cover_name);
    if cover_file.exists() {
        println!("{} already exists. Skipping...", cover_name);
        return Ok(()); // Cover image already exists, nothing to do
    }

    let document = pdfium
        .load_pdf_from_file(Path::new(file_path), None)
        .map_err(|e| e.to_string())?;

    // ... set rendering options that will be applied to all pages...

    let render_config = PdfRenderConfig::new()
        .set_target_width(900)
        .set_maximum_height(2000)
        .rotate_if_landscape(PdfBitmapRotation::Degrees90, true);

    let cover = document.pages().first().map_err(|e| e.to_string())?;

    cover
        .render_with_config(&render_config)
        .map_err(|e| e.to_string())?
        .as_image() // Renders this page to an image::DynamicImage...
        .as_rgba8() // ... then converts it to an image::Image...
        .ok_or(PdfiumError::ImageError)
        .map_err(|e| e.to_string())?
        .save_with_format(cover_file, image::ImageFormat::Jpeg) // ... and saves it to a file.
        .map_err(|e| e.to_string())?;

    Ok(())
}
