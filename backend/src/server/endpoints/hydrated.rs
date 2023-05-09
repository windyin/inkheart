use std::{
    cmp,
    fs::{self},
    io,
    path::Path,
    sync::{Arc, Mutex},
};

use actix_web::{http::StatusCode, routes, web, HttpResponse, Responder};
use serde::Deserialize;

use crate::{
    indexer::{extract_pdf_thumbnail, LookupMap},
    server::state::AppData,
};

#[derive(Deserialize)]
pub struct Info {
    preview: Option<String>,
    page: Option<u16>,
}

#[routes]
#[get("/reader/{id}")]
#[get("/fullscreen/{id}")]
#[get("/embed/{id}")]
pub async fn multihandler(
    data: web::Data<Arc<Mutex<AppData>>>,
    path: web::Path<String>,
    info: web::Query<Info>,
) -> io::Result<impl Responder> {
    let id = path.into_inner();
    let html = fs::read_to_string("./public/index.html")?;

    //let data = data.clone();

    let mut lookup = None;
    let mut thumbnail_root = String::new();
    if let Ok(data) = data.lock() {
        let lookup_table = LookupMap::from_dir(Path::new(&data.config.media_root));
        lookup = Some(lookup_table.clone());
        thumbnail_root = data.config.thumbnail_root.clone();

        drop(data);
    }

    let mut title = String::new();
    let mut img = String::new();
    if let Some(mut lookup) = lookup {
        let record = lookup.get_map().get(&id).ok_or(io::ErrorKind::NotFound)?;
        title = record.title.clone();

        //let cover_file = std::path::Path::new(&thumbnail_root).join(&record.cover_name);

        let page = info.page.map(|n| cmp::max(n - 1, 0)).unwrap_or(0);

        let filename = extract_pdf_thumbnail(&thumbnail_root, &id, page, &record.file_path)
            .await
            .ok();

        img = match filename {
            Some(f) => {
                format!("/thumbnail/{}", f)
            }
            None => "/static/inkheart.png".to_string(),
        }
    }

    if let Some(preview) = info.preview.clone() {
        title = preview
    }

    let hydrated = html.replace("$OGTITLE", &title).replace("$OGIMAGE", &img);

    // response
    Ok(HttpResponse::build(StatusCode::OK)
        .content_type("text/html; charset=utf-8")
        .body(hydrated))
}
