use std::{
    fs::{self},
    io,
    path::Path,
    sync::{Arc, Mutex},
};

use actix_web::{http::StatusCode, routes, web, HttpResponse, Responder};

use crate::{indexer::LookupMap, server::state::AppData};

#[routes]
#[get("/reader/{id}")]
#[get("/fullscreen/{id}")]
#[get("/embed/{id}")]
pub async fn multihandler(
    data: web::Data<Arc<Mutex<AppData>>>,
    path: web::Path<String>,
) -> io::Result<impl Responder> {
    let id = path.into_inner();
    let html = fs::read_to_string("./public/index.html")?;

    //let data = data.clone();

    let mut lookup = None;
    let mut cover_root = String::new();
    if let Ok(data) = data.lock() {
        let lookup_table = LookupMap::from_dir(Path::new(&data.config.media_root));
        lookup = Some(lookup_table.clone());
        cover_root = data.config.cover_root.clone();

        drop(data);
    }

    let mut title = String::new();
    let mut img = String::new();
    if let Some(mut lookup) = lookup {
        let record = lookup.get_map().get(&id).ok_or(io::ErrorKind::NotFound)?;
        title = record.title.clone();

        let cover_file = std::path::Path::new(&cover_root).join(&record.cover_name);
        img = match cover_file.exists() {
            true => Path::new("/cover") // has to be same as endpoint for covers.
                .join(&record.cover_name)
                .to_string_lossy()
                .to_string(),
            false => "/static/inkheart.png".to_string(),
        }
    }

    let hydrated = html.replace("$OGTITLE", &title).replace("$OGIMAGE", &img);

    // response
    Ok(HttpResponse::build(StatusCode::OK)
        .content_type("text/html; charset=utf-8")
        .body(hydrated))
}
