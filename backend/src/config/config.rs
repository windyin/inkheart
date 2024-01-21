use std::env;

#[derive(Clone)]
pub struct Config {
    pub media_root: String,
    pub cover_root: String,
    pub thumbnail_root: String,
    pub bind_addr: String,
    pub bind_port: u16,
    pub pdfium_dir: String,
    pub scan_interval: u64,
    pub firebase_project_id: Option<String>,
    pub whitelist: Option<String>,
    pub clacks_overhead_msg: String,
}

impl Config {
    pub fn from_env() -> Config {
        let media_root = env::var_os("MEDIA_DIR")
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or("/media".to_string());
        let cover_root = env::var_os("IMAGE_DIR")
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or("/covers".to_string());
        let thumbnail_root = env::var_os("THUMBNAIL_DIR")
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or("/covers".to_string());
        let bind_addr = env::var_os("BIND_ADDR")
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or("127.0.0.1".to_string());
        let bind_port = env::var_os("BIND_PORT")
            .map(|s| s.to_string_lossy().to_string().parse().unwrap_or(8080))
            .unwrap_or(8080);
        let pdfium_dir = env::var_os("PDFIUM_LIB_DIR")
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or("./".to_string());
        let scan_interval = env::var_os("SCAN_INTERVAL")
            .map(|s| s.to_string_lossy().to_string().parse().unwrap_or(600))
            .unwrap_or(600);
        let firebase_project_id = env::var_os("FIREBASE_PROJECT_ID")
            .map(|s| s.to_string_lossy().to_string())
            .filter(|s| !s.is_empty());
        let whitelist = env::var_os("USER_WHITELIST")
            .map(|s| s.to_string_lossy().to_string())
            .filter(|s| !s.is_empty());

        let clacks_overhead_msg = env::var_os("CLACKS_OVERHEAD")
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or("GNU Terry Pratchet".to_string());

        Config {
            media_root,
            cover_root,
            thumbnail_root,
            bind_addr,
            bind_port,
            pdfium_dir,
            scan_interval,
            firebase_project_id,
            whitelist,
            clacks_overhead_msg,
        }
    }
}
