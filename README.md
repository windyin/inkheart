# Inkheart - Self-hosted PDF library

A self-hosted PDF library indexer and reader, written in Rust for the backend and Svelte for the frontend SPA.

## Features

- Embedded PDF.js reader
- Direct linking to specific pages
- Optional authentication via Firebase Auth with whitelisting
- Light and dark color themes

## Limitations

- Does not store metadata
- Index is stored in-memory and may scale poorly for large libraries

## Why does this exist?

Considering the amount of other self-hosted PDF/E-book applications with more features (Paperless-ngx, Kavita, Komga, etc), why make this? Aside from it being a fun project, I also felt most of the existing applications were overkill for my needs, I mainly need to be able to link to a page in a PDF from Notion.so, and I have some PDFs that are too large to be viewed by Google Drive's built in reader. So having a light weight, simple, hosting solution was all I needed.

## Setup with Docker Compose

You can pull the latest image from docker hub: [https://hub.docker.com/r/nobbe/inkheart](https://hub.docker.com/r/nobbe/inkheart)

example docker-compose.yml:

```yaml
version: '3.7'
services:
  inkheart:
    image: inkheart:latest
    container_name: inkheart
    network_mode: bridge
    ports:
      - 8080:8080/tcp
    volumes:
      - /path/to/media:/media # The path where you're storing your PDF files
      - /path/to/covers:/covers # This is where the first page of each file will be extracted to to serve as a thumbnail cover
      - /path/to/config:/config # Config folder, e.g for whitelist file
      - /path/to/thumbnails:/thumbnails # This folder will contain thumbnails generated for OpenGraph preview of pages when linking.
    environment:
      - MEDIA_DIR=/media
      - IMAGE_DIR=/covers
      - THUMBNAIL_DIR=/thumbnails
      - BIND_ADDR=0.0.0.0
      - BIND_PORT=8080
      - SCAN_INTERVAL=600 # Scan interval in seconds
      - FIREBASE_PROJECT_ID=<ID_HERE> # Optional firebase project id if you want to use firebase authentication
      - USER_WHITELIST=/config/whitelist.cfg # whitelist of account ids from firebase. /config
    restart: always
```

### Indexing

The application scans the given media directory immediately on startup and then schedules re-indexing with the interval specified. The application will display files in the same directory structure as in the media directory.

### Covers and Thumbnails directories

The application extracts the first page of each file found in the media directory to use as a high-res cover thumbnail. This extraction is done when a file is first indexed. As for thumbnails, these are extracted on demand as a link specifying a page number is either visited or linked to from a site that supports OpenGraph image previews. Thumbnails are extracted at a lower resolution.

_(note: files are indexed based on their path. If a file is moved to a different folder, the indexing hash will not match and the cover will be extracted again.)_

### Firebase Authentication

Create a Firebase project and enable the Authentication provider(s) of your choice (Sign-in with google, email, etc). Specify project id in the `FIREBASE_PROJECT_ID` environment variable. The application should now require sign-in.

### Whitelist

After signing in once you can open the Firebase Console and find the ID of the user(s) you'd like to whitelist rather than allow anyone with a Google account for example. The whitelist file should have one id per line, and the path to the whitelist is specified in the `USER_WHITELIST` environment variable. After a restart only whitelisted users should be able to sign in.

## Future plans (if I feel like it)

- set up build procedure for running without Docker
- add search
- ~~dynamic OpenGraph image preview, using the actual page linked instead of cover~~ Done!
- add support for custom collections or favourites

## Screenshots

![Folders](screenshots/folders.png 'Folders'){width=25%}
![Files](screenshots/files.png 'Files'){width=25%}
![Reader](screenshots/reader.png 'Reader'){width=25%}
![OpenGraph](screenshots/opengraph-preview.png 'Link Preview'){width=25%}
