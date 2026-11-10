mod config;
mod indexer;
mod pdfium;
mod server;
mod telemetry;
mod user_settings;

use std::{path::Path, sync::Arc};

use config::Config;
use firebase_admin_auth_rs::jwk_auth::JwkAuth;

use indexer::{start_scheduled_indexer, text_search, LookupMap};
use server::{start_server, state::AppData};

use crate::{pdfium::bindings::init_pdfium, server::state::AppState};

/* import version data from build script artifact */
/* literally just testing cache hit or not */
include!(concat!(env!("OUT_DIR"), "/version.rs"));

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("Inkheart v{} ({})", VERSION, CODENAME);

    let config = Config::load_config();
    let pdfium = init_pdfium();

    let auth = match config.firebase_project_id.clone() {
        Some(project_id) => Some(JwkAuth::new(project_id).await),
        None => None,
    };

    let snapshot = if config.index_snapshot_enabled {
        LookupMap::load_snapshot(&config.config_dir, &config.media_root)
    } else {
        None
    };

    let lookup_table =
        snapshot.unwrap_or_else(|| LookupMap::from_dir(Path::new(&config.media_root)));

    let state = AppState::new(AppData {
        lookup_table: Arc::new(lookup_table),
        config: config.clone(),
        auth,
        pdfium: pdfium.clone(),
        is_indexer_running: false,
        text_index: None,
        text_index_sender: None,
        is_text_indexer_running: false,
        text_index_total: 0,
        text_index_processed: 0,
    });

    let text_search = text_search::init_text_search(&config, pdfium, &state)?;

    if let Some(text_index) = text_search.text_index {
        let mut data = state.lock().map_err(|_| std::io::ErrorKind::Other)?;
        data.text_index = Some(text_index);
    }

    match start_scheduled_indexer(&state) {
        Ok(_) => (),
        Err(e) => println!("Failed to start scan scheduler: {}", e.to_string()),
    };

    start_server(&state).await
}
