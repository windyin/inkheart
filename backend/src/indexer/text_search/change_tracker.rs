use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct ChangeTracker {
    entries: HashMap<String, u64>,
    #[serde(skip)]
    file_path: PathBuf,
}

impl ChangeTracker {
    pub fn load(config_dir: &Path) -> Self {
        let file_path = config_dir.join("text_index_tracker.json");

        let entries = fs::read_to_string(&file_path)
            .ok()
            .and_then(|content| serde_json::from_str(&content).ok())
            .unwrap_or_default();

        ChangeTracker { entries, file_path }
    }

    pub fn save(&self) -> Result<(), String> {
        let json = serde_json::to_string_pretty(&self.entries)
            .map_err(|e| format!("Failed to serialize change tracker: {}", e))?;

        fs::write(&self.file_path, json)
            .map_err(|e| format!("Failed to save change tracker: {}", e))?;

        Ok(())
    }

    pub fn needs_update(&self, doc_id: &str, last_modified: u64) -> bool {
        match self.entries.get(doc_id) {
            Some(&tracked_modified) => tracked_modified != last_modified,
            None => true,
        }
    }

    pub fn mark_indexed(&mut self, doc_id: String, last_modified: u64) {
        self.entries.insert(doc_id, last_modified);
    }

    pub fn remove(&mut self, doc_id: &str) {
        self.entries.remove(doc_id);
    }

    pub fn tracked_ids(&self) -> Vec<String> {
        self.entries.keys().cloned().collect()
    }
}
