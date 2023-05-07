use std::{
    io,
    sync::{Arc, Mutex},
};

use firebase_admin_auth_rs::jwk_auth::JwkAuth;

use crate::{config::Config, indexer::LookupMap};

pub struct AppData {
    pub lookup_table: LookupMap,
    pub config: Config,
    pub auth: Option<JwkAuth>,
}

pub fn get_config(state: &Arc<Mutex<AppData>>) -> io::Result<Config> {
    let data = state.clone();

    let data = data.lock().map_err(|_e| io::ErrorKind::Other)?;

    Ok(data.config.clone())
}
