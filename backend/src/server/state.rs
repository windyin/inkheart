use std::{
    io,
    ops::Deref,
    path::Path,
    sync::{Arc, Mutex},
};

use firebase_admin_auth_rs::jwk_auth::JwkAuth;

use crate::{
    config::Config, indexer::LookupMap, pdfium::bindings::BindingsWrapper,
    user_settings::UserSettings,
};

pub struct AppData {
    pub lookup_table: LookupMap,
    pub config: Config,
    pub auth: Option<JwkAuth>,
    pub pdfium: Arc<BindingsWrapper>,
    pub is_indexer_running: bool,
}

#[derive(Clone)]
pub struct AppState(pub Arc<Mutex<AppData>>);

impl AppState {
    pub fn new(app_data: AppData) -> Self {
        AppState(Arc::new(Mutex::new(app_data)))
    }

    pub fn get_config(&self) -> io::Result<Config> {
        let data = self.0.lock().map_err(|_| io::ErrorKind::Other)?;
        Ok(data.config.clone())
    }

    pub fn get_user_settings(&self) -> io::Result<UserSettings> {
        let config_dir = self.get_config_dir()?;

        UserSettings::load(&config_dir)
    }

    pub fn save_user_settings(&self, settings: &UserSettings) -> io::Result<()> {
        let config_dir = self.get_config_dir()?;

        settings.save(&config_dir)
    }

    pub fn get_pdfium(&self) -> io::Result<Arc<BindingsWrapper>> {
        let data = self.0.lock().map_err(|_| io::ErrorKind::Other)?;
        Ok(data.pdfium.clone())
    }

    pub fn get_indexer_status(&self) -> io::Result<bool> {
        let data = self.0.lock().map_err(|_| io::ErrorKind::Other)?;
        Ok(data.is_indexer_running)
    }

    pub fn set_indexer_status(&self, status: bool) -> io::Result<()> {
        let mut data = self.0.lock().map_err(|_| io::ErrorKind::Other)?;
        data.is_indexer_running = status;
        Ok(())
    }

    pub fn get_lookup(&self) -> io::Result<LookupMap> {
        let data = self.0.lock().map_err(|_| io::ErrorKind::Other)?;
        Ok(data.lookup_table.clone())
    }

    pub fn get_config_dir(&self) -> io::Result<String> {
        let config = self.get_config()?;
        let path = Path::new(&config.config_path)
            .parent()
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Config path has no parent"))?
            .to_str()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Invalid config path"))?;

        Ok(path.to_string())
    }
}

impl Deref for AppState {
    type Target = Arc<Mutex<AppData>>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
