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
