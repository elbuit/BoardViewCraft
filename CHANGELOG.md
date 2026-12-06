# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.9.3] - 2026-12-06

### Changed
- Themes: stronger contrast between the active and opposite board side. Net lines to the opposite side use the opposite-side pin color; Blue Carrot and Olive draw the opposite side in red, and Light uses yellow for the active side and magenta for the opposite side, with red net lines on the active side.
- Side panel: pin rows show their side as a color swatch and keep the label in the application text color, so labels stay readable when the UI and PCB themes differ (e.g. light UI with a dark board theme).

### Fixed
- FZ: pins of the same part sharing a position (e.g. PCIe edge fingers A#/B#) are placed on opposite faces instead of stacking on the part's side.

### Documentation
- `README.md`: side contrast, side panel swatches and FZ double-sided contacts.

## [0.9.2] - 2026-12-05

### Added
- Encrypted ASUS `.fz` boards open with the published RC6 key, with no configuration needed. When no key decrypts a file, a dialog asks for its FZ key (44 hexadecimal words, checked against the FZ key parity), reopens the file, and saves the key in Preferences only if it opened the file.
- `ParseError::KeyRequired` for encrypted files that no available key decrypts, plus `ParserRegistry::with_fz_key`.

### Fixed
- GenCAD: the board outline comes only from geometry placed directly under `$BOARD`. `ARTWORK`, `CUTOUT` and `MASK` geometry no longer stretches it, and boards without their own outline geometry fall back to the pin bounds.
- GenCAD: mechanical pseudo-parts (body-less, unconnected or grounded pins, covering more than 25% of the board, e.g. a mounting-hole set) no longer draw or select a board-sized body. Their holes stay visible.
- CAD schematic zoom now centers on the pointer position.
- Removed an unused IPC-356 rotation parse that triggered a compiler warning.

### Documentation
- `README.md`: encrypted `.fz` support, GenCAD outline and mechanical part handling, and attribution for the bundled FZ key.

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
- Added multimeter integration roadmap and call for hardware testers.
- Added this `CHANGELOG.md`.

## [0.9.0] - 2026-11-19

### Added
- Related nets discovery through bridge passives (NET-07).
- Multi-net pinning with distinct colors and side panel controls (NET-10).
- Measurement tolerance comparison and deviation badges (MED-05, MED-06).
- FlexBV dialect parser with net/pin keyword tolerance.
- ODB++ `.tar.gz` / `.tgz` archive support.
- Specctra DSN (`.dsn`) parser.
- Binary CST parser; more tolerant pinlist TSV and `var_data` newline handling.
- Unified quick view options and pads popup into a single pads icon menu.
- Auto-orientation of vertical boards to landscape, with PCIe edge at the bottom.

### Fixed
- TVW: physical layer decoding and direct pad linking.
- TVW: PCIe edge connector pin alignment and physical finger geometry.
- TVW: component bounds limited to pin extents to avoid mechanical outline overflow.
- Component body no longer highlighted when a pin is selected.

### Documentation
- README highlights key features and format enhancements.

## [0.2.5] - 2026-11-17

### Added
- OpenBoardData (`obdata`) parser with auto-loading and pin highlight visualization.
- PCB substrate patterns (hatching, texture mipmaps) with selectable pattern and multi-face scene.
- PDF open dialog options and robust cross-platform drag-and-drop (KDE fix included).
- Pin text contrast background pills and extra PDF navigation shortcuts.
- Net pin focus, near-miss hit testing, text culling, and pads/mirror toggles.
- Synthesized 2-pin passive outlines from median pin pitch.

### Changed
- `M` is the only Mirror X shortcut (removed the `X` alias).
- Removed capacitance measurement; kept D, R, V and diagnostics.

### Fixed
- Substrate hatching: constant step, board anchoring, distance fade, no line dropouts, and better zoom-out stability.

## [0.2.4] - 2026-11-15

### Added
- Pin measurement modal dialog and component measurements overview.
- Capacitance support in technical measurements and default target.

### Documentation
- README documents the pin measurements dialog with a new screenshot.

## [0.2.3] - 2026-11-15

### Added
- Olive PCB theme, component coloring by type, and interface scaling.
- Part values, pin readings, net voltages and signals in the UI.
- XZZ post-v6 repair metadata parsing (readings, voltages, signals).
- Part values exposed via board metadata for XZZ and TVW.
- Part package shown in the side panel and TSV export.

### Changed
- Light theme uses red net lines.
- "Show in schematic" menu hidden when no schematic is loaded.

### Fixed
- Rotated component body outline synthesized for diagonal parts.

## [0.2.2] - 2026-11-12

### Added
- Robust XZZ and PCB boardview parser.
- Quick toolbar with navigation history and searchable parts/nets.
- Note badges, side panel sub-tabs, and ZIP file filter.
- Side panel position (left/right) as a preference.
- Opposite via transparency, dashed flight lines, and theme cloning.

### Changed
- Bumped pdfcraft dependency.

## [0.2.1] - 2026-11-08

### Added
- Cyberpunk PCB color profile; app icon background changed to light slate.
- Previous/next arrow buttons around the PDF matches combobox.

### Changed
- Clicking inside a pin pad selects the pin; clicking elsewhere selects the component.

### Fixed
- Monochrome emoji fonts enabled in egui for Linux arrow glyphs.
- More reliable nfpm download in the release workflow (retries).

## [0.2.0] - 2026-11-08

### Added
- CAD schematics support and multiplatform release.

### Changed
- macOS packaging accepts `arm64` and `x64` aliases.
- FreeBSD build removed from the release workflow.

### Documentation
- README updated with v0.2.0 features and a new screenshot.

## [0.1.13] - 2026-11-06

### Fixed
- Split view fluidity.

## [0.1.12] - 2026-11-06

### Added
- Split view tab with a resizable divider for board and schematic PDF.

## [0.1.11] - 2026-11-05

### Added
- Extended board format parsers and diagnostics.
- 2D caliper measurement tool with pin and via snapping.
- Right-click context menu navigation between PDF and PCB with tab auto-switch.
- Technician notes and reference measurements with persistence.

## [0.1.10] - 2026-11-05

### Added
- PDF direct page navigation, rectangular text selection and copy context menu.

### Changed
- Bumped `pdfcraft-render` to 0.18.1.

### Fixed
- Uppercase file extensions listed in file pickers on Linux and BSDs.

## [0.1.9] - 2026-11-04

### Added
- Search paste, wildcard and prefix filters, and context menus.

### Changed
- Updated themes.

## [0.1.8] - 2026-11-03

### Added
- Configurable keyboard shortcuts persisted in preferences, with a rebinding section in Preferences.

### Fixed
- Arrow keys and back-to-search label rendered with glyphs available in egui default fonts.

## [0.1.7] - 2026-11-01

### Added
- Board tabs with separated top/bottom layout and a PDF tab.
- Top/Bottom/Both side selector.
- System language detection with an Auto preference.
- New app icon for Linux, Windows and macOS, used in the window and OS packages.
- Board fades over the background photo; canvases activate on click.

### Changed
- Board view split into per-side canvases.
- Adopted pdfcraft's dev and release build profiles.
- PDF deep-zoom tile size capped by the viewport; rendered buffers reused as textures without copying.

### Fixed
- PDF prefers whole-word designator matches across the document.
- Photo alignment stays on the side it started on.
- Pin menu kept on first click; side of a dropped photo shown.
- Canvas of the tab restored at startup is activated.
- PDF background pump skipped for documents without pages.

## [0.1.6] - 2026-10-31

### Added
- Pad geometry and part outlines in the board model; GenCAD pad shapes and component outlines.
- Filled part bodies and real pad shapes in the canvas.
- Toolbar grouped into File, Actions, View and Help menus; File > Close.
- About window with version and build info.
- Text search box in the schematic panel.
- Per-board schematic PDF memory.

### Changed
- Component search selects only the part and centers the board.
- Clicking a part in the schematic PDF selects only that part.
- Side panel shows only the active tool; removed quick rotate toolbar button.
- Faster PDF: tiled rendering at zoom, indexing in the render pool, instant page display after search.
- Faster canvas: cached mesh re-mapping on zoom/pan, virtualized search lists, snapped label sizes.

### Fixed
- Part details kept when picking one of its pins.
- Flatpak freedesktop runtime bumped to 26.08.

## [0.1.5] - 2026-10-31

### Added
- French, German and Italian translations.
- Native in-process `pdfcraft-render` integration with parallel whole-document indexing and multi-hit selection dropdown.
- Prompt to open a co-located matching PDF schematic when opening a board.
- Current zoom percentage shown in the PDF toolbar.

### Changed
- Workspace modernized: extracted `ui-egui` crate with TSV i18n; upgraded to egui/eframe 0.37.
- Cross-probe zoom defaults raised (300 %, 200 % on component cross-probing when unzoomed).

### Fixed
- PDF raster resolution scales with zoom to match device pixels.

## [0.1.4] - 2026-10-25

### Added
- Recent files, PDF schematic cross-probing (both directions) and canvas ergonomics.
- PDF match auto-centering, canvas clipping, and full i18n.
- Async PDF rendering, background indexing, mouse-centered zoom and multi-DPI.
- Flatpak bundle packaging.

### Fixed
- Cross-probing on pin selection.
- Flatpak app icon naming.

## [0.1.3] - 2026-10-25

### Added
- PCB background image overlay with automatic pin-based photo alignment.
- Dual licensing.

### Changed
- Vias disabled by default.

## [0.1.2] - 2026-10-24

### Added
- Toolbar pins/vias toggles and TVW improvements.

## [0.1.1] - 2026-10-24

### Changed
- Aligned OS packaging.

## [0.1.0] - 2026-10-24

### Added
- Initial BoardViewCraft CAD/GenCAD viewer with fast multi-threaded rendering.
- Multi-format boardview support, Open Board action, and Linux packaging.
- Spatial grid partitioning and high-density net highlight LOD.
- User preferences with color scheme presets, custom theme colors, and net web toggle.
- English, Spanish and Catalan languages.
- Actions menu and viewport orientation transforms.
- Strict layer filtering, hidden opposite-side elements, and hollow outlines for opposite-layer net pins.
- Zoom presets, screen-space text LOD, `F` to fit board, and `Escape` to clear selections.
- Selectable/copyable side panel details and TSV copy of the full tab.
- Release packaging for Linux and Windows.

### Changed
- Removed light mode; renamed OpenBoardView theme to Warm and added Sweet Blue theme.

### Fixed
- MST net web routing, keeping opposite-side vias on the selected net.
- Vertical drag direction during pan.

[0.9.1]: https://github.com/elbuit/BoardViewCraft/compare/v0.9.0...v0.9.1
[0.9.0]: https://github.com/elbuit/BoardViewCraft/compare/v0.2.5...v0.9.0
[0.2.5]: https://github.com/elbuit/BoardViewCraft/compare/v0.2.4...v0.2.5
[0.2.4]: https://github.com/elbuit/BoardViewCraft/compare/v0.2.3...v0.2.4
[0.2.3]: https://github.com/elbuit/BoardViewCraft/compare/v0.2.2...v0.2.3
[0.2.2]: https://github.com/elbuit/BoardViewCraft/compare/v0.2.1...v0.2.2
[0.2.1]: https://github.com/elbuit/BoardViewCraft/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/elbuit/BoardViewCraft/compare/v0.1.13...v0.2.0
[0.1.13]: https://github.com/elbuit/BoardViewCraft/compare/v0.1.12...v0.1.13
[0.1.12]: https://github.com/elbuit/BoardViewCraft/compare/v0.1.11...v0.1.12
[0.1.11]: https://github.com/elbuit/BoardViewCraft/compare/v0.1.10...v0.1.11
[0.1.10]: https://github.com/elbuit/BoardViewCraft/compare/v0.1.9...v0.1.10
[0.1.9]: https://github.com/elbuit/BoardViewCraft/compare/v0.1.8...v0.1.9
[0.1.8]: https://github.com/elbuit/BoardViewCraft/compare/v0.1.7...v0.1.8
[0.1.7]: https://github.com/elbuit/BoardViewCraft/compare/v0.1.6...v0.1.7
[0.1.6]: https://github.com/elbuit/BoardViewCraft/compare/v0.1.5...v0.1.6
[0.1.5]: https://github.com/elbuit/BoardViewCraft/compare/v0.1.4...v0.1.5
[0.1.4]: https://github.com/elbuit/BoardViewCraft/compare/v0.1.3...v0.1.4
[0.1.3]: https://github.com/elbuit/BoardViewCraft/compare/v0.1.2...v0.1.3
[0.1.2]: https://github.com/elbuit/BoardViewCraft/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/elbuit/BoardViewCraft/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/elbuit/BoardViewCraft/releases/tag/v0.1.0
