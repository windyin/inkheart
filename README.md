<section>
  <p align="center">
      <img src="frontend/public/static/logo.svg" alt="Inkheart logo" width="200" height="200">
  </p>

  <h3 align="center">Inkheart</h3>

  <p align="center">
    A self-hosted PDF library indexer and reader.
  </p>

  <p align="center">
    <a href="https://inkheart-demo.thiefling.com"><strong>Try the live demo</strong></a>
  </p>

  <p align="center">
    <a href="https://dev.thiefling.com/inkheart/"><img src="https://img.shields.io/badge/Devlog-Updates-555?logo=rss&logoColor=white" alt="Development updates on the devlog"></a>
    <a href="https://discord.gg/rgyXBAeNMM"><img src="https://img.shields.io/badge/Discord-Community-5865F2?logo=discord&logoColor=white" alt="Join the Discord community"></a>
    <a href="https://ko-fi.com/nystik"><img src="https://img.shields.io/badge/Ko--fi-Support-FF5E5B?logo=kofi&logoColor=white" alt="Support on Ko-fi"></a>
  </p>
</section>
<br><br>

<p align="center">
    <img src="screenshots/example.png" alt="example screenshot">
</p>

## About

Inkheart is a lightweight self-hosted PDF library, designed with simplicity as the main concern. Documents are indexed as a folder tree, preserving the structure of the library as it exists on disk, and a text index is compiled for full-text search. No database is used to store any metadata about the documents.

It is deliberately not a full e-book library manager, a use-case already served well by other applications like Komga or Kavita. The goal of Inkheart is to handle PDFs and to do so well, and to remain a lightweight and focused tool.

## Project Status

Inkheart is considered **stable**. I use it regularly for my own reading and reference.

Since the app in its current state already meets my own needs, feature requests are the main way new features get added. Several recent features have started as user requests. If there's something you want Inkheart to do (multi-user support, for example, is on the table if people ask for it), open an issue. Native (non-Docker) builds remain on the wishlist but are not actively planned.

However, please note that this is a personal side project among several others, and my motivation to work on it comes and goes. As a result, **new features or enhancements may take time** (or may not happen at all). Bug reports are welcome, and I try to respond to them in a timely manner. Thanks for your understanding!

## Platform Support

Inkheart is available as multi-architecture Docker images supporting:

- **AMD64** (x86_64) - Standard Intel/AMD processors
- **ARM64** (aarch64) - ARM-based systems including Raspberry Pi 4+, Apple Silicon, and ARM servers

Docker will automatically pull the correct image for your platform.

## Features

- Filesystem based navigation
- Integrated PDF reader built on PDF.js
- Multiple open documents in the sidebar that stay loaded until you close them
- Direct linking to specific pages
- Embeddable reader
- Reading progress tracking with automatic page position saving
- Collections for organizing PDFs into custom groups
- Pinned folders for quick sidebar access
- Filename and full-text search across PDF content
- Optional authentication via Firebase Auth with whitelisting
- Light and dark color themes

## Privacy & Telemetry

Inkheart sends **non-identifying usage statistics** to count active installations and guide development priorities.

**What is tracked:**

- Server ping when index page loads (counted as one "active instance")
- Version number
- Library size bucket (e.g., "100-500 PDFs" - not exact counts)
- Country-level location data
- CPU architecture (e.g., x86_64, arm64)

**Technical details:**

- Self-hosted Plausible Analytics (privacy-focused, no cookies, no persistent IDs)
- Events labeled "pageview" represent instance activity, not user browsing

**What is NOT tracked:**

- User pageviews, navigation, or reading behavior
- File names, paths, or PDF contents
- Any personally identifying information

**Disabling telemetry:**

Telemetry is **enabled by default** but easily disabled:

- **Before deployment:** Set `TELEMETRY_ENABLED=false` in config
- **On first access:** Click "Disable" in the consent banner
- **After setup:** Toggle off in Settings -> Privacy

**For developers:**

To build without any telemetry code:

```bash
cargo build --release --no-default-features
```

## Limitations

- Does not store metadata
- File index is stored in-memory and may scale poorly for very large libraries
- Full-text indexing extracts text from every page of every PDF on first scan, which can be slow for large libraries (subsequent scans only re-process changed files)

## Setup with Docker Compose

You can pull the latest image from docker hub: https://hub.docker.com/r/nobbe/inkheart .
Ensure that volume mounts already exist: e.g. `mkdir /path/to/config /path/to/covers /path/to/thumbnails /path/to/media` before running container to prevent permission issues.

example docker-compose.yml:

