# Changelog

All notable changes to this project will be documented in this file.

## [0.9.1] - 2026-11-29

### Added
- Physical layer metadata (`Board::layers`, `LayerInfo`) for `TVW`, `KiCad`, and `ODB++`, plus a toolbar layer selector popup with Show All / Hide All actions.
- Per-layer filtering (`layer_id` on `Part`, `Pin`, `Via`) in canvas rendering and hover hit-testing, plus `Layer {id}` fallback for unnamed TVW layers.
- Headless PNG render support.

### Fixed
- Tuned canvas wheel zoom and enabled direct wheel zoom in the PDF viewer.
- Improved Eagle vias and IPC-356 units/vias parsing.
- Highlighted through-hole duplicate pins in `BothFacesScene` and tracked `scene` viewport in navigation history.

### Documentation
- Updated `README.md` with layer selector/filtering and PDF wheel zoom details.

## [0.9.0] - 2026-11-19

### Added
- Multi-net pinning & inspection, related nets discovery, measurement tolerance comparison, smart board orientation, and unified quick view & pads controls.
