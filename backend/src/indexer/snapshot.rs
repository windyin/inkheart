use std::{collections::BTreeMap, fs, path::Path};

use serde::{Deserialize, Serialize};

use super::{ItemRecord, LookupMap};

const SNAPSHOT_FILE: &str = "index_snapshot.json";
const SNAPSHOT_VERSION: u32 = 1;

#[derive(Serialize)]
struct SnapshotRef<'a> {
    version: u32,
    media_root: &'a str,
    items: BTreeMap<&'a String, &'a ItemRecord>,
}

#[derive(Deserialize)]
struct Snapshot {
    version: u32,
    media_root: String,
    items: LookupMap,
}

impl LookupMap {
    pub fn load_snapshot(config_dir: &str, media_root: &str) -> Option<LookupMap> {
        let snapshot_file = Path::new(config_dir).join(SNAPSHOT_FILE);

        if !snapshot_file.exists() {
            println!("No index snapshot found");
            return None;
        }

        let content = match fs::read(&snapshot_file) {
            Ok(content) => content,
            Err(e) => {
                eprintln!("Failed to read {}: {}", SNAPSHOT_FILE, e);
                return None;
            }
        };

        let snapshot: Snapshot = match serde_json::from_slice(&content) {
            Ok(snapshot) => snapshot,
            Err(e) => {
                eprintln!("Failed to parse {}: {}", SNAPSHOT_FILE, e);
                return None;
            }
        };

        if snapshot.version != SNAPSHOT_VERSION {
            println!(
                "Index snapshot version {} does not match {}; ignored.",
                snapshot.version, SNAPSHOT_VERSION
            );
            return None;
        }

        if snapshot.media_root != media_root {
            println!(
                "Index snapshot is for media root '{}', not '{}'; ignored.",
                snapshot.media_root, media_root
            );
            return None;
        }

        println!("Loaded index snapshot: {} items", snapshot.items.len());

        Some(snapshot.items)
    }

    pub fn save_snapshot(&self, config_dir: &str, media_root: &str) -> Result<(), String> {
        let snapshot_file = Path::new(config_dir).join(SNAPSHOT_FILE);
        let snapshot = SnapshotRef {
            version: SNAPSHOT_VERSION,
            media_root,
            items: self.get_map_ref().iter().collect(),
        };

        let content = serde_json::to_vec(&snapshot)
            .map_err(|e| format!("Failed to serialize index snapshot: {}", e))?;

        if fs::read(&snapshot_file).is_ok_and(|existing| existing == content) {
            return Ok(());
        }

        let tmp_file = snapshot_file.with_extension("json.tmp");

        fs::write(&tmp_file, &content)
            .map_err(|e| format!("Failed to write {}: {}", tmp_file.display(), e))?;
        fs::rename(&tmp_file, &snapshot_file)
            .map_err(|e| format!("Failed to replace {}: {}", SNAPSHOT_FILE, e))?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs::File,
        time::{Duration, SystemTime, UNIX_EPOCH},
    };
    use tempfile::TempDir;

    fn library() -> (TempDir, LookupMap) {
        let tmp = TempDir::new().unwrap();
        fs::create_dir(tmp.path().join("shelf")).unwrap();
        fs::write(tmp.path().join("shelf").join("a.pdf"), b"").unwrap();
        fs::write(tmp.path().join("shelf").join("b.pdf"), b"").unwrap();

        let mut lookup = LookupMap::from_dir(&tmp.path().join("shelf"));

        for item in lookup.get_map().values_mut() {
            if !item.is_dir {
                item.pages = Some(7);
            }
        }

        (tmp, lookup)
    }

    fn config_dir(tmp: &TempDir) -> String {
        let dir = tmp.path().join("config");
        fs::create_dir_all(&dir).unwrap();

        dir.to_string_lossy().to_string()
    }

    fn modified(path: &Path) -> SystemTime {
        fs::metadata(path).unwrap().modified().unwrap()
    }

    #[test]
    fn save_then_load_roundtrips() {
        let (tmp, lookup) = library();
        let config_dir = config_dir(&tmp);

        lookup.save_snapshot(&config_dir, "/media").unwrap();
        let loaded = LookupMap::load_snapshot(&config_dir, "/media").unwrap();

        assert_eq!(loaded.len(), lookup.len());

        for (id, item) in lookup.get_map_ref() {
            let restored = loaded.get_map_ref().get(id).unwrap();

            assert_eq!(restored.file_path, item.file_path);
            assert_eq!(restored.last_modified, item.last_modified);
            assert_eq!(restored.pages, item.pages);
            assert_eq!(restored.children.len(), item.children.len());
        }
    }

    #[test]
    fn load_missing_file_returns_none() {
        let tmp = TempDir::new().unwrap();
        let config_dir = config_dir(&tmp);

        assert!(LookupMap::load_snapshot(&config_dir, "/media").is_none());
    }

    #[test]
    fn load_corrupt_file_returns_none() {
        let tmp = TempDir::new().unwrap();
        let config_dir = config_dir(&tmp);
        fs::write(
            Path::new(&config_dir).join(SNAPSHOT_FILE),
            b"{\"version\": 1, \"items\"",
        )
        .unwrap();

        assert!(LookupMap::load_snapshot(&config_dir, "/media").is_none());
    }

    #[test]
    fn load_other_version_returns_none() {
        let (tmp, lookup) = library();
        let config_dir = config_dir(&tmp);
        lookup.save_snapshot(&config_dir, "/media").unwrap();

        let snapshot_file = Path::new(&config_dir).join(SNAPSHOT_FILE);
        let mut value: serde_json::Value =
            serde_json::from_slice(&fs::read(&snapshot_file).unwrap()).unwrap();
        value["version"] = serde_json::json!(SNAPSHOT_VERSION + 1);
        fs::write(&snapshot_file, serde_json::to_vec(&value).unwrap()).unwrap();

        assert!(LookupMap::load_snapshot(&config_dir, "/media").is_none());
    }

    #[test]
    fn load_other_media_root_returns_none() {
        let (tmp, lookup) = library();
        let config_dir = config_dir(&tmp);
        lookup.save_snapshot(&config_dir, "/media").unwrap();

        assert!(LookupMap::load_snapshot(&config_dir, "/other").is_none());
    }

    #[test]
    fn save_unchanged_table_keeps_file() {
        let (tmp, mut lookup) = library();
        let config_dir = config_dir(&tmp);
        let snapshot_file = Path::new(&config_dir).join(SNAPSHOT_FILE);
        let old = UNIX_EPOCH + Duration::from_secs(1_000_000);

        lookup.save_snapshot(&config_dir, "/media").unwrap();
        File::options()
            .write(true)
            .open(&snapshot_file)
            .unwrap()
            .set_modified(old)
            .unwrap();

        lookup.save_snapshot(&config_dir, "/media").unwrap();
        assert_eq!(modified(&snapshot_file), old);

        for item in lookup.get_map().values_mut() {
            item.pages = Some(9);
        }

        lookup.save_snapshot(&config_dir, "/media").unwrap();
        assert_ne!(modified(&snapshot_file), old);
        assert!(!snapshot_file.with_extension("json.tmp").exists());
    }
}
