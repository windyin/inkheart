use std::{
    io,
    path::Path,
    sync::{Arc, Mutex},
};

use actix_files::NamedFile;
use actix_web::{get, web};

use crate::server::{state::AppData, utils::get_image_disposition};

#[get("/cover/{filename}")]
pub async fn image(
    data: web::Data<Arc<Mutex<AppData>>>,
    path: web::Path<String>,
) -> io::Result<NamedFile> {
    let filename = path.into_inner();
    let id = filename.split("-").next().unwrap_or("");

    let data = data.clone();
    let mut data = data.lock().map_err(|_e| io::ErrorKind::Other)?;

    let cover_root = data.config.cover_root.clone();
    let record = data
        .lookup_table
        .get_map()
        .get(id)
        .ok_or(io::ErrorKind::NotFound)?;
    Ok(
        NamedFile::open(Path::new(&cover_root).join(&record.cover_name))?
            .set_content_disposition(get_image_disposition(&record.cover_name)),
    )
}