```yaml
services:
  inkheart:
    image: nobbe/inkheart:latest
    container_name: inkheart
    network_mode: bridge
    ports:
      - 8080:8080/tcp
    volumes:
      - /path/to/media:/media # The path where you're storing your PDF files
      - /path/to/covers:/covers # First page of each file is extracted here as a library cover
      - /path/to/thumbnails:/thumbnails # Page thumbnails generated for OpenGraph preview when linking
      - /path/to/config:/config # User data: pins, collections, settings, full-text search index, optional auth files. Persist this volume to keep your data and avoid re-indexing on restart.
    environment:
      - MEDIA_DIR=/media
      - IMAGE_DIR=/covers
      - THUMBNAIL_DIR=/thumbnails
      - CONFIG_PATH=/config/inkheart.toml # path to a config file
      - BIND_ADDR=0.0.0.0 # Only needed if you want to change from default
    restart: always
```

> **_NOTE:_** The `/config` volume holds user data including the full-text search index (under `/config/text_index/`). On a fresh deployment of a large library this index can take a while to build; persisting the volume across restarts means subsequent starts skip the rebuild.

## Multiple Media Directories

To serve PDFs from more than one location, mount each location as a subfolder of `/media` and leave `MEDIA_DIR` set to `/media`:

```yaml
volumes:
  - /path/to/books:/media/Books
  - /path/to/comics:/media/Comics
```

Each mount appears as a top-level folder in the library, named after its mount path (`Books`, `Comics`). You can pin a folder to the sidebar for easy access.

## Serving from a Subdirectory

To serve Inkheart from a subdirectory (e.g., `/pdfs`), set the `BASE_PATH` environment variable:

```yaml
environment:
  - BASE_PATH=/pdfs
```

Then configure your reverse proxy to forward requests. Example nginx configuration:

```nginx
location /pdfs {
    proxy_pass http://inkheart:8080;
    proxy_set_header Host $host;
    proxy_set_header X-Real-IP $remote_addr;
    proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
    proxy_set_header X-Forwarded-Proto $scheme;
}
```

Inkheart will be accessible at `http://yourserver/pdfs`.

## Config

The configuration is cumulative, meaning that values from different configuration sources are merged. Higher-priority sources take precedence over values from previous sources. The supported configuration sources are:

1. **Environment Variables**
   - Hardcoded defaults are applied for variables not defined in the environment.

2. **Config File**
   - Overrides environment config
   - TOML format

> **_NOTE:_** The variable `CONFIG_PATH` is only read from the environment and can be used to set the location of your config file.

### Variables

| Variable                   | Description                                                                                         | Default Value                  |
| -------------------------- | --------------------------------------------------------------------------------------------------- | ------------------------------ |
| **CONFIG_PATH**            | Path to configuration file. _Only loaded from environment, ignored when read from config file_      | `"./inkheart.toml"`            |
| **CONFIG_DIR**             | Directory for user data (pins, collections, settings). Defaults to parent directory of CONFIG_PATH. | Parent dir of CONFIG_PATH      |
| **MEDIA_DIR**              | Directory for media files.                                                                          | `"/media"`                     |
| **IMAGE_DIR**              | Directory for cover images.                                                                         | `"/covers"`                    |
| **THUMBNAIL_DIR**          | Directory for thumbnails.                                                                           | `"/thumbnails"`                |
| **BIND_ADDR**              | Address to bind the server to.                                                                      | `"127.0.0.1"`                  |
| **BIND_PORT**              | Port to bind the server to.                                                                         | `"8080"`                       |
| **SCAN_INTERVAL**          | Scan interval for re-indexing (in seconds).                                                         | `"600"`                        |
| **COVER_WIDTH**            | Width in pixels for the cover images.                                                               | `900`                          |
| **THUMBNAIL_WIDTH**        | Width in pixels for page thumbnails used in previews.                                               | `300`                          |
| **BASE_PATH**              | Base path for serving the application (e.g., `/pdfs` for multi-SPA setups).                         | `"/"` (optional)               |
| **TELEMETRY_ENABLED**      | Enable anonymous usage statistics. See Privacy & Telemetry section for details.                     | `true`                         |
| **TEXT_INDEX_ENABLED**     | Enable full-text PDF content search. Extracts text from PDFs and builds a search index.             | `true`                         |
| **INDEX_SNAPSHOT_ENABLED** | Enable index snapshot. Use a persistent index file that speeds up boot.                             | `false`                        |
| **FIREBASE_CONFIG_PATH**   | Firebase config json for authentication.                                                            | `"./firebase.json"` (optional) |
| **FIREBASE_WHITELIST**     | File path for the whitelist of account IDs from Firebase.                                           | none (optional)                |

### TOML Configuration Example

