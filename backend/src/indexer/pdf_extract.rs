use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

use pdfium_render::prelude::*;

use crate::pdfium::bindings::BindingsWrapper;

pub fn extract_pdf_cover(
    cover_path: &String,
    cover_name: &String,
    file_path: &String,
    pdfium: Arc<BindingsWrapper>,
    legacy_cover_name: Option<&String>,
    width: i32,
) -> Result<(), String> {
    let new_cover_file = std::path::Path::new(cover_path).join(cover_name);

    if let Some(legacy_name) = legacy_cover_name {
        let legacy_cover_file = std::path::Path::new(cover_path).join(legacy_name);

        if legacy_cover_file.exists() && legacy_name != cover_name {
            println!("Legacy cover found, renaming to new cover name");
            // Rename (move) legacy cover to new cover name
            std::fs::rename(&legacy_cover_file, &new_cover_file)
                .map_err(|e| format!("Failed to rename legacy cover: {}", e))?;
            return Ok(());
        }
    }

    // If no legacy cover or it does not exist, extract as usual
    extract_pdf_page(file_path, &new_cover_file, 0, width, width * 2, pdfium)?;

    Ok(())
}

pub async fn extract_pdf_thumbnail(
    thumbnail_path: &String,
    id: &String,
    page_index: u16,
    file_path: &String,
    pdfium: Arc<BindingsWrapper>,
    width: i32,
) -> Result<String, String> {
    // Check if the thumbnail image already exists in the root dir for covers
    let filename = format!("{id}-{page_index}.jpg");
    let cover_file = std::path::Path::new(thumbnail_path).join(&filename);
    println!("Extracting thumbnail");

    extract_pdf_page(file_path, &cover_file, page_index, width, width * 2, pdfium)?;

    Ok(filename)
}

fn extract_pdf_page(
    file_path: &String,
    output: &PathBuf,
    page_index: u16,
    width: i32,
    height: i32,
    pdfium: Arc<BindingsWrapper>,
) -> Result<(), String> {
    // Check if the cover image already exists in the root dir for covers
    if output.exists() {
        return Ok(());
    }

    println!("Extracting page from {}", file_path);

    let document = pdfium
        .0
        .load_pdf_from_file(Path::new(file_path), None)
        .map_err(|e| e.to_string())?;

    // ... set rendering options that will be applied to all pages...

    let render_config = PdfRenderConfig::new()
        .set_target_width(width)
        .set_maximum_height(height)
        .rotate_if_landscape(PdfPageRenderRotation::Degrees90, true);

    let page = document
        .pages()
        .get(page_index)
        .map_err(|e| e.to_string())?;

    page.render_with_config(&render_config)
        .map_err(|e| e.to_string())?
        .as_image() // Renders this page to an image::DynamicImage...
        .as_rgba8() // ... then converts it to an image::Image...
        .ok_or(PdfiumError::ImageError)
        .map_err(|e| e.to_string())?
        .save_with_format(output, image::ImageFormat::Jpeg) // ... and saves it to a file.
        .map_err(|e| e.to_string())?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use crate::pdfium::bindings::init_pdfium;

    use super::*;

    #[test]
    fn pdfium_extract() {
        let pdfium = init_pdfium();
        let result = extract_pdf_cover(
            &"./test".to_string(),
            &"sample.jpg".to_string(),
            &"./test/sample.pdf".to_string(),
            pdfium,
            None,
            900,
        );
        assert!(result.is_ok(), "Failed to extract pdf cover! {:?}", result);
        fs::remove_file(Path::new("./test/sample.jpg")).ok();
    }

    #[test]
    fn legacy_cover_migration() {
        let pdfium = init_pdfium();

        let cover_path = "./test";
        let legacy_cover = "legacy-sample.jpg";
        let new_cover = "sample.jpg";

        let legacy_cover_path = Path::new(cover_path).join(legacy_cover);
        let new_cover_path = Path::new(cover_path).join(new_cover);

        // Ensure clean state before test
        if legacy_cover_path.exists() {
            fs::remove_file(&legacy_cover_path).unwrap();
        }
        if new_cover_path.exists() {
            fs::remove_file(&new_cover_path).unwrap();
        }

        // Create dummy legacy cover file
        fs::write(&legacy_cover_path, b"dummy legacy content").unwrap();

        // Call extract_pdf_cover with legacy_cover_name set
        let result = extract_pdf_cover(
            &cover_path.to_string(),
            &new_cover.to_string(),
            &format!("{}/sample.pdf", cover_path),
            pdfium,
            Some(&legacy_cover.to_string()),
            900,
        );
        assert!(result.is_ok(), "Legacy migration failed: {:?}", result);

        // Legacy file should be gone (renamed)
        assert!(!legacy_cover_path.exists(), "Legacy cover was not renamed");

        // New cover file should exist
        assert!(
            new_cover_path.exists(),
            "New cover file missing after migration"
        );

        // Cleanup
        fs::remove_file(&new_cover_path).ok();
    }
}
