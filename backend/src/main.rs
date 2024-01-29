mod config;
mod indexer;
mod server;

use std::{
    path::Path,
    sync::{Arc, Mutex},
};

use config::Config;
use firebase_admin_auth_rs::jwk_auth::JwkAuth;

use indexer::{start_scheduled_indexer, LookupMap};
use server::{start_server, state::AppData};

static_toml::static_toml! {
    #[derive(Debug)]
    static CARGO = include_toml!("Cargo.toml");
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!(
        "Inkheart v{} ({})",
        env!("CARGO_PKG_VERSION"),
        CARGO.metadata.codename
    );

    let config = Config::load_config();

    let auth = match config.firebase_project_id.clone() {
        Some(project_id) => Some(JwkAuth::new(project_id).await),
        None => None,
    };

    let state = Arc::new(Mutex::new(AppData {
        lookup_table: LookupMap::from_dir(&Path::new(&config.media_root.clone())),
        config,
        auth,
    }));

    match start_scheduled_indexer(&state) {
        Ok(_) => (),
        Err(e) => println!("Failed to start scan scheduler: {}", e.to_string()),
    };

    start_server(&state).await
}

// one possible implementation of walking a directory only visiting file
