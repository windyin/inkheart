mod config;
mod lookup_map;
mod scheduler;

use std::{
    fs::{self, read_to_string, DirEntry},
    io,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

use firebase_admin_auth_rs::jwk_auth::JwkAuth;

use actix_files::NamedFile;
use actix_web::{
    dev::{Payload, ServiceRequest, ServiceResponse},
    error::ErrorUnauthorized,
    get,
    http::{
        self,
        header::{ContentDisposition, ContentType, DispositionParam, DispositionType},
        StatusCode,
    },
    post,
    web::{self},
    App, Error, FromRequest, HttpRequest, HttpResponse, HttpServer, Responder,
};
use futures_util::future::{err, ok, Ready};

use config::Config;
use lookup_map::{LookupMap, SafeItemRecord};
use scheduler::start_schedule;
use serde::{Deserialize, Serialize};

use crate::lookup_map::hash_string;

pub struct AppData {
    lookup_table: LookupMap,
    media_root: String,
    cover_root: String,
    auth: JwkAuth,
    whitelisted: String,
}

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

fn get_token_from_header(header: &str) -> Option<String> {
    let prefix_len = "Bearer ".len();

    match header.len() {
        l if l < prefix_len => None,
        _ => Some(header[prefix_len..].to_string()),
    }
}

impl FromRequest for RequestUser {
    type Error = Error;
    type Future = Ready<Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, _: &mut Payload) -> Self::Future {
        let token = match req.headers().get("Authorization") {
            Some(auth_header) => match auth_header.to_str() {
                Ok(v) => get_token_from_header(v),
                _ => return err(ErrorUnauthorized("Could not parse auth header")),
            },
            _ => return err(ErrorUnauthorized("Could not parse auth header")),
        };
        if token.is_none() {
            return err(ErrorUnauthorized("Could not parse auth header"));
        }
        let _token = token.unwrap();

        // let jwk_auth = req.app_data::<Data<JwkAuth>>().expect("Could not get JwkAuth");
        let data = req
            .app_data::<web::Data<Arc<Mutex<AppData>>>>()
            .unwrap()
            .clone();
        let data = data.lock().map_err(|e| io::ErrorKind::Other).unwrap();
        let whitelisted = &data.whitelisted;
        let jwk_auth = &data.auth;
        let token_data = jwk_auth.verify(&_token);
        match token_data {
            Some(data) => {
                //println!("data.claims.sub: {}", data.claims.sub);
                match data.claims.sub == whitelisted.clone() {
                    true => ok(RequestUser {
                        uid: data.claims.sub,
                    }),
                    false => err(ErrorUnauthorized("user not whitelisted")),
                }
            }
            _ => err(ErrorUnauthorized("verification failed")),
        }
    }
}

#[derive(Deserialize, Serialize, Debug)]
pub struct RequestUser {
    pub uid: String,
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
    user: RequestUser,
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
    user: RequestUser,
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
    user: RequestUser,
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
async fn mediaroot(
    data: web::Data<Arc<Mutex<AppData>>>,
    user: RequestUser,
) -> io::Result<impl Responder> {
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

async fn index(data: web::Data<Arc<Mutex<AppData>>>) -> io::Result<impl Responder> {
    /*let html = "<!DOCTYPE html>
    <html lang=\"en\">
      <head>
        <meta charset=\"UTF-8\" />
        <link rel=\"icon\" type=\"image/svg+xml\" href=\"/bookmark.svg\" />
        <meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0\" />
        <meta property=\"og:title\" content=\"Inkheart\" />
        <meta property=\"og:image\" content=\"/meta.jpg\" />
        <title>Inkheart</title>
      </head>
      <body>
        <div id=\"app\"></div>
        <script type=\"module\" src=\"/src/main.ts\"></script>
      </body>
    </html>";*/

    let html = read_to_string("./public/index.html")?;

    let data = data.clone();
    let mut data = data.lock().map_err(|e| io::ErrorKind::Other)?;
    let id = hash_string(&data.media_root);
    let record = data
        .lookup_table
        .get_map()
        .get(&id)
        .ok_or(io::ErrorKind::NotFound)?;

    // response
    Ok(HttpResponse::build(StatusCode::OK)
        .content_type("text/html; charset=utf-8")
        .body(html))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let config = Config::from_env();

    let auth = JwkAuth::new(config.firebase_project_id.clone()).await;
    let state = Arc::new(Mutex::new(AppData {
        lookup_table: LookupMap::fromDir(&Path::new(&config.media_root.clone())),
        media_root: config.media_root.clone(),
        cover_root: config.cover_root.clone(),
        auth,
        whitelisted: config.whitelisted_id.clone(),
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
                actix_files::Files::new("/assets", "./public/assets")
                    .default_handler(web::get().to(index)),
            )
            .route("/", web::get().to(index))
    })
    .bind((config.bind_addr.clone(), config.bind_port.clone()))?
    .run()
    .await
}

// one possible implementation of walking a directory only visiting file
