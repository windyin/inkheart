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

## Future plans (if I feel like it)

- set up build procedure for running without Docker
- add search
- add support for custom collections or favourites
- dynamic OpenGraph image preview, using the actual page linked instead of cover
