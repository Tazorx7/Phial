# Changelog

All notable changes to Phial will be documented in this file.

## [Unreleased]

- Documentation cleanup for the public usage guide
- Naming alignment to the preferred `Phial` namespace
- Continued MIT attribution and compliance notes for Bottle-derived design inspiration

## [0.1.2] - 2026-12-07

### Changed

- Removed the unused `chrono` and `url` dependencies
- Updated `serde_json` to a patched version

## [0.1.1] - 2026-08-29

### Fixed

- Corrected package metadata and asset references for publish readiness
- Removed broken relative file link in the README attribution section
- Kept Bottle attribution and MIT compliance language aligned with the upstream project

## [0.1.0] - 2026-08-29

### Added

- Initial public release of the Phial Rust micro-framework
- `Phial::new()` as the primary developer-facing API
- Bottle compatibility alias retained as `Bottle`
- Basic routing, request handling, response generation, cookies, and query parsing
- README, license, notice, and usage documentation

### Changed

- Standardized the public usage examples around `Phial` rather than `Bottle`
- Clarified attribution to the original Bottle.py project by Marcel Hellkamp and contributors

### Notes

- Phial is inspired by Bottle.py, but it is not an official Bottle project or maintainer release.
- The project remains distributed under the MIT License.
