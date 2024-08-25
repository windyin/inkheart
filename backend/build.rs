use flate2::read::GzDecoder;
use std::fs;
use std::path::Path;
use tar::Archive;
use tempfile::TempDir;

use pdfium_render::pdfium::Pdfium;

const PDFIUM_VERSION: &str = "chromium%2F6309";

fn get_build_target() -> Option<&'static str> {
    let os = std::env::consts::OS;

    let arch = if cfg!(target_arch = "arm") {
        "arm"
    } else if cfg!(target_arch = "aarch64") {
        "aarch64"
    } else if cfg!(target_arch = "arm64") {
        "arm64"
    } else if cfg!(target_arch = "x86_64") {
        "x86_64"
    } else if cfg!(target_arch = "x86") {
        "x86"
    } else {
        "unsupported"
    };

    match (os, arch) {
        ("linux", "arm") => Some("linux-arm"),
        ("linux", "aarch64") => Some("linux-arm64"),
        ("linux", "x86_64") => Some("linux-x64"),
        ("linux", "x86") => Some("linux-x86"),
        ("macos", "arm64") => Some("mac-arm64"),
        ("macos", "x86_64") => Some("mac-x64"),
        ("macos", _) => Some("mac-univ"), // Assuming anything other than arm64 or x86_64 on macOS is universal
        ("windows", "arm64") => Some("win-arm64"),
        ("windows", "x86_64") => Some("win-x64"),
        ("windows", "x86") => Some("win-x86"),
        _ => None, // Unknown or unsupported combination
    }
}

fn main() {
    const URL_BASE: &'static str = "https://github.com/bblanchon/pdfium-binaries/releases/download";

    let lib_dir = Path::new("./lib");
    let lib_file_name = Pdfium::pdfium_platform_library_name();
    let lib_file = lib_dir.join(&lib_file_name);

    if !lib_file.exists() {
        match get_build_target() {
            Some(target) => {
                // Create a temporary directory
                let temp_dir = TempDir::new().expect("Failed to create temp directory");

                let target_file = format!("pdfium-{}.tgz", target);

                let download_url = format!("{}/{}/{}", URL_BASE, PDFIUM_VERSION, target_file);

                // Download the tgz file
                let mut response =
                    reqwest::blocking::get(download_url).expect("Failed to send request");
                let downloaded_file_path = temp_dir.path().join(target_file);
                let mut downloaded_file =
                    fs::File::create(&downloaded_file_path).expect("Failed to create file");
                response
                    .copy_to(&mut downloaded_file)
                    .expect("Failed to download file");

                let file =
                    fs::File::open(&downloaded_file_path).expect("failed to open archive file");
                let tar = GzDecoder::new(file);
                let mut archive = Archive::new(tar);
                archive
                    .unpack(&temp_dir.path())
                    .expect("failed to unpack tar");

                let bin_dir = match target.contains("win") {
                    true => "bin",
                    false => "lib",
                };
                let bin_file = temp_dir.path().join(&bin_dir).join(&lib_file_name);
                let version_file = temp_dir.path().join("VERSION");

                // Copy the extracted files to the destination
                fs::create_dir_all(&lib_dir).expect("Failed to create destination folder");

                fs::rename(&bin_file, &lib_file)
                    .expect("Failed to move library file to destination");
                fs::rename(&version_file, &lib_dir.join("VERSION"))
                    .expect("Failed to move VERSION file to destination");

                // Clean up the temporary directory
                temp_dir.close().expect("Failed to delete temp directory");
            }
            None => (),
        }
    }
}