Instead of setting all configuration options via environment variables, you can use a TOML configuration file. Below is an example that includes all available configuration options:

```toml
# inkheart.toml
# Note: CONFIG_PATH is only read from environment variables, not from this file

# Directory paths
MEDIA_DIR = "/media"
IMAGE_DIR = "/covers"
THUMBNAIL_DIR = "/thumbnails"
CONFIG_DIR = "/config"

# Server configuration
BIND_ADDR = "0.0.0.0"
BIND_PORT = 8080
SCAN_INTERVAL = 600

# Image dimensions
COVER_WIDTH = 900
THUMBNAIL_WIDTH = 300

# Base path (optional)
# Useful when serving inkheart from a subdirectory
BASE_PATH = "/pdfs"

# Telemetry (see Privacy & Telemetry section for details)
TELEMETRY_ENABLED = true

# Full-text search indexing (extracts text from PDFs for content search)
TEXT_INDEX_ENABLED = true

# Index snapshot (stores a persistent library index for faster startup)
INDEX_SNAPSHOT_ENABLED = false

# Firebase authentication (optional)
FIREBASE_CONFIG_PATH = "/config/firebase.json"
FIREBASE_WHITELIST = "/config/whitelist.cfg"
```

## Indexing

The application scans the given media directory immediately on startup and then schedules re-indexing with the interval specified. The application will display files in the same directory structure as in the media directory.

### Covers and Thumbnails directories

The application extracts the first page of each file found in the media directory to use as a high-res cover thumbnail. This extraction is done when a file is first indexed. As for thumbnails, these are extracted on demand as a link specifying a page number is either visited or linked to from a site that supports OpenGraph image previews. Thumbnails are extracted at a lower resolution.

> **_NOTE:_** Files are indexed based on their path. If a file is moved to a different folder, or renamed, the indexing hash will not match and the cover will be extracted again.

### Full-text search index

When `TEXT_INDEX_ENABLED` is on (default), the application also extracts text from every page of every PDF and builds a search index stored in `CONFIG_DIR/text_index/`. The first scan of a large library can take a while; subsequent scans only re-process files whose modification time has changed. PDF outline entries (bookmarks) and ALL CAPS headings detected in body text are weighted higher in search ranking. Set `TEXT_INDEX_ENABLED=false` to disable text extraction entirely if filename search is sufficient for your needs.

### Index snapshot

For large libraries or slow drives, the application can store the library index in a persistent file to quickly load the library on startup. The index snapshot is saved on each scheduled scan, and is stored in `CONFIG_DIR/index_snapshot.json`. The startup scan still runs and detects any changes to the library on disk. Enable with `INDEX_SNAPSHOT_ENABLED=true`.

## Authentication

Inkheart ships with an optional authentication gate using Firebase, this is provided as a convenience for users who want something simple to drop in. It can be left unconfigured if you prefer a different authentication solution (Authelia, basic auth, a VPN, etc.). There is currently no OIDC support as Inkheart does not have any concept of multiple users, anyone who is authenticated has full access.

### Firebase Authentication

1. Create a Firebase project and enable the Authentication provider(s) of your choice (Sign-in with Google, email, etc).
2. In your Firebase project settings, create a web app and get the Firebase configuration.
3. Save the Firebase configuration as a JSON file in your config directory:

```json
{
  "apiKey": "<API KEY>",
  "authDomain": "your-project.firebaseapp.com",
  "projectId": "your-project",
  "storageBucket": "your-project.appspot.com",
  "messagingSenderId": "1043858130670",
  "appId": "1:1043858130670:web:c1b1981cc04845939a55ff"
}
```

4. Set the path to your Firebase config in FIREBASE_CONFIG_PATH environment variable (default: ./firebase.json).

### Firebase Whitelist

After signing in once you can open the Firebase Console and find the ID of the user(s) you'd like to whitelist rather than allow anyone with a Google account for example. The whitelist file should have one id per line, and the path to the whitelist is specified in the `FIREBASE_WHITELIST` config variable. After a restart only whitelisted users should be able to sign in.

## Screenshots

<img src="screenshots/folders.png" align="center" width="19%" alt="Folders">
<img src="screenshots/files.png" align="center" width="19%" alt="Files">
<img src="screenshots/reader.png" align="center" width="19%" alt="Reader">
<img src="screenshots/reader-spread.png" align="center" width="19%" alt="Reader Spread">
<img src="screenshots/opengraph-preview.png" align="center" width="19%" alt="Link Preview">

## Support

If Inkheart is useful to you, consider supporting development:

[![ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/nystik)

You can also support me via [GitHub Sponsors](https://github.com/sponsors/Nystik-gh).
