use std::path::Path;

use pdfium_render::prelude::*;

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
