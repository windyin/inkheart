# Changelog

All notable changes to this project will be documented in this file.

## [1.0.2] - Ever-Faithful (2025-11-12)

### Added

- Runtime configurable basepath support for subdirectory hosting (multi-SPA server deployments)
- `BASE_PATH` environment variable and config option for serving from subdirectories

### Changed

- Updated Vite configuration to use relative asset paths for runtime basepath flexibility
- Refactored API route scoping to handle basepath at application level
- Updated routing to support both root and subdirectory deployments

### Fixed

- Static asset loading when serving from subdirectories
- Route path resolution with basepath configuration

## [1.0.1] - Ever-Faithful (2025-06-01)

### Fixed

- Improved indexer status checking reliability
- Minor code cleanup and consistency improvements

## [1.0.0] - Ever-Faithful (2025-05-31)

### Added

- Health check endpoint for container monitoring and orchestration
- Configurable size for extracted images through configuration options
- Manual re-indexing button
- Back button in library view
- Back button in reader toolbar for easier navigation back to library
- Dark mode toggle in reader toolbar

### Changed

- Refactored API paths for improved organization and readability
- Improved state management for indexer status tracking
- Styled toast notifications to match application theme

### Fixed

- Cover image migration bug when upgrading from older versions
- Implemented cover filename sanitation for improved filesystem safety
- Various code quality improvements and fixes

## [0.9.1] - Clarity (2025-05-26)

### Changed

- Firebase configuration now requires providing the full Firebase config as a JSON file instead of just the project ID.

### Fixed

- Issues with development scripts due to the new Firebase config method.
- minor UI issues

### Added

- Lazy loading of images.

## [0.8.3] - Crispin (2024-12-31)

### Added

- Collapsible sidebar

## [0.7.0] - Horatio (2024-01-29)

### Added

- Sorting functionality for name, modified, and created fields.
- Simple search bar.
- Various UI improvements.
- Dark Mode Toggle
- Use of codenames for versions because why not? It's fun.

### Changed

- Replaced [tinro](https://github.com/AlexxNB/tinro) with [Svelte-Navigator](https://github.com/Nystik-gh/svelte-navigator) for routing. _(Using a custom fork to solve dependency issues)._
- Refactored versioning into a single source of truth.

### Updated

- Upgraded to Svelte 4 and upgraded dependencies accordingly.

### Fixed

- Issue in routing related to a [bug](https://bugzilla.mozilla.org/show_bug.cgi?id=1742396) in Firefox.
- Various minor issues.
