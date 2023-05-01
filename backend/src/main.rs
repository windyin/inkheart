mod config;
mod lookup_map;
mod scheduler;

use std::{
    fs::{self, DirEntry},
    io,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

pub struct AppData {
    lookup_table: LookupMap,
    media_root: String,
    cover_root: String,
}

#[derive(Serialize)]
struct NullResponse {}

use actix_files::NamedFile;
use actix_web::{
    dev::{ServiceRequest, ServiceResponse},
    get,
    http::{
        self,
        header::{ContentDisposition, ContentType, DispositionParam, DispositionType},
    },
    post, web, App, HttpRequest, HttpResponse, HttpServer, Responder,
};

use config::Config;
use lookup_map::{LookupMap, SafeItemRecord};
use scheduler::start_schedule;
use serde::Serialize;

use crate::lookup_map::hash_string;

pub fn get_pdf_disposition(filename: &String) -> ContentDisposition {
    let mut params = vec![];
    params.push(DispositionParam::Filename(filename.clone()));
    ContentDisposition {
        disposition: DispositionType::Inline,
        parameters: params,
    }
}

pub fn get_image_disposition(filename: &String) -> ContentDisposition {
    let mut params = vec![];
    params.push(DispositionParam::Filename(filename.clone()));
    ContentDisposition {
        disposition: DispositionType::Inline,
        parameters: params,
    }
}

#[get("/cover/{filename}")]
async fn image(
    data: web::Data<Arc<Mutex<AppData>>>,
    path: web::Path<(String)>,
) -> io::Result<NamedFile> {
    let (filename) = path.into_inner();
    let id = filename.split("-").next().unwrap_or("");
    let data = data.clone();
    let mut data = data.lock().map_err(|e| io::ErrorKind::Other)?;
    let cover_root = data.cover_root.clone();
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

#[get("/file/{id}/{filename}")]
async fn file_with_name(
    data: web::Data<Arc<Mutex<AppData>>>,
    path: web::Path<(String, String)>,
) -> io::Result<NamedFile> {
    let (id, _filename) = path.into_inner();
    let data = data.clone();
    let mut data = data.lock().map_err(|e| io::ErrorKind::Other)?;
    let record = data
        .lookup_table
        .get_map()
        .get(&id)
        .ok_or(io::ErrorKind::NotFound)?;

    Ok(NamedFile::open(Path::new(&record.file_path))?
        .set_content_disposition(get_pdf_disposition(&record.filename)))
}

#[get("/file/{id}")]
async fn file(
    data: web::Data<Arc<Mutex<AppData>>>,
    path: web::Path<(String)>,
) -> io::Result<NamedFile> {
    let (id) = path.into_inner();
    let data = data.clone();
    let mut data = data.lock().map_err(|e| io::ErrorKind::Other)?;
    let record = data
        .lookup_table
        .get_map()
        .get(&id)
        .ok_or(io::ErrorKind::NotFound)?;

    Ok(NamedFile::open(Path::new(&record.file_path))?
        .set_content_disposition(get_pdf_disposition(&record.filename)))
}

#[get("/item/{id}")]
async fn item(
    data: web::Data<Arc<Mutex<AppData>>>,
    path: web::Path<(String)>,
) -> io::Result<impl Responder> {
    let (id) = path.into_inner();
    let data = data.clone();
    let mut data = data.lock().map_err(|e| io::ErrorKind::Other)?;
    let record = data
        .lookup_table
        .get_map()
        .get(&id)
        .ok_or(io::ErrorKind::NotFound)?;

    Ok(web::Json(SafeItemRecord::from_item_record(record.clone())))
}

#[get("/mediaroot")]
async fn mediaroot(data: web::Data<Arc<Mutex<AppData>>>) -> io::Result<impl Responder> {
    let data = data.clone();
    let mut data = data.lock().map_err(|e| io::ErrorKind::Other)?;
    let id = hash_string(&data.media_root);
    let record = data
        .lookup_table
        .get_map()
        .get(&id)
        .ok_or(io::ErrorKind::NotFound)?;

    Ok(web::Json(SafeItemRecord::from_item_record(record.clone())))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let config = Config::from_env();
    let state = Arc::new(Mutex::new(AppData {
        lookup_table: LookupMap::fromDir(&Path::new(&config.media_root.clone())),
        media_root: config.media_root.clone(),
        cover_root: config.cover_root.clone(),
    }));

    start_schedule(state.clone(), config.clone());

    println!("Server started");

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(state.clone()))
            .service(mediaroot)
            .service(item)
            .service(file)
            .service(file_with_name)
            .service(image)
            .service(
                actix_files::Files::new("/", "./public")
                    .show_files_listing()
                    .index_file("index.html")
                    .default_handler(|req: ServiceRequest| {
                        let (http_req, _payload) = req.into_parts();

                        async {
                            let response = actix_files::NamedFile::open("./public/index.html")
                                .unwrap()
                                .into_response(&http_req);
                            Ok(ServiceResponse::new(http_req, response))
                        }
                    }),
            )
    })
    .bind((config.bind_addr.clone(), config.bind_port.clone()))?
    .run()
    .await
}

// one possible implementation of walking a directory only visiting file
