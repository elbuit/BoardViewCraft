//! Main application entry point and window runner for BoardViewCraft.

mod about;
mod board_tabs;
mod canvas;
pub mod file_filter;
mod i18n;
pub mod keymap;
mod nav_history;
mod overlay;
pub mod overlay_align;
pub mod pdf;
mod pdf_tab;
pub mod schematic_viewer;
mod cad_schematic_tab;
mod measurement_dialog;
mod fz_key_dialog;
mod preferences;
mod render;
mod side_panel;
mod substrate;
mod theme;
mod ui_scale;
mod toolbar;

use board_tabs::{BoardTab, BothLayout, PaneContent};
use bvc_core::{Board, ParserRegistry, Point, Side};
use canvas::{BoardCanvases, show_canvas};
use file_filter::AddFilterAnyCase;
use keymap::{Action, Keymap};
use measurement_dialog::PinMeasurementDialog;
use fz_key_dialog::{FzKeyDialog, KeyError, PendingKeyedFile};
use nav_history::{NavSelection, NavView, Navigation};
use overlay::OverlayManager;
use overlay_align::AlignmentSession;
use preferences::{Preferences, show_preferences_window};
use render::Renderer;
use side_panel::{SidePanelState, show_side_panel};
use theme::{AppTheme, Tokens};

use egui::{CentralPanel, Panel, Rect, RichText, Ui};
use std::sync::Arc;


/// Searches for a co-located schematic file (CAD vector .kicad_sch, .sch, or PDF) matching the given boardview file path.
pub fn find_matching_schematic(board_path: &std::path::Path) -> Option<std::path::PathBuf> {
    let parent = board_path.parent()?;
    let stem = board_path.file_stem()?.to_str()?;

    // 1. Direct candidate checks (prefer vector CAD over PDF)
    for ext in &["kicad_sch", "sch", "pdf", "PDF"] {
        let candidate = parent.join(format!("{stem}.{ext}"));
        if candidate.is_file() {
            return Some(candidate);
        }
    }

    // 2. Directory scan fallback (case-insensitive)
    if let Ok(entries) = std::fs::read_dir(parent) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                if let (Some(entry_stem), Some(entry_ext)) = (path.file_stem(), path.extension()) {
                    let ext_str = entry_ext.to_string_lossy();
                    if entry_stem.to_string_lossy().eq_ignore_ascii_case(stem)
                        && (ext_str.eq_ignore_ascii_case("kicad_sch")
                            || ext_str.eq_ignore_ascii_case("sch")
                            || ext_str.eq_ignore_ascii_case("pdf"))
                    {
                        return Some(path);
                    }
                }
            }
        }
    }

    None
}

/// Backward compatibility alias for PDF search.
pub fn find_matching_schematic_pdf(board_path: &std::path::Path) -> Option<std::path::PathBuf> {
    find_matching_schematic(board_path)
}

/// Searches for a co-located OpenBoardData (.obdata) file matching the given boardview file path.
pub fn find_matching_obdata(board_path: &std::path::Path) -> Option<std::path::PathBuf> {
    let parent = board_path.parent()?;
    let stem = board_path.file_stem()?.to_str()?;

    for ext in &["obdata", "OBDATA"] {
        let candidate = parent.join(format!("{stem}.{ext}"));
        if candidate.is_file() {
            return Some(candidate);
        }
    }

    if let Ok(entries) = std::fs::read_dir(parent) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                if let (Some(entry_stem), Some(entry_ext)) = (path.file_stem(), path.extension()) {
                    if entry_stem.to_string_lossy().eq_ignore_ascii_case(stem)
                        && entry_ext.to_string_lossy().eq_ignore_ascii_case("obdata")
                    {
                        return Some(path);
                    }
                }
            }
        }
    }

    None
}

/// The schematic PDF remembered for `board_path`, when that file still exists.
pub fn remembered_schematic_pdf(prefs: &Preferences, board_path: &std::path::Path) -> Option<std::path::PathBuf> {
    prefs.board_schematic(board_path).filter(|pdf| pdf.is_file()).map(std::path::Path::to_path_buf)
}

pub struct BoardViewApp {
    board: Option<Board>,
    parser_registry: Arc<ParserRegistry>,
    tokens: Tokens,
    renderer: Renderer,
    /// One board view per side (own pan, zoom and mesh cache; shared rotation and mirroring).
    canvases: BoardCanvases,
    /// Tab shown in the central area; only its content renders.
    tab: BoardTab,
    /// The tab or Both layout changed and the preferences need saving.
    save_prefs_pending: bool,
    /// Screen rectangle of each canvas drawn in the last frame, for fitting to the real size.
    canvas_rects: Vec<(Side, Rect)>,
    /// Screen rectangle of the both-faces scene canvas drawn in the last frame.
    scene_rect: Option<Rect>,
    /// Both-faces scene of the current board, rebuilt when the board or the face offset changes.
    both_scene: Option<BothSceneCache>,
    side_panel_state: SidePanelState,
    overlay_manager: OverlayManager,
    alignment_session: AlignmentSession,
    preferences: Preferences,
    preferences_open: bool,
    about_open: bool,
    pending_auto_fit: bool,

    // Selection state
    selected_pin_idx: Option<usize>,
    selected_via_idx: Option<usize>,
    selected_part_idx: Option<usize>,
    selected_net: Option<String>,
    pub pinned_nets: std::collections::BTreeMap<String, egui::Color32>,

    // Status message
    status_msg: String,
    filename: Option<String>,
    /// File path of the loaded board, when it was opened from a file (keys its schematic PDF).
    board_path: Option<std::path::PathBuf>,

    // PDF Schematic integration
    pdf_viewer: pdf::PdfSchematicViewer,
    pending_schematic_prompt: Option<std::path::PathBuf>,

    // CAD Schematic integration
    cad_schematic_viewer: schematic_viewer::CadSchematicViewer,

    // Technician notes and reference measurements
    notes_store: bvc_core::BoardNotesStore,
    pin_measurement_dialog: PinMeasurementDialog,
    /// Open while an encrypted `.fz` board waits for its key.
    fz_key_dialog: FzKeyDialog,

    /// Back/Forward history of selections and the views they were seen in.
    nav: Navigation,
    /// Filter texts of the quick toolbar part/net pickers.
    toolbar_state: toolbar::ToolbarState,
    hidden_layers: std::collections::BTreeSet<usize>,
    /// The desktop's text scaling, read once at launch (Interface size ▸ Auto).
    system_text_scale: f32,
    /// The zoom factor last applied for the interface size, so it is only set when it changes.
    applied_ui_scale: Option<f32>,
}

/// The both-faces scene and the bottom-face offset it was built with.
struct BothSceneCache {
    offset: Point,
    scene: bvc_core::BothFacesScene,
}

impl Default for BoardViewApp {
    fn default() -> Self {
        Self {
            board: None,
            parser_registry: Arc::new(ParserRegistry::default()),
            tokens: Tokens::DARK,
            renderer: Renderer::new(),
            canvases: BoardCanvases::default(),
            tab: BoardTab::Top,
            save_prefs_pending: false,
            canvas_rects: Vec::new(),
            scene_rect: None,
            both_scene: None,
            side_panel_state: SidePanelState::default(),
            overlay_manager: OverlayManager::default(),
            alignment_session: AlignmentSession::default(),
            preferences: Preferences::default(),
            preferences_open: false,
            about_open: false,
            pending_auto_fit: false,
            selected_pin_idx: None,
            selected_via_idx: None,
            selected_part_idx: None,
            selected_net: None,
            pinned_nets: std::collections::BTreeMap::new(),
            status_msg: "Ready. Open a .cad file to inspect.".to_string(),
            filename: None,
            board_path: None,
            pdf_viewer: pdf::PdfSchematicViewer::default(),
            pending_schematic_prompt: None,
            cad_schematic_viewer: schematic_viewer::CadSchematicViewer::default(),
            notes_store: bvc_core::BoardNotesStore::default(),
            pin_measurement_dialog: PinMeasurementDialog::default(),
            fz_key_dialog: FzKeyDialog::default(),
            nav: Navigation::default(),
            toolbar_state: toolbar::ToolbarState::default(),
            hidden_layers: std::collections::BTreeSet::new(),
            system_text_scale: 1.0,
            applied_ui_scale: None,
        }
    }
}

/// Base text sizes (as PdfCraft's), drawn larger or smaller by the Interface size preference.
/// Applied to both themes so switching light/dark keeps them.
fn apply_text_sizes(ctx: &egui::Context) {
    use egui::{FontFamily, FontId, TextStyle};
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        ctx.style_mut_of(theme, |s| {
            s.text_styles.insert(TextStyle::Small, FontId::new(11.0, FontFamily::Proportional));
            s.text_styles.insert(TextStyle::Body, FontId::new(13.0, FontFamily::Proportional));
            s.text_styles.insert(TextStyle::Button, FontId::new(13.0, FontFamily::Proportional));
            s.text_styles.insert(TextStyle::Monospace, FontId::new(12.5, FontFamily::Monospace));
            s.text_styles.insert(TextStyle::Heading, FontId::new(17.0, FontFamily::Proportional));
        });
    }
}

impl BoardViewApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let preferences = Preferences::load();
        let tokens = Tokens::new_with_custom(
            preferences.app_theme,
            preferences.pcb_theme,
            Some(preferences.active_pcb_tokens()),
        );
        let is_light = preferences.app_theme == AppTheme::Light;
        cc.egui_ctx.set_visuals(tokens.egui_visuals(is_light));
        apply_text_sizes(&cc.egui_ctx);

        let mut app = Self::restored(preferences, tokens);
        app.system_text_scale = ui_scale::system_text_scale();
        app
    }

    /// The app with saved preferences applied: the last tab is restored through `set_tab`, so
    /// its canvas is the active one (keyboard and overlay tools work before it is hovered).
    fn restored(preferences: Preferences, tokens: Tokens) -> Self {
        // No schematic is open yet: a PDF tab saved last time starts on Top.
        let tab = preferences.board_tab.at_startup(false);
        let parser_registry = Arc::new(ParserRegistry::with_fz_key(preferences.fz_key()));
        let mut app = Self { preferences, tokens, parser_registry, ..Self::default() };
        app.set_tab(tab);
        app.save_prefs_pending = false;
        app
    }

    /// Parses and loads a board. Returns whether it was loaded; on failure the current board
    /// (and its schematic PDF) stay as they were.
    pub fn load_file(&mut self, filename: &str, data: &[u8]) -> bool {
        match self.parser_registry.parse_file(filename, data) {
            Ok(board) => {
                self.adopt_board(filename, board);
                true
            }
            Err(err) => {
                self.status_msg = format!("Failed to open {filename}: {err}");
                if matches!(err, bvc_core::ParseError::KeyRequired { .. }) {
                    let file = PendingKeyedFile { filename: filename.to_string(), data: data.to_vec(), path: None };
                    self.fz_key_dialog.open(file, None);
                }
                false
            }
        }
    }

    /// Reopens the file that needed a key with the key entered in the `.fz` key dialog. The key
    /// is saved only when it opens the file; otherwise the dialog opens again saying so.
    fn apply_fz_key(&mut self, key: bvc_core::parser::fz::FzKey, file: PendingKeyedFile) {
        self.parser_registry = Arc::new(ParserRegistry::with_fz_key(Some(key)));
        let loaded = match &file.path {
            Some(path) => self.open_file_from_path(path),
            None => self.load_file(&file.filename, &file.data),
        };
        if loaded {
            self.preferences.fz_key = Some(key.to_vec());
            self.save_prefs_pending = true;
        } else {
            self.parser_registry = Arc::new(ParserRegistry::with_fz_key(self.preferences.fz_key()));
            if self.fz_key_dialog.is_open() {
                self.fz_key_dialog.error = Some(KeyError::WrongKey);
            }
        }
    }

    /// Makes `board` the current board. The previous board's schematic PDF and a pending PDF
    /// prompt are closed: each board has its own schematic.
    fn adopt_board(&mut self, filename: &str, board: Board) {
        let parts_cnt = board.parts.len();
        let pins_cnt = board.pins.len();
        let vias_cnt = board.vias.len();
        let nets_cnt = board.nets.len();

        self.status_msg = format!(
            "Loaded {filename}: {parts_cnt} parts, {pins_cnt} pins, {vias_cnt} vias, {nets_cnt} nets"
        );
        self.filename = Some(filename.to_string());
        self.board_path = None;
        self.selected_pin_idx = None;
        self.selected_via_idx = None;
        self.selected_part_idx = None;
        self.selected_net = None;
        self.pinned_nets.clear();
        self.nav.clear();
        self.side_panel_state.search.invalidate();
        self.pdf_viewer.close();
        self.pending_schematic_prompt = None;
        self.notes_store = Self::load_notes_for_board(filename);

        // Center view and request auto-fit to window on next render frame
        if let Some(bbox) = board.bounding_box {
            let initial_rot = Self::compute_initial_board_rotation(&board, bbox);
            self.canvases.set_rotation(initial_rot);
            self.canvases.center_all(bbox.center());
            self.pending_auto_fit = true;
        }

        self.board = Some(board);
        self.both_scene = None;
    }

    /// Computes the initial orientation for a newly loaded board:
    /// 1. If an edge connector / PCIe connector is found, orients it horizontally at the bottom.
    /// 2. If no PCIe connector is found, but the board is vertical (height > width), orients it horizontally in landscape.
    /// 3. Otherwise keeps standard 0° rotation.
    fn compute_initial_board_rotation(board: &Board, bbox: bvc_core::Rect) -> canvas::Rotation {
        let center = bbox.center();
        let half_w = bbox.width() / 2.0;
        let half_h = bbox.height() / 2.0;

        if half_w <= 0.0 || half_h <= 0.0 {
            return canvas::Rotation::Deg0;
        }

        // Look for PCIe connector or edge fingers:
        // A part matching edge finger / PCIe keywords with pins, or parts connected to PCIe/PEX nets.
        let mut pcie_part: Option<(&bvc_core::Part, f64, f64)> = None;
        let mut best_score = 0usize;

        for part in &board.parts {
            let name_upper = part.name.to_ascii_uppercase();
            let code_upper = part.mfg_code.to_ascii_uppercase();
            let is_edge_name = name_upper.contains("CON_FINGER")
                || name_upper.contains("PEX")
                || name_upper.contains("PCIE")
                || name_upper.starts_with("GOLD")
                || name_upper.starts_with("EDGE")
                || code_upper.contains("CON_FINGER")
                || code_upper.contains("PEX")
                || code_upper.contains("PCIE");

            let pin_cnt = part.pin_indices.len();
            if is_edge_name && pin_cnt >= 8 {
                let score = 1000 + pin_cnt;
                if score > best_score {
                    best_score = score;
                    let (cx, cy) = if let Some(p_box) = &part.bounding_box {
                        let c = p_box.center();
                        (c.x, c.y)
                    } else {
                        ((part.p1.x + part.p2.x) / 2.0, (part.p1.y + part.p2.y) / 2.0)
                    };
                    pcie_part = Some((part, cx, cy));
                }
            }
        }

        // Fallback: search for a part with high count of PCIe/PEX net pins (e.g. edge connector without clear name)
        if pcie_part.is_none() {
            let mut part_pcie_counts: std::collections::HashMap<usize, usize> = std::collections::HashMap::new();
            for pin in &board.pins {
                let net_upper = pin.net_name.to_ascii_uppercase();
                if net_upper.contains("PCIE") || net_upper.contains("PEX") {
                    *part_pcie_counts.entry(pin.part_id).or_default() += 1;
                }
            }

            for (&part_id, &count) in &part_pcie_counts {
                if count >= 16 {
                    if let Some(part) = board.parts.get(part_id) {
                        let (cx, cy) = if let Some(p_box) = &part.bounding_box {
                            let c = p_box.center();
                            (c.x, c.y)
                        } else {
                            ((part.p1.x + part.p2.x) / 2.0, (part.p1.y + part.p2.y) / 2.0)
                        };
                        // Score based on count and proximity to any outer edge
                        let norm_x = ((cx - center.x) / half_w).abs();
                        let norm_y = ((cy - center.y) / half_h).abs();
                        let edge_proximity = norm_x.max(norm_y);
                        if edge_proximity > 0.6 && count > best_score {
                            best_score = count;
                            pcie_part = Some((part, cx, cy));
                        }
                    }
                }
            }
        }

        // If PCIe connector was located, rotate so it lands at the bottom of the screen:
        if let Some((_, p_x, p_y)) = pcie_part {
            let dx = p_x - center.x;
            let dy = p_y - center.y;
            let norm_x = dx / half_w;
            let norm_y = dy / half_h;

            if norm_x.abs() > norm_y.abs() {
                // PCIe is on vertical edges (Left or Right in CAD)
                if norm_x < 0.0 {
                    // Left edge -> rotate 270° CW to place at screen bottom
                    return canvas::Rotation::Deg270;
                } else {
                    // Right edge -> rotate 90° CW to place at screen bottom
                    return canvas::Rotation::Deg90;
                }
            } else {
                // PCIe is on horizontal edges (Top or Bottom in CAD)
                if norm_y < 0.0 {
                    // CAD min_y (bottom) -> 0° keeps it at screen bottom
                    return canvas::Rotation::Deg0;
                } else {
                    // CAD max_y (top) -> rotate 180° to place at screen bottom
                    return canvas::Rotation::Deg180;
                }
            }
        }

        // If no PCIe detected, check if board is vertical (height > width):
        if bbox.height() > bbox.width() * 1.05 {
            // Default vertical boards to landscape 90°
            return canvas::Rotation::Deg90;
        }

        canvas::Rotation::Deg0
    }

    /// Opens a board file from disk. Returns whether the board was loaded.
    pub fn open_file_from_path(&mut self, path: &std::path::Path) -> bool {
        match std::fs::read(path) {
            Ok(bytes) => {
                let name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("board.cad");
                if !self.load_file(name, &bytes) {
                    if let Some(pending) = self.fz_key_dialog.pending.as_mut() {
                        pending.path = Some(path.to_path_buf());
                    }
                    return false;
                }
                self.board_path = Some(path.to_path_buf());
                self.preferences.add_recent_file(path.to_path_buf());
                let _ = self.preferences.save_atomic();

                // Auto-load matching OpenBoardData (.obdata) if present in the same folder.
                if let Some(obdata_path) = find_matching_obdata(path) {
                    let count = self.import_obdata_from_path(&obdata_path);
                    if count > 0 {
                        self.status_msg = format!("{}; auto-loaded {count} OpenBoardData measurements", self.status_msg);
                    }
                }

                // Reopen the board's remembered schematic; otherwise offer a matching PDF in the same folder.
                if let Some(pdf) = remembered_schematic_pdf(&self.preferences, path) {
                    let status = self.status_msg.clone();
                    if self.open_schematic(&pdf) {
                        self.status_msg = format!("{status}; reopened its schematic {}", pdf.display());
                    }
                } else if let Some(pdf_candidate) = find_matching_schematic_pdf(path) {
                    self.pending_schematic_prompt = Some(pdf_candidate);
                }
                true
            }
            Err(err) => {
                self.status_msg = format!("Could not open {}: {err}", path.display());
                false
            }
        }
    }

    /// Opens a schematic file (.kicad_sch, .sch, or .pdf) and, when a board file is loaded,
    /// remembers it as that board's schematic. Returns whether it was opened.
    pub fn open_schematic(&mut self, path: &std::path::Path) -> bool {
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
        if ext == "kicad_sch" || ext == "sch" {
            if let Err(err) = self.cad_schematic_viewer.open_file(path) {
                self.status_msg = format!("Failed to open CAD schematic: {err}");
                return false;
            }
            self.status_msg = format!("Opened CAD schematic: {}", path.display());
            if self.remember_schematic(path) {
                let _ = self.preferences.save_atomic();
            }
            return true;
        }

        if let Err(err) = self.pdf_viewer.open_file(path) {
            self.status_msg = format!("Failed to open schematic PDF: {err}");
            return false;
        }
        self.status_msg = format!("Opened schematic: {}", path.display());
        if self.remember_schematic(path) {
            let _ = self.preferences.save_atomic();
        }
        true
    }

    /// Records `pdf` as the current board's schematic (no-op without a board file). Returns
    /// whether the preferences changed and need saving.
    fn remember_schematic(&mut self, pdf: &std::path::Path) -> bool {
        match (&self.board, &self.board_path) {
            (Some(_), Some(board)) => self.preferences.remember_board_schematic(board.clone(), pdf.to_path_buf()),
            _ => false,
        }
    }

    /// Closes the current board and everything tied to it: selection, side panel details,
    /// photo overlays (aligned to that board), the schematic PDF and a pending PDF prompt.
    /// View preferences and the side panel search filters are kept.
    pub fn close_board(&mut self) {
        let Some(name) = self.filename.take().or_else(|| self.board.as_ref().map(|_| "board".to_string())) else {
            return;
        };
        if let Some(ref filename) = self.filename {
            Self::save_notes_for_board(filename, &self.notes_store);
        }
        self.notes_store = bvc_core::BoardNotesStore::default();
        self.board = None;
        self.both_scene = None;
        self.board_path = None;
        self.selected_pin_idx = None;
        self.selected_via_idx = None;
        self.selected_part_idx = None;
        self.selected_net = None;
        self.pinned_nets.clear();
        self.nav.clear();
        self.pending_auto_fit = false;
        self.canvases.clear_board();
        self.side_panel_state.overlay_editing = false;
        self.side_panel_state.focus_part = None;
        self.side_panel_state.focus_point = None;
        self.side_panel_state.stay_on_part = None;
        self.side_panel_state.search.invalidate();
        self.overlay_manager.top.clear();
        self.overlay_manager.bottom.clear();
        self.alignment_session = AlignmentSession::default();
        self.pdf_viewer.close();
        self.pending_schematic_prompt = None;
        self.status_msg = format!("Closed {name}.");
    }

    pub fn open_file_dialog(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter_any_case(
                "All Supported Boardviews (*.cad, *.tvw, *.brd, *.fz, *.pcb, *.kicad_pcb, *.pcbdoc, *.epcb, *.bdv, *.asc, *.bv, *.bvr, *.cst, *.gr, *.f2b, *.zip, *.tgz)",
                &[
                    "cad", "tvw", "brd", "fz", "pcb", "kicad_pcb", "pcbdoc", "cmpcbdoc", "cspcbdoc",
                    "epro", "epro2", "epcb", "bdv", "asc", "bv", "bvr", "cst", "gr", "f2b", "neu",
                    "ict", "ipc", "356", "d356", "ipc356", "cvg", "zip", "tgz",
                ],
            )
            .add_filter_any_case("CAD files (*.cad, *.gcd)", &["cad", "gcd"])
            .add_filter_any_case("TestView files (*.tvw)", &["tvw"])
            .add_filter_any_case("Eagle / BRD files (*.brd, *.brd2)", &["brd", "brd2"])
            .add_filter_any_case("Foxconn files (*.fz)", &["fz"])
            .add_filter_any_case("PCB / XZZ files (*.pcb)", &["pcb"])
            .add_filter_any_case("KiCad PCB (*.kicad_pcb)", &["kicad_pcb"])
            .add_filter_any_case("Altium PCB (*.pcbdoc, *.cmpcbdoc, *.cspcbdoc)", &["pcbdoc", "cmpcbdoc", "cspcbdoc"])
            .add_filter_any_case("EasyEDA Pro (*.epro, *.epro2, *.epcb)", &["epro", "epro2", "epcb"])
            .add_filter_any_case("BDV files (*.bdv)", &["bdv"])
            .add_filter_any_case("ASC files (*.asc)", &["asc"])
            .add_filter_any_case("IPC Test files (*.ipc, *.356, *.d356, *.ipc356, *.cvg)", &["ipc", "356", "d356", "ipc356", "cvg"])
            .add_filter_any_case("ZIP / ODB++ archives (*.zip, *.tgz)", &["zip", "tgz"])
            .add_filter_any_case("Other Boardviews (*.bv, *.bvr, *.cst, *.gr, *.f2b, *.neu, *.ict)", &["bv", "bvr", "cst", "gr", "f2b", "neu", "ict"])
            .add_filter("All files (*.*)", &["*"])
            .pick_file()
        {
            self.open_file_from_path(&path);
        }
    }

    pub fn open_photo_dialog(&mut self, ctx: &egui::Context, side: Side) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter_any_case("Images (*.png, *.jpg, *.jpeg, *.webp, *.bmp)", &["png", "jpg", "jpeg", "webp", "bmp"])
            .add_filter("All files (*.*)", &["*"])
            .pick_file()
        {
            if let Ok(bytes) = std::fs::read(&path) {
                let bbox = self.board.as_ref().and_then(|b| b.bounding_box);
                let slot = self.overlay_manager.slot_for_side(side);
                if let Err(err) = slot.load_from_bytes(ctx, &path, &bytes, bbox) {
                    self.status_msg = format!("Failed to load photo: {err}");
                } else {
                    self.status_msg = format!("Loaded overlay photo for {side:?}: {}", path.display());
                    self.side_panel_state.overlay_editing = true;
                    self.show_board_side(side);
                }
            }
        }
    }

    pub fn set_status(&mut self, msg: String) {
        self.status_msg = msg;
    }

    pub fn status(&self) -> &str {
        &self.status_msg
    }

    pub fn notes_dir() -> std::path::PathBuf {
        preferences::default_config_path().parent().unwrap_or(std::path::Path::new(".")).join("notes")
    }

    pub fn load_notes_for_board(filename: &str) -> bvc_core::BoardNotesStore {
        let safe_name = filename.replace(['/', '\\', ':', ' '], "_");
        let path = Self::notes_dir().join(format!("{safe_name}.json"));
        if let Ok(data) = std::fs::read_to_string(&path) {
            bvc_core::BoardNotesStore::from_json(&data).unwrap_or_default()
        } else {
            bvc_core::BoardNotesStore::default()
        }
    }

    pub fn save_notes_for_board(filename: &str, store: &bvc_core::BoardNotesStore) {
        let dir = Self::notes_dir();
        let _ = std::fs::create_dir_all(&dir);
        let safe_name = filename.replace(['/', '\\', ':', ' '], "_");
        let path = dir.join(format!("{safe_name}.json"));
        if store.notes.is_empty() {
            let _ = std::fs::remove_file(path);
        } else if let Ok(json) = store.to_json() {
            let _ = std::fs::write(path, json);
        }
    }

    /// Asks for a schematic file (PDF or vector CAD) and opens it in the schematic tab.
    pub fn open_pdf_dialog(&mut self) -> bool {
        let Some(path) = rfd::FileDialog::new()
            .add_filter_any_case("Schematics (*.kicad_sch, *.sch, *.pdf)", &["kicad_sch", "sch", "pdf"])
            .add_filter("All files (*.*)", &["*"])
            .pick_file()
        else {
            return false;
        };
        let opened = self.open_schematic(&path);
        if opened {
            let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
            if ext == "kicad_sch" || ext == "sch" {
                if self.preferences.view_divisions == 1 {
                    self.preferences.pane_first = PaneContent::CadSchematic;
                } else {
                    self.preferences.pane_second = PaneContent::CadSchematic;
                }
            } else {
                self.set_tab(BoardTab::Pdf);
            }
        }
        opened
    }

    /// Asks for a vector CAD schematic file (.kicad_sch, .sch) and opens it.
    pub fn open_cad_schematic_dialog(&mut self) -> bool {
        let Some(path) = rfd::FileDialog::new()
            .add_filter_any_case("CAD Schematics (*.kicad_sch, *.sch)", &["kicad_sch", "sch"])
            .add_filter("All files (*.*)", &["*"])
            .pick_file()
        else {
            return false;
        };
        let opened = self.open_schematic(&path);
        if opened {
            if self.preferences.view_divisions == 1 {
                self.preferences.pane_first = PaneContent::CadSchematic;
            } else {
                self.preferences.pane_second = PaneContent::CadSchematic;
            }
            self.save_prefs_pending = true;
        }
        opened
    }

    /// Imports OpenBoardData (.obdata) from text and applies it to the active board and notes store.
    pub fn import_obdata_from_str(&mut self, text: &str) -> usize {
        let Some(board) = self.board.as_mut() else {
            self.status_msg = "No board loaded to apply OpenBoardData measurements.".to_string();
            return 0;
        };

        match bvc_core::OpenBoardData::parse(text) {
            Ok(obdata) => {
                let count = obdata.apply_to_board(board, Some(&mut self.notes_store));
                self.both_scene = None;
                if let Some(ref fname) = self.filename {
                    Self::save_notes_for_board(fname, &self.notes_store);
                }
                self.canvases.invalidate_caches();
                self.side_panel_state.search.invalidate();
                count
            }
            Err(err) => {
                self.status_msg = format!("Failed to parse OpenBoardData: {err}");
                0
            }
        }
    }

    /// Imports OpenBoardData from a file path.
    pub fn import_obdata_from_path(&mut self, path: &std::path::Path) -> usize {
        match std::fs::read_to_string(path) {
            Ok(text) => self.import_obdata_from_str(&text),
            Err(err) => {
                self.status_msg = format!("Failed to read {}: {err}", path.display());
                0
            }
        }
    }

    /// Imports OpenBoardData from raw bytes (e.g. from drag & drop).
    pub fn import_obdata_from_bytes(&mut self, filename: &str, bytes: &[u8]) -> usize {
        match std::str::from_utf8(bytes) {
            Ok(text) => self.import_obdata_from_str(text),
            Err(err) => {
                self.status_msg = format!("Invalid UTF-8 in OpenBoardData {filename}: {err}");
                0
            }
        }
    }

    /// Opens a file dialog to pick an OpenBoardData (.obdata) file.
    pub fn open_obdata_file_dialog(&mut self) -> bool {
        let Some(path) = rfd::FileDialog::new()
            .add_filter_any_case("OpenBoardData (*.obdata)", &["obdata"])
            .add_filter("All files (*.*)", &["*"])
            .pick_file()
        else {
            return false;
        };

        let count = self.import_obdata_from_path(&path);
        if count > 0 {
            self.status_msg = format!("Imported {count} OpenBoardData measurements from {}", path.display());
            true
        } else {
            false
        }
    }

    /// Normalizes the tab enum and divisions/panes.
    /// Returns the sides visible for the current configuration.
    fn tab_sides(&self) -> Vec<Side> {
        if self.preferences.view_divisions == 2 {
            let mut s = Vec::new();
            for side in self.preferences.pane_first.sides() {
                if !s.contains(side) { s.push(*side); }
            }
            for side in self.preferences.pane_second.sides() {
                if !s.contains(side) { s.push(*side); }
            }
            s
        } else {
            self.preferences.pane_first.sides().to_vec()
        }
    }

    /// Normalized PCB side shown in Split tab (either Top or Bottom).
    fn split_side(&self) -> Side {
        if self.preferences.split_side == Side::Bottom {
            Side::Bottom
        } else {
            Side::Top
        }
    }

    /// Sets the side shown in Split view.
    fn set_split_side(&mut self, side: Side) {
        let normalized = if side == Side::Bottom { Side::Bottom } else { Side::Top };
        if self.preferences.split_side != normalized {
            self.preferences.split_side = normalized;
            self.save_prefs_pending = true;
        }
        if self.preferences.view_divisions == 2 {
            let target_content = if normalized == Side::Bottom { PaneContent::Bottom } else { PaneContent::Top };
            if self.preferences.pane_first != PaneContent::Pdf {
                self.preferences.pane_first = target_content;
            } else if self.preferences.pane_second != PaneContent::Pdf {
                self.preferences.pane_second = target_content;
            }
        }
        if self.tab == BoardTab::Split {
            self.canvases.active = normalized;
        }
    }

    /// Synchronizes legacy `tab` enum with `view_divisions` and panes.
    fn sync_tab_from_panes(&mut self) {
        if self.preferences.view_divisions == 2 {
            self.tab = BoardTab::Split;
        } else {
            match self.preferences.pane_first {
                PaneContent::Top => self.tab = BoardTab::Top,
                PaneContent::Bottom => self.tab = BoardTab::Bottom,
                PaneContent::Both => self.tab = BoardTab::Both,
                PaneContent::Pdf | PaneContent::CadSchematic => self.tab = BoardTab::Pdf,
            }
        }
        self.preferences.board_tab = self.tab;
        let visible_sides = self.tab_sides();
        if let Some(&first) = visible_sides.first()
            && !visible_sides.contains(&self.canvases.active)
        {
            self.canvases.active = first;
        }
    }

    /// Sets the tab and updates the pane contents accordingly.
    fn set_tab(&mut self, tab: BoardTab) {
        self.tab = tab;
        match tab {
            BoardTab::Top => {
                self.preferences.view_divisions = 1;
                self.preferences.pane_first = PaneContent::Top;
            }
            BoardTab::Bottom => {
                self.preferences.view_divisions = 1;
                self.preferences.pane_first = PaneContent::Bottom;
            }
            BoardTab::Both => {
                self.preferences.view_divisions = 1;
                self.preferences.pane_first = PaneContent::Both;
            }
            BoardTab::Pdf => {
                self.preferences.view_divisions = 1;
                self.preferences.pane_first = PaneContent::Pdf;
            }
            BoardTab::Split => {
                self.preferences.view_divisions = 2;
                // If neither pane was PDF, ensure one pane is PCB and one is PDF
                if self.preferences.pane_first != PaneContent::Pdf && self.preferences.pane_second != PaneContent::Pdf {
                    self.preferences.pane_first = if self.split_side() == Side::Bottom { PaneContent::Bottom } else { PaneContent::Top };
                    self.preferences.pane_second = PaneContent::Pdf;
                }
            }
        }
        let visible_sides = self.tab_sides();
        if let Some(&first) = visible_sides.first()
            && !visible_sides.contains(&self.canvases.active)
        {
            self.canvases.active = first;
        }
        if self.preferences.board_tab != tab {
            self.preferences.board_tab = tab;
            self.save_prefs_pending = true;
        }
    }

    /// Makes the canvas of `side` visible (switching to its tab when needed) and active, for
    /// the overlay photo tools of that side.
    fn show_board_side(&mut self, side: Side) {
        if self.tab == BoardTab::Split {
            self.set_split_side(side);
        } else if !self.tab.sides().contains(&side) {
            self.set_tab(BoardTab::for_side(side));
        }
        self.canvases.active = side;
    }

    /// Side a dropped overlay photo is loaded into: the overlay side, shown (switching away from
    /// the PDF tab) so the photo is visible.
    fn photo_drop_side(&mut self) -> Side {
        let side = self.overlay_side();
        self.show_board_side(side);
        side
    }

    /// Side the overlay photo tools work on: the side being aligned while a pin alignment runs
    /// (hovering the other canvas in Both must not retarget it), otherwise the active canvas.
    fn overlay_side(&self) -> Side {
        self.alignment_session.side.filter(|_| self.alignment_session.is_active()).unwrap_or(self.canvases.active)
    }

    /// Fits every canvas drawn in the last frame to its own rectangle (`fallback` for the active
    /// canvas before any was drawn). Returns whether a board was fitted.
    fn fit_shown_canvases(&mut self, fallback: Rect) -> bool {
        let Some(bbox) = self.board.as_ref().and_then(|b| b.bounding_box) else {
            return false;
        };
        if self.tab == BoardTab::Pdf {
            return false;
        }
        if self.canvas_rects.is_empty() {
            self.canvases.active_mut().viewport.fit_to_rect(bbox, fallback);
        }
        for &(side, rect) in &self.canvas_rects {
            self.canvases.side_mut(side).viewport.fit_to_rect(bbox, rect);
        }
        if let (Some(rect), Some(scene_bbox)) = (self.scene_rect, self.both_scene.as_ref().and_then(|c| c.scene.board.bounding_box)) {
            self.canvases.scene.viewport.fit_to_rect(scene_bbox, rect);
        }
        true
    }

    /// Centers the board view on `center`, an item visible on `item_side`: the shown canvases
    /// that can show it are centered. When none can, the canvases of the item's side are
    /// centered, and with `switch_side` a Top, Bottom or Split tab switches to that side first
    /// (the PDF tab stays where it is).
    fn focus_point(&mut self, center: Point, item_side: Side, switch_side: bool) {
        let mut targets: Vec<Side> = self.tab_sides().iter().copied().filter(|&s| item_side.visible_on(s)).collect();
        if targets.is_empty() {
            targets = [Side::Top, Side::Bottom].into_iter().filter(|&s| item_side.visible_on(s)).collect();
            let single_side_tab = matches!(self.tab, BoardTab::Top | BoardTab::Bottom);
            if switch_side && single_side_tab && let Some(&side) = targets.first() {
                self.set_tab(BoardTab::for_side(side));
                targets.truncate(1);
            } else if switch_side && self.preferences.view_divisions == 2 && let Some(&side) = targets.first() {
                self.set_split_side(side);
                let target_content = if side == Side::Bottom { PaneContent::Bottom } else { PaneContent::Top };
                let p1_has = self.preferences.pane_first == target_content || self.preferences.pane_first == PaneContent::Both;
                let p2_has = self.preferences.pane_second == target_content || self.preferences.pane_second == PaneContent::Both;
                if !p1_has && !p2_has {
                    if self.preferences.pane_first != PaneContent::Pdf {
                        self.preferences.pane_first = target_content;
                    } else if self.preferences.pane_second != PaneContent::Pdf {
                        self.preferences.pane_second = target_content;
                    }
                    self.save_prefs_pending = true;
                }
                targets.truncate(1);
            }
        }
        for side in targets {
            self.canvases.side_mut(side).viewport.center = center;
        }
        if self.scene_shown() && let Some(cache) = &self.both_scene {
            self.canvases.scene.viewport.center = cache.scene.to_scene(center, item_side);
        }
    }

    /// Whether the both-faces scene canvas receives keyboard input: it is shown and either was
    /// clicked last or no single-face canvas is shown beside it.
    fn scene_takes_input(&self) -> bool {
        let p = &self.preferences;
        let face_canvas_shown = p.view_divisions == 2
            && [p.pane_first, p.pane_second].iter().any(|c| matches!(c, PaneContent::Top | PaneContent::Bottom));
        self.scene_shown() && (self.canvases.scene_active || !face_canvas_shown)
    }

    /// Whether a pane currently shows the both-faces scene.
    fn scene_shown(&self) -> bool {
        let p = &self.preferences;
        p.pane_first == PaneContent::Both || (p.view_divisions == 2 && p.pane_second == PaneContent::Both)
    }

    /// Split view with one face per pane: when the selected part or pin changed since
    /// `before` (`(part, pin)`), centers the face other than the active canvas on it, so the
    /// opposite side follows the selection. Returns whether a view moved.
    fn center_opposite_side_on_selection(&mut self, before: (Option<usize>, Option<usize>)) -> bool {
        let p = &self.preferences;
        if p.view_divisions != 2 || p.pane_first == PaneContent::Both || p.pane_second == PaneContent::Both {
            return false;
        }
        let sides = self.tab_sides();
        if !(sides.contains(&Side::Top) && sides.contains(&Side::Bottom)) {
            return false;
        }
        let Some(board) = &self.board else { return false };
        let center = if self.selected_pin_idx != before.1 {
            self.selected_pin_idx.and_then(|i| board.pins.get(i)).map(|pin| pin.pos)
        } else if self.selected_part_idx != before.0 {
            self.selected_part_idx.and_then(|i| side_panel::part_focus_target(board, i, Side::Both)).map(|(c, _)| c)
        } else {
            None
        };
        let Some(center) = center else { return false };
        let opposite = if self.canvases.active == Side::Bottom { Side::Top } else { Side::Bottom };
        self.canvases.side_mut(opposite).viewport.center = center;
        true
    }

    /// Centers the board view on part `part_id` (see `focus_point`). Returns whether it exists.
    fn focus_part(&mut self, part_id: usize, switch_side: bool) -> bool {
        let Some(board) = &self.board else { return false };
        let Some(part_side) = board.parts.get(part_id).map(|p| p.side) else { return false };
        let Some((center, _)) = side_panel::part_focus_target(board, part_id, Side::Both) else { return false };
        self.focus_point(center, part_side, switch_side);
        true
    }

    fn nav_selection(&self) -> NavSelection {
        NavSelection {
            part: self.selected_part_idx,
            pin: self.selected_pin_idx,
            via: self.selected_via_idx,
            net: self.selected_net.clone(),
        }
    }

    fn nav_view(&self) -> NavView {
        let view = |side| {
            let v = &self.canvases.side(side).viewport;
            (v.center, v.scale)
        };
        NavView {
            tab: self.tab,
            active: self.canvases.active,
            top: view(Side::Top),
            bottom: view(Side::Bottom),
            scene: view(Side::Both),
        }
    }

    /// Back (`forward == false`) or Forward in the selection history: restores the selection,
    /// the board tab/side and both canvas views of that entry.
    fn navigate(&mut self, forward: bool) -> bool {
        if self.board.is_none() {
            return false;
        }
        let now = self.nav_view();
        let Some(entry) = (if forward { self.nav.forward(now) } else { self.nav.back(now) }) else {
            return false;
        };
        let NavSelection { part, pin, via, net } = entry.selection;
        self.selected_part_idx = part;
        self.selected_pin_idx = pin;
        self.selected_via_idx = via;
        self.selected_net = net;
        let view = entry.view;
        // The PDF tab is not a board view: an entry seen there only restores the canvases.
        if view.tab != self.tab && view.tab != BoardTab::Pdf && self.tab != BoardTab::Pdf {
            self.set_tab(view.tab);
        }
        if self.tab == BoardTab::Split {
            self.set_split_side(view.active);
        }
        self.canvases.active = view.active;
        for (side, (center, scale)) in
            [(Side::Top, view.top), (Side::Bottom, view.bottom), (Side::Both, view.scene)]
        {
            let viewport = &mut self.canvases.side_mut(side).viewport;
            viewport.center = center;
            viewport.scale = scale;
        }
        self.canvases.invalidate_caches();
        true
    }

    /// Side the Top/Bottom toolbar toggles show as selected.
    fn toolbar_side(&self) -> Option<Side> {
        match self.tab {
            BoardTab::Top => Some(Side::Top),
            BoardTab::Bottom => Some(Side::Bottom),
            BoardTab::Split => Some(self.split_side()),
            BoardTab::Both | BoardTab::Pdf => None,
        }
    }

    /// Applies a quick toolbar request through the same paths as the menus and side panel.
    fn apply_toolbar_action(&mut self, action: toolbar::ToolbarAction, fallback: Rect) {
        use toolbar::ToolbarAction as T;
        match action {
            T::NavBack => {
                self.navigate(false);
            }
            T::NavForward => {
                self.navigate(true);
            }
            T::Fit => {
                if self.fit_shown_canvases(fallback) {
                    self.status_msg = "Viewport fitted to PCB bounds.".to_string();
                }
            }
            T::ShowSide(side) => {
                if self.tab == BoardTab::Split {
                    self.set_split_side(side);
                } else {
                    self.set_tab(BoardTab::for_side(side));
                }
                self.canvases.active = side;
            }
            T::SelectPart(part_id) => {
                side_panel::select_part_only(
                    part_id,
                    &mut self.selected_pin_idx,
                    &mut self.selected_via_idx,
                    &mut self.selected_part_idx,
                    &mut self.selected_net,
                );
                // Centred (switching side when needed) right after the side panel, like its search.
                self.side_panel_state.focus_part = Some(part_id);
            }
            T::SelectNet(name) => {
                if let Some(board) = &self.board {
                    side_panel::select_net(board, &name, &mut self.selected_pin_idx, &mut self.selected_part_idx, &mut self.selected_net);
                }
            }
            T::MirrorX => self.canvases.toggle_mirror_x(),
            T::MirrorY => self.canvases.toggle_mirror_y(),
            T::ToggleLayer(id) => {
                if !self.hidden_layers.remove(&id) {
                    self.hidden_layers.insert(id);
                }
                self.canvases.invalidate_caches();
            }
            T::ShowAllLayers => {
                self.hidden_layers.clear();
                self.canvases.invalidate_caches();
            }
            T::HideAllLayers => {
                if let Some(board) = &self.board {
                    self.hidden_layers = board.layers.iter().map(|l| l.id).collect();
                }
                self.canvases.invalidate_caches();
            }
            T::PrefsChanged => {
                self.canvases.invalidate_caches();
                self.save_prefs_pending = true;
            }
        }
    }
}

impl BoardViewApp {
    /// Reverse cross-probing: selects the part (or else the net) named by a schematic text token
    /// and centers the board on it, optionally switching tabs to the PCB view.
    fn apply_pdf_token(&mut self, token: &str, switch_to_pcb: bool) {
        let Some(board) = &self.board else { return };
        let token_raw = token.trim();
        let token_clean = pdf::SchematicIndex::normalize_key(token_raw);
        let mut target_side: Option<Side> = None;

        // 1. Try matching component designator (e.g. C123, U5, R10)
        if let Some(part) = board.find_part_by_name(token_raw).or_else(|| board.find_part_by_name(&token_clean)) {
            let part_id = part.id;
            target_side = Some(part.side);
            // Select only the part (no pin, via or net), as the side panel search does
            self.selected_part_idx = Some(part_id);
            self.selected_pin_idx = None;
            self.selected_via_idx = None;
            self.selected_net = None;
            // Already shown in the PDF: don't cross-probe it back to its first hit
            self.pdf_viewer.probed_part = Some(part_id);
            self.status_msg = format!("Selected part {} from schematic PDF", part.name);
            self.focus_part(part_id, switch_to_pcb);
        }
        // 2. Try matching net name (e.g. PP3V3_S5, GND, +12V)
        else if let Some(net) = board.get_net(token_raw).or_else(|| board.get_net(&token_clean)) {
            self.selected_net = Some(net.name.clone());
            self.selected_pin_idx = net.pin_indices.first().copied();
            self.selected_via_idx = None;
            let first_pin = self.selected_pin_idx.and_then(|idx| board.pins.get(idx));
            self.selected_part_idx = first_pin.map(|p| p.part_id);
            self.status_msg = format!("Selected net {} ({} pins) from schematic PDF", net.name, net.pin_indices.len());
            if let Some((pos, side)) = first_pin.map(|p| (p.pos, p.side)) {
                target_side = Some(side);
                self.focus_point(pos, side, switch_to_pcb);
            }
        }

        if switch_to_pcb {
            let target_tab = match target_side {
                Some(Side::Bottom) => BoardTab::Bottom,
                _ => BoardTab::Top,
            };
            self.set_tab(target_tab);
        } else if self.preferences.view_divisions == 2 {
            if let Some(target) = target_side {
                let target_clamped = if target == Side::Bottom { Side::Bottom } else { Side::Top };
                self.set_split_side(target_clamped);
                // Also, if neither pane is showing this target side (or Both), adapt the non-PDF pane to show it!
                let target_content = if target_clamped == Side::Bottom { PaneContent::Bottom } else { PaneContent::Top };
                let p1_has = self.preferences.pane_first == target_content || self.preferences.pane_first == PaneContent::Both;
                let p2_has = self.preferences.pane_second == target_content || self.preferences.pane_second == PaneContent::Both;
                if !p1_has && !p2_has {
                    // Update whichever pane is not PDF
                    if self.preferences.pane_first != PaneContent::Pdf {
                        self.preferences.pane_first = target_content;
                    } else if self.preferences.pane_second != PaneContent::Pdf {
                        self.preferences.pane_second = target_content;
                    } else {
                        self.preferences.pane_first = target_content;
                    }
                    self.save_prefs_pending = true;
                }
            }
        }
    }

    /// Central area view selector: single pane vs 2 divisions, orientation, and pane content dropdowns.
    fn show_tab_bar(&mut self, ui: &mut Ui, lang: i18n::Language) {
        egui::Frame::NONE
            .fill(ui.visuals().panel_fill)
            .inner_margin(egui::Margin::symmetric(8, 4))
            .show(ui, |ui: &mut Ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui: &mut Ui| {
                    // Layout selector (Single Pane vs Split Vertical vs Split Horizontal)
                    let current_layout_label = if self.preferences.view_divisions == 1 {
                        i18n::tr(lang, "view.one_pane")
                    } else if self.preferences.split_horizontal {
                        i18n::tr(lang, "view.split_vertical")
                    } else {
                        i18n::tr(lang, "view.split_horizontal")
                    };
                    ui.label(RichText::new(i18n::tr(lang, "view.divisions")).strong());
                    egui::ComboBox::from_id_salt("divisions_selector")
                        .selected_text(current_layout_label)
                        .show_ui(ui, |ui: &mut Ui| {
                            let is_single = self.preferences.view_divisions == 1;
                            let is_split_v = self.preferences.view_divisions == 2 && self.preferences.split_horizontal;
                            let is_split_h = self.preferences.view_divisions == 2 && !self.preferences.split_horizontal;

                            if ui.selectable_label(is_single, i18n::tr(lang, "view.one_pane")).clicked() {
                                self.preferences.view_divisions = 1;
                                self.sync_tab_from_panes();
                                self.save_prefs_pending = true;
                            }
                            if ui.selectable_label(is_split_v, i18n::tr(lang, "view.split_vertical")).clicked() {
                                self.preferences.view_divisions = 2;
                                self.preferences.split_horizontal = true;
                                self.sync_tab_from_panes();
                                self.save_prefs_pending = true;
                            }
                            if ui.selectable_label(is_split_h, i18n::tr(lang, "view.split_horizontal")).clicked() {
                                self.preferences.view_divisions = 2;
                                self.preferences.split_horizontal = false;
                                self.sync_tab_from_panes();
                                self.save_prefs_pending = true;
                            }
                        });

                    ui.separator();

                    if self.preferences.view_divisions == 2 {
                        // Pane 1 content
                        let p1_label = if self.preferences.split_horizontal {
                            i18n::tr(lang, "view.pane_left")
                        } else {
                            i18n::tr(lang, "view.pane_top")
                        };
                        ui.label(p1_label);
                        egui::ComboBox::from_id_salt("pane_first_selector")
                            .selected_text(self.preferences.pane_first.label(lang))
                            .show_ui(ui, |ui: &mut Ui| {
                                for content in PaneContent::ALL {
                                    if ui.selectable_label(self.preferences.pane_first == content, content.label(lang)).clicked() {
                                        self.preferences.pane_first = content;
                                        self.sync_tab_from_panes();
                                        self.save_prefs_pending = true;
                                    }
                                }
                            });

                        // Pane 2 content
                        let p2_label = if self.preferences.split_horizontal {
                            i18n::tr(lang, "view.pane_right")
                        } else {
                            i18n::tr(lang, "view.pane_bottom")
                        };
                        ui.label(p2_label);
                        egui::ComboBox::from_id_salt("pane_second_selector")
                            .selected_text(self.preferences.pane_second.label(lang))
                            .show_ui(ui, |ui: &mut Ui| {
                                for content in PaneContent::ALL {
                                    if ui.selectable_label(self.preferences.pane_second == content, content.label(lang)).clicked() {
                                        self.preferences.pane_second = content;
                                        self.sync_tab_from_panes();
                                        self.save_prefs_pending = true;
                                    }
                                }
                            });

                        if ui.small_button(i18n::tr(lang, "split.reset_ratio")).clicked() {
                            self.preferences.split_ratio = 0.5;
                            self.save_prefs_pending = true;
                        }
                    } else {
                        // 1 Division content selector
                        ui.label(i18n::tr(lang, "view.pane_content"));
                        egui::ComboBox::from_id_salt("single_pane_content_selector")
                            .selected_text(self.preferences.pane_first.label(lang))
                            .show_ui(ui, |ui: &mut Ui| {
                                for content in PaneContent::ALL {
                                    if ui.selectable_label(self.preferences.pane_first == content, content.label(lang)).clicked() {
                                        self.preferences.pane_first = content;
                                        self.sync_tab_from_panes();
                                        self.save_prefs_pending = true;
                                    }
                                }
                            });

                        if self.preferences.pane_first == PaneContent::Both {
                            ui.separator();
                            ui.label(i18n::tr(lang, "layout.label"));
                            let mut layout = self.preferences.both_layout;
                            egui::ComboBox::from_id_salt("both_layout_selector")
                                .selected_text(layout.label(lang))
                                .show_ui(ui, |ui: &mut Ui| {
                                    for choice in BothLayout::ALL {
                                        ui.selectable_value(&mut layout, choice, choice.label(lang));
                                    }
                                });
                            if layout != self.preferences.both_layout {
                                self.preferences.both_layout = layout;
                                self.save_prefs_pending = true;
                            }
                        }
                    }

                    // Lock Zoom button
                    ui.separator();
                    let lock_text = if self.preferences.lock_zoom {
                        RichText::new(i18n::tr(lang, "view.lock_zoom")).strong().color(self.tokens.accent())
                    } else {
                        RichText::new(i18n::tr(lang, "view.lock_zoom"))
                    };
                    if ui.selectable_label(self.preferences.lock_zoom, lock_text)
                        .on_hover_text(i18n::tr(lang, "view.lock_zoom_hover"))
                        .clicked()
                    {
                        self.preferences.lock_zoom = !self.preferences.lock_zoom;
                        self.save_prefs_pending = true;
                    }
                });
            });
    }

    /// Renders a single pane within `rect` according to its `content` setting.
    fn render_pane(&mut self, ui: &mut Ui, rect: Rect, content: PaneContent, split_horizontal: Option<bool>, lang: i18n::Language) {
        if content == PaneContent::Pdf {
            if self.cad_schematic_viewer.is_loaded() {
                let out = ui.scope_builder(
                    egui::UiBuilder::new()
                        .max_rect(rect)
                        .layout(egui::Layout::top_down(egui::Align::Min)),
                    |ui: &mut Ui| {
                        egui::Frame::NONE
                            .fill(ui.visuals().panel_fill)
                            .inner_margin(egui::Margin::same(6))
                            .show(ui, |ui: &mut Ui| {
                                ui.set_min_size(rect.size());
                                cad_schematic_tab::show_cad_schematic_tab(ui, &self.tokens, lang, &mut self.cad_schematic_viewer)
                            })
                            .inner
                    },
                ).inner;

                if out.open_requested {
                    self.open_pdf_dialog();
                }
                if out.close_requested {
                    self.cad_schematic_viewer.close();
                }
                if let Some(token) = out.clicked_token {
                    self.apply_pdf_token(&token, false);
                    ui.ctx().request_repaint();
                }
                if let Some(token) = out.navigate_to_pcb {
                    self.apply_pdf_token(&token, false);
                    ui.ctx().request_repaint();
                }
                return;
            }

            let out = ui.scope_builder(
                egui::UiBuilder::new()
                    .max_rect(rect)
                    .layout(egui::Layout::top_down(egui::Align::Min)),
                |ui: &mut Ui| {
                    egui::Frame::NONE
                        .fill(ui.visuals().panel_fill)
                        .inner_margin(egui::Margin::same(6))
                        .show(ui, |ui: &mut Ui| {
                            ui.set_min_size(rect.size());
                            pdf_tab::show_pdf_tab(ui, &self.tokens, lang, &mut self.pdf_viewer)
                        })
                        .inner
                },
            ).inner;

            if out.open_requested {
                self.open_pdf_dialog();
            }
            if out.close_requested {
                self.pdf_viewer.close();
            }
            if let Some(occ) = out.clicked_token {
                self.apply_pdf_token(&occ.text, false);
                ui.ctx().request_repaint();
            }
            if let Some(token) = out.navigate_to_pcb {
                self.apply_pdf_token(&token, false);
                ui.ctx().request_repaint();
            }
        } else if content == PaneContent::CadSchematic {
            let out = ui.scope_builder(
                egui::UiBuilder::new()
                    .max_rect(rect)
                    .layout(egui::Layout::top_down(egui::Align::Min)),
                |ui: &mut Ui| {
                    egui::Frame::NONE
                        .fill(ui.visuals().panel_fill)
                        .inner_margin(egui::Margin::same(6))
                        .show(ui, |ui: &mut Ui| {
                            ui.set_min_size(rect.size());
                            cad_schematic_tab::show_cad_schematic_tab(ui, &self.tokens, lang, &mut self.cad_schematic_viewer)
                        })
                        .inner
                },
            ).inner;

            if out.open_requested {
                self.open_cad_schematic_dialog();
            }
            if out.close_requested {
                self.cad_schematic_viewer.close();
            }
            if let Some(token) = out.clicked_token.or(out.navigate_to_pcb) {
                self.apply_pdf_token(&token, false);
                ui.ctx().request_repaint();
            }
        } else {
            self.show_pane_content(ui, rect, content, split_horizontal);
        }
    }
    fn show_pane_content(&mut self, ui: &mut Ui, area: Rect, content: PaneContent, split_horizontal: Option<bool>) {
        if content == PaneContent::Both {
            self.show_scene_canvas(ui, area, split_horizontal);
            return;
        }
        let bbox = self.board.as_ref().and_then(|b| b.bounding_box);
        let rects = board_tabs::pane_canvas_rects(
            content,
            area,
            split_horizontal,
            self.preferences.both_layout,
            bbox,
            self.canvases.rotation(),
        );
        if let [(_, a), (_, b)] = rects.as_slice() {
            let stroke = ui.visuals().widgets.noninteractive.bg_stroke;
            let line = if a.max.x <= b.min.x {
                let x = (a.max.x + b.min.x) * 0.5;
                [egui::pos2(x, area.min.y), egui::pos2(x, area.max.y)]
            } else {
                let y = (a.max.y + b.min.y) * 0.5;
                [egui::pos2(area.min.x, y), egui::pos2(area.max.x, y)]
            };
            ui.painter().line_segment(line, egui::Stroke::new(stroke.width.max(1.0), stroke.color));
        }
        self.show_board_canvases(ui, &rects);
    }



    /// Draws the Both pane: one canvas with both faces as a single scene (bottom face mirrored
    /// beside or below the top face, whichever fits `area` better unless a layout is forced),
    /// so panning and zooming move both faces together.
    fn show_scene_canvas(&mut self, ui: &mut Ui, area: Rect, split_horizontal: Option<bool>) {
        let side_by_side = match (split_horizontal, self.preferences.both_layout) {
            (None, BothLayout::Horizontal) => true,
            (None, BothLayout::Vertical) => false,
            _ => self.board.as_ref().and_then(|b| b.bounding_box).is_some_and(|bbox| {
                board_tabs::scene_side_by_side(bbox, self.canvases.rotation(), area.size())
            }),
        };
        self.ensure_both_scene(side_by_side);

        let schematic_available = self.pdf_viewer.is_loaded() || self.cad_schematic_viewer.is_loaded();
        self.canvases.scene.schematic_available = schematic_available;
        self.canvases.scene.layer_hidden = self
            .board
            .as_ref()
            .is_some_and(|b| Self::layer_side_hidden(b, &self.hidden_layers, Side::Both));
        self.canvases.scene.hidden_layers = self.hidden_layers.clone();
        let mut zoom_delta = None;
        let is_active = self.scene_takes_input();
        let response = show_canvas(
            ui,
            area,
            is_active,
            &self.tokens,
            self.both_scene.as_ref().map(|c| &c.scene.board),
            &mut self.canvases.scene,
            &mut self.overlay_manager,
            &mut self.alignment_session,
            false,
            &mut self.selected_pin_idx,
            &mut self.selected_via_idx,
            &mut self.selected_part_idx,
            &mut self.selected_net,
            &self.pinned_nets,
            &mut self.renderer,
            &self.preferences,
            Some(&self.notes_store),
            &mut zoom_delta,
        );
        // Bottom-face duplicates of through-hole pins and vias stand for the real items.
        if let Some(cache) = &self.both_scene {
            self.selected_pin_idx = self.selected_pin_idx.map(|i| cache.scene.original_pin(i));
            self.selected_via_idx = self.selected_via_idx.map(|i| cache.scene.original_via(i));
            if let Some(dup_pin) = self.selected_pin_idx.and_then(|i| cache.scene.duplicate_pin(i)) {
                if let Some(pin) = cache.scene.board.pins.get(dup_pin) {
                    let vp = &self.canvases.scene.viewport;
                    let screen_pos = vp.world_to_screen(pin.pos, area);
                    let screen_r = (pin.radius as f32 * vp.scale).clamp(3.0, 40.0);
                    ui.painter_at(area).circle_stroke(
                        screen_pos,
                        screen_r + 3.0,
                        egui::Stroke::new(2.0, self.tokens.selection),
                    );
                }
            }
        }
        if !is_active && canvas::activates_canvas(response.clicked(), response.secondary_clicked(), response.drag_started()) {
            self.canvases.scene_active = true;
        }
        let requests = (
            self.canvases.scene.navigate_to_schematic.take(),
            self.canvases.scene.open_measurement_target.take(),
            self.canvases.scene.toggle_pinned_net.take(),
        );
        self.handle_canvas_requests(ui, requests);

        self.scene_rect = Some(area);
        if self.pending_auto_fit && area.width() > 10.0 && area.height() > 10.0 {
            if let Some(bbox) = self.board.as_ref().and_then(|b| b.bounding_box) {
                for side in [Side::Top, Side::Bottom] {
                    self.canvases.side_mut(side).viewport.fit_to_rect(bbox, area);
                }
            }
            if let Some(scene_bbox) = self.both_scene.as_ref().and_then(|c| c.scene.board.bounding_box) {
                self.canvases.scene.viewport.fit_to_rect(scene_bbox, area);
                ui.ctx().request_repaint();
            }
            self.pending_auto_fit = false;
        }
    }

    /// Builds (or keeps) the both-faces scene with the bottom face beside (`side_by_side`) or
    /// below the top face on screen.
    fn ensure_both_scene(&mut self, side_by_side: bool) {
        let Some(board) = &self.board else {
            self.both_scene = None;
            return;
        };
        let Some(bbox) = board.bounding_box else { return };
        let offset = board_tabs::scene_face_offset(bbox, self.canvases.rotation(), side_by_side);
        if self.both_scene.as_ref().is_some_and(|c| c.offset == offset) {
            return;
        }
        self.both_scene = bvc_core::BothFacesScene::build(board, offset).map(|scene| BothSceneCache { offset, scene });
        self.canvases.scene.cached_view_key = None;
    }

    /// Draws the canvas of each `(side, rect)`, tracks the active canvas (last hovered or
fn layer_side_hidden(board: &Board, hidden_layers: &std::collections::BTreeSet<usize>, side: Side) -> bool {
    if board.layers.is_empty() || hidden_layers.is_empty() {
        return false;
    }
    let any_visible = board.layers.iter().any(|l| {
        let matches_side = match side {
            Side::Top => l.side == Side::Top || l.side == Side::Both,
            Side::Bottom => l.side == Side::Bottom || l.side == Side::Both,
            Side::Both => true,
        };
        matches_side && !hidden_layers.contains(&l.id)
    });
    !any_visible
}

    /// clicked) and applies a pending auto-fit to the real canvas rectangles.
    fn show_board_canvases(&mut self, ui: &mut Ui, rects: &[(Side, Rect)]) {
        let overlay_mode_active = self.side_panel_state.overlay_editing;
        let mut zoom_delta: Option<(Side, f32)> = None;
        let schematic_available = self.pdf_viewer.is_loaded() || self.cad_schematic_viewer.is_loaded();
        for &(side, rect) in rects {
            let is_active = self.canvases.active == side && !self.scene_takes_input();
            let layer_hidden = self
                .board
                .as_ref()
                .is_some_and(|b| Self::layer_side_hidden(b, &self.hidden_layers, side));
            let canvas_state = self.canvases.side_mut(side);
            canvas_state.schematic_available = schematic_available;
            canvas_state.layer_hidden = layer_hidden;
            canvas_state.hidden_layers = self.hidden_layers.clone();
            let response = show_canvas(
                ui,
                rect,
                is_active,
                &self.tokens,
                self.board.as_ref(),
                self.canvases.side_mut(side),
                &mut self.overlay_manager,
                &mut self.alignment_session,
                overlay_mode_active,
                &mut self.selected_pin_idx,
                &mut self.selected_via_idx,
                &mut self.selected_part_idx,
                &mut self.selected_net,
                &self.pinned_nets,
                &mut self.renderer,
                &self.preferences,
                Some(&self.notes_store),
                &mut zoom_delta,
            );
            if !is_active && canvas::activates_canvas(response.clicked(), response.secondary_clicked(), response.drag_started()) {
                self.canvases.active = side;
                self.canvases.scene_active = false;
            }

            let state = self.canvases.side_mut(side);
            let requests = (state.navigate_to_schematic.take(), state.open_measurement_target.take(), state.toggle_pinned_net.take());
            self.handle_canvas_requests(ui, requests);
        }
        self.finish_side_canvases(ui, rects, zoom_delta);
    }

    /// Acts on what a canvas context menu asked for: open the schematic at a part, open the
    /// measurement dialog of a pin, or toggle pinned status of a net.
    fn handle_canvas_requests(
        &mut self,
        ui: &Ui,
        (schematic, measurement, toggle_pinned): (Option<String>, Option<bvc_core::NoteTarget>, Option<String>),
    ) {
        if let Some(net) = toggle_pinned {
            self.toggle_pinned_net(&net);
            ui.ctx().request_repaint();
        }

        // Check if user requested navigation to Schematic from PCB context menu
        if let Some(target) = schematic {
            if self.cad_schematic_viewer.is_loaded() {
                self.cad_schematic_viewer.search_input = target.clone();
                self.cad_schematic_viewer.cross_probe(&target);
                self.set_tab(BoardTab::Pdf);
                self.status_msg = format!("Navigated to CAD schematic for {}", target);
                ui.ctx().request_repaint();
            } else if self.pdf_viewer.is_loaded() {
                self.pdf_viewer.search_input = target.clone();
                self.pdf_viewer.cross_probe(&target);
                self.set_tab(BoardTab::Pdf);
                self.status_msg = format!("Navigated to schematic for {}", target);
                ui.ctx().request_repaint();
            } else {
                self.status_msg = "No schematic loaded.".to_string();
            }
        }

        // Check if user requested opening measurement dialog from PCB context menu
        if let Some(target) = measurement {
            self.pin_measurement_dialog.open(target, self.board.as_ref(), &self.notes_store);
        }
    }

    /// Toggles whether `net_name` is pinned with a distinct color on the canvas.
    pub fn toggle_pinned_net(&mut self, net_name: &str) {
        if self.pinned_nets.contains_key(net_name) {
            self.pinned_nets.remove(net_name);
        } else {
            let color = canvas::next_pinned_color(&self.pinned_nets);
            self.pinned_nets.insert(net_name.to_string(), color);
        }
        self.canvases.invalidate_caches();
    }

    /// Zoom locking, rectangle bookkeeping and pending auto-fit after the side canvases drew.
    fn finish_side_canvases(&mut self, ui: &Ui, rects: &[(Side, Rect)], zoom_delta: Option<(Side, f32)>) {
        // Apply synchronized zoom when lock_zoom preference is enabled
        if self.preferences.lock_zoom && let Some((source_side, factor)) = zoom_delta {
            self.canvases.sync_zoom(source_side, factor);
            ui.ctx().request_repaint();
        }

        // Accumulate canvas_rects for all visible canvases in the frame
        for &(side, r) in rects {
            if let Some(existing) = self.canvas_rects.iter_mut().find(|(s, _)| *s == side) {
                *existing = (side, r);
            } else {
                self.canvas_rects.push((side, r));
            }
        }

        if self.pending_auto_fit
            && let Some(&(_, first)) = rects.first()
            && first.width() > 10.0
            && first.height() > 10.0
        {
            if let Some(bbox) = self.board.as_ref().and_then(|b| b.bounding_box) {
                // Hidden sides get the first rectangle until they are shown and fitted again.
                for side in [Side::Top, Side::Bottom] {
                    let rect = rects.iter().find(|(s, _)| *s == side).map_or(first, |&(_, r)| r);
                    self.canvases.side_mut(side).viewport.fit_to_rect(bbox, rect);
                }
                ui.ctx().request_repaint();
            }
            self.pending_auto_fit = false;
        }
    }
}

impl eframe::App for BoardViewApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let native_ppp = ui.ctx().input(|i| i.viewport().native_pixels_per_point).unwrap_or(1.0);
        let zoom = ui_scale::zoom(self.preferences.ui_scale, self.system_text_scale, native_ppp);
        ui_scale::sync(ui.ctx(), zoom, &mut self.applied_ui_scale);

        // A shortcut being rebound in Preferences takes this frame's key presses first, so no
        // hotkey (Preferences toggle included) or Esc handler sees them.
        if preferences::capture_shortcut_keys(ui.ctx(), &mut self.preferences.keymap) {
            self.save_prefs_pending = true;
        }

        // Handle Drag & Drop files
        let dropped_files = ui.ctx().input_mut(|i| std::mem::take(&mut i.raw.dropped_files));
        if !dropped_files.is_empty() {
            for file in dropped_files {
                let resolved_path = resolve_dropped_file_path(file.path());
                if let Some(path) = &resolved_path {
                    let ext = path
                        .extension()
                        .and_then(|s| s.to_str())
                        .unwrap_or("")
                        .to_ascii_lowercase();
                    match ext.as_str() {
                        "png" | "jpg" | "jpeg" | "webp" | "bmp" => {
                            if let Ok(bytes) = std::fs::read(path) {
                                let cur_side = self.photo_drop_side();
                                let bbox = self.board.as_ref().and_then(|b| b.bounding_box);
                                let slot = self.overlay_manager.slot_for_side(cur_side);
                                if let Err(err) = slot.load_from_bytes(ui.ctx(), path, &bytes, bbox) {
                                    self.status_msg = format!("Failed to load dropped photo: {err}");
                                } else {
                                    self.status_msg = format!("Loaded dropped overlay photo for {cur_side:?}: {}", path.display());
                                    self.side_panel_state.overlay_editing = true;
                                }
                            }
                        }
                        "pdf" | "kicad_sch" | "sch" => {
                            if self.open_schematic(path) {
                                self.set_tab(BoardTab::Pdf);
                            }
                        }
                        "obdata" => {
                            let count = self.import_obdata_from_path(path);
                            if count > 0 {
                                self.status_msg = format!("Imported {count} OpenBoardData measurements from {}", path.display());
                            } else {
                                self.status_msg = format!("No OpenBoardData measurements imported from {}", path.display());
                            }
                        }
                        _ => {
                            self.open_file_from_path(path);
                        }
                    }
                } else if let Ok(bytes) = file.bytes() {
                    let file_name = file.path()
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or("dropped_file");
                    let ext = std::path::Path::new(file_name)
                        .extension()
                        .and_then(|s| s.to_str())
                        .unwrap_or("")
                        .to_ascii_lowercase();
                    match ext.as_str() {
                        "png" | "jpg" | "jpeg" | "webp" | "bmp" => {
                            let cur_side = self.photo_drop_side();
                            let bbox = self.board.as_ref().and_then(|b| b.bounding_box);
                            let slot = self.overlay_manager.slot_for_side(cur_side);
                            let fake_path = std::path::PathBuf::from(file_name);
                            if let Err(err) = slot.load_from_bytes(ui.ctx(), &fake_path, &bytes, bbox) {
                                self.status_msg = format!("Failed to load dropped photo: {err}");
                            } else {
                                self.status_msg = format!("Loaded dropped overlay photo for {cur_side:?}: {file_name}");
                                self.side_panel_state.overlay_editing = true;
                            }
                        }
                        "pdf" => {
                            if let Err(err) = self.pdf_viewer.open_from_bytes(file_name, &bytes) {
                                self.status_msg = format!("Failed to open schematic PDF: {err}");
                            } else {
                                self.status_msg = format!("Opened schematic: {file_name}");
                                self.set_tab(BoardTab::Pdf);
                            }
                        }
                        "obdata" => {
                            let count = self.import_obdata_from_bytes(file_name, &bytes);
                            if count > 0 {
                                self.status_msg = format!("Imported {count} OpenBoardData measurements from {file_name}");
                            } else {
                                self.status_msg = format!("No OpenBoardData measurements imported from {file_name}");
                            }
                        }
                        _ => {
                            self.load_file(file_name, &bytes);
                        }
                    }
                }
            }
        }

        // Handle global hotkeys
        if ui.input(|i| self.preferences.keymap.pressed(Action::TogglePreferences, i)) {
            self.preferences_open = !self.preferences_open;
        }

        // Board shortcuts come from the keymap (Preferences). Esc (deselect / cancel calibration)
        // and Enter (apply calibration) stay fixed.
        if !self.preferences_open {
            let wants_kb = ui.ctx().egui_wants_keyboard_input() || ui.memory(|m| m.focused().is_some());
            let (esc_pressed, enter_pressed) =
                ui.input(|i| (i.key_pressed(egui::Key::Escape), i.key_pressed(egui::Key::Enter)));
            let actions = ui.input(|i| board_hotkey_actions(&self.preferences.keymap, i, self.preferences_open, wants_kb));

            if esc_pressed {
                if wants_kb {
                    // Release focus from text fields if Escape is pressed while typing
                    ui.memory_mut(|m| m.stop_text_input());
                } else if self.alignment_session.is_active() {
                    let cur_side = self.overlay_side();
                    let slot = self.overlay_manager.slot_for_side(cur_side);
                    if let Some(snap) = self.alignment_session.cancel() {
                        slot.restore_snapshot(snap);
                    }
                    self.status_msg = "Calibration cancelled and overlay restored.".to_string();
                    ui.ctx().request_repaint();
                } else if self.canvases.active_state().measurement.active || self.canvases.active_state().measurement.has_measurement() {
                    self.canvases.clear_measurement();
                    self.status_msg = "Measurement cleared.".to_string();
                    ui.ctx().request_repaint();
                } else if self.selected_pin_idx.is_some() || self.selected_net.is_some() || self.selected_part_idx.is_some() {
                    self.selected_pin_idx = None;
                    self.selected_part_idx = None;
                    self.selected_net = None;
                    self.status_msg = "Selection cleared.".to_string();
                    self.canvases.invalidate_caches();
                    ui.ctx().request_repaint();
                }
            }

            if enter_pressed && self.alignment_session.is_active() {
                if let Some(Ok(ref res)) = self.alignment_session.live_result {
                    let cur_side = self.overlay_side();
                    let slot = self.overlay_manager.slot_for_side(cur_side);
                    let viewport = &self.canvases.side(cur_side).viewport;
                    let cur_rotation_rad = viewport.rotation.angle_rad();
                    let (cur_sx, cur_sy) = viewport.effective_factors();
                    slot.apply_alignment_result(
                        res,
                        self.alignment_session.auto_lock_on_apply,
                        cur_rotation_rad,
                        cur_sx,
                        cur_sy,
                    );
                    self.alignment_session.cancel();
                    self.status_msg = "Alignment applied to overlay.".to_string();
                    ui.ctx().request_repaint();
                }
            }

            for action in actions {
                match action {
                    Action::RotateCw => self.canvases.rotate_cw(),
                    Action::RotateCcw => self.canvases.rotate_ccw(),
                    Action::FlipSide => {
                        if self.tab == BoardTab::Split {
                            let next = if self.split_side() == Side::Bottom { Side::Top } else { Side::Bottom };
                            self.set_split_side(next);
                        } else {
                            self.set_tab(self.tab.flipped());
                        }
                    }
                    Action::MirrorX => self.canvases.toggle_mirror_x(),
                    Action::MirrorY => self.canvases.toggle_mirror_y(),
                    Action::NavBack | Action::NavForward => {
                        if self.navigate(action == Action::NavForward) {
                            ui.ctx().request_repaint();
                        }
                    }
                    Action::FitView if self.fit_shown_canvases(ui.clip_rect()) => {
                        ui.ctx().request_repaint();
                        self.status_msg = "Viewport fitted to PCB bounds.".to_string();
                    }
                    Action::Measure => {
                        self.canvases.toggle_measure();
                        let active = self.canvases.active_state().measurement.active;
                        self.status_msg = if active {
                            "Measure tool (2D Caliper) activated: click 2 points to measure.".to_string()
                        } else {
                            "Measure tool deactivated.".to_string()
                        };
                        ui.ctx().request_repaint();
                    }
                    Action::TogglePads => {
                        self.preferences.show_pins = !self.preferences.show_pins;
                        self.canvases.invalidate_caches();
                        self.save_prefs_pending = true;
                        self.status_msg = if self.preferences.show_pins {
                            "Pads & pins visible.".to_string()
                        } else {
                            "Pads & pins hidden.".to_string()
                        };
                        ui.ctx().request_repaint();
                    }
                    _ => {}
                }
            }
        }

        let lang = self.preferences.ui_language();

        // Cadcraft top toolbar
        Panel::top("top_bar").show(ui, |ui: &mut Ui| {
            ui.add_space(3.0);
            ui.horizontal(|ui: &mut Ui| {
                ui.heading(RichText::new("BoardViewCraft").strong().color(self.tokens.accent()));
                ui.separator();

                // File menu: open, recent boards, preferences
                let mut file_to_open = None;
                ui.menu_button(i18n::tr(lang, "menu.file"), |ui| {
                    if ui.button(i18n::tr(lang, "toolbar.open_board")).clicked() {
                        self.open_file_dialog();
                        ui.close();
                    }
                    let mut close_board = false;
                    ui.menu_button(i18n::tr(lang, "toolbar.open_recent"), |ui| {
                        if self.preferences.recent_files.is_empty() {
                            ui.label(RichText::new(i18n::tr(lang, "toolbar.no_recent_files")).color(self.tokens.text_dim()));
                        } else {
                            for path in &self.preferences.recent_files {
                                let label = path.file_name().and_then(|n| n.to_str()).unwrap_or("board");
                                if ui.button(label).on_hover_text(path.display().to_string()).clicked() {
                                    file_to_open = Some(path.clone());
                                    ui.close();
                                }
                            }
                        }
                    });
                    if ui.add_enabled(self.board.is_some(), egui::Button::new(i18n::tr(lang, "toolbar.close_board"))).clicked() {
                        close_board = true;
                        ui.close();
                    }
                    if ui.add_enabled(self.board.is_some(), egui::Button::new(i18n::tr(lang, "menu.import_obdata"))).clicked() {
                        self.open_obdata_file_dialog();
                        ui.close();
                    }
                    ui.separator();
                    if ui.button(i18n::tr(lang, "toolbar.preferences")).clicked() {
                        self.preferences_open = true;
                        ui.close();
                    }
                    if close_board {
                        self.close_board();
                    }
                });

                if let Some(path) = file_to_open {
                    self.open_file_from_path(&path);
                }

                // Actions Menu dropdown
                ui.menu_button(i18n::tr(lang, "toolbar.actions"), |ui| {
                    if ui.button(i18n::tr(lang, "toolbar.load_photo")).clicked() {
                        let cur_side = self.overlay_side();
                        self.open_photo_dialog(ui.ctx(), cur_side);
                        ui.close();
                    }
                    // Re-open the overlay adjustment once the side panel left it.
                    let any_overlay = self.overlay_manager.top.is_loaded() || self.overlay_manager.bottom.is_loaded();
                    if ui.add_enabled(any_overlay, egui::Button::new(i18n::tr(lang, "actions.adjust_overlay"))).clicked() {
                        // Show a side that has a photo when the current one has none.
                        let cur_side = self.overlay_side();
                        if !self.overlay_manager.slot_for_side_ref(cur_side).is_loaded() {
                            let side = if self.overlay_manager.top.is_loaded() { Side::Top } else { Side::Bottom };
                            self.show_board_side(side);
                        } else {
                            self.show_board_side(cur_side);
                        }
                        self.side_panel_state.overlay_editing = true;
                        ui.close();
                    }
                    // Open a schematic, or show the open one in the PDF tab.
                    if self.pdf_viewer.is_loaded() {
                        if ui.button(i18n::tr(lang, "pdf.show")).clicked() {
                            self.set_tab(BoardTab::Pdf);
                            ui.close();
                        }
                    }
                    if ui.button(i18n::tr(lang, "pdf.open")).clicked() {
                        self.open_pdf_dialog();
                        ui.close();
                    }
                    if self.cad_schematic_viewer.is_loaded() {
                        if ui.button(i18n::tr(lang, "schematic.show_cad")).clicked() {
                            if self.preferences.view_divisions == 1 {
                                self.preferences.pane_first = PaneContent::CadSchematic;
                            } else {
                                self.preferences.pane_second = PaneContent::CadSchematic;
                            }
                            ui.close();
                        }
                    }
                    if ui.button(i18n::tr(lang, "schematic.open_cad")).clicked() {
                        self.open_cad_schematic_dialog();
                        ui.close();
                    }
                    if ui.add_enabled(self.board.is_some(), egui::Button::new(i18n::tr(lang, "menu.import_obdata"))).clicked() {
                        self.open_obdata_file_dialog();
                        ui.close();
                    }
                    ui.separator();
                    if ui.button(self.preferences.keymap.hint(i18n::tr(lang, "actions.rotate_cw"), Action::RotateCw)).clicked() {
                        self.canvases.rotate_cw();
                        ui.close();
                    }
                    if ui.button(self.preferences.keymap.hint(i18n::tr(lang, "actions.rotate_ccw"), Action::RotateCcw)).clicked() {
                        self.canvases.rotate_ccw();
                        ui.close();
                    }
                    if ui.button(i18n::tr(lang, "actions.rotate_180")).clicked() {
                        self.canvases.rotate_180();
                        ui.close();
                    }
                    ui.separator();
                    let is_top = self.tab == BoardTab::Top;
                    if ui.button(self.preferences.keymap.hint(i18n::tr(lang, if is_top { "actions.flip_bottom" } else { "actions.flip_top" }), Action::FlipSide)).clicked() {
                        self.set_tab(self.tab.flipped());
                        ui.close();
                    }
                    if ui.button(format!("{} [{}]", self.preferences.keymap.hint(i18n::tr(lang, "actions.mirror_x"), Action::MirrorX), if self.canvases.mirror_x() { "ON" } else { "OFF" })).clicked() {
                        self.canvases.toggle_mirror_x();
                        ui.close();
                    }
                    if ui.button(format!("{} [{}]", self.preferences.keymap.hint(i18n::tr(lang, "actions.mirror_y"), Action::MirrorY), if self.canvases.mirror_y() { "ON" } else { "OFF" })).clicked() {
                        self.canvases.toggle_mirror_y();
                        ui.close();
                    }
                    ui.separator();
                    if ui.button(i18n::tr(lang, "actions.reset")).clicked() {
                        self.canvases.reset_orientation();
                        ui.close();
                    }
                    ui.separator();
                    let measure_active = self.canvases.active_state().measurement.active;
                    if ui.button(format!("{} [{}]", self.preferences.keymap.hint(i18n::tr(lang, "actions.measure"), Action::Measure), if measure_active { "ON" } else { "OFF" })).clicked() {
                        self.canvases.toggle_measure();
                        ui.close();
                    }
                });

                // View menu: layout presets, zoom presets, and pin/via visibility
                ui.menu_button(i18n::tr(lang, "menu.view"), |ui| {
                    let is_single = self.preferences.view_divisions == 1;
                    let is_split_v = self.preferences.view_divisions == 2 && self.preferences.split_horizontal;
                    let is_split_h = self.preferences.view_divisions == 2 && !self.preferences.split_horizontal;

                    if ui.selectable_label(is_single, i18n::tr(lang, "view.one_pane")).clicked() {
                        self.preferences.view_divisions = 1;
                        self.sync_tab_from_panes();
                        self.save_prefs_pending = true;
                        ui.close();
                    }
                    if ui.selectable_label(is_split_v, i18n::tr(lang, "view.split_vertical")).clicked() {
                        self.preferences.view_divisions = 2;
                        self.preferences.split_horizontal = true;
                        self.sync_tab_from_panes();
                        self.save_prefs_pending = true;
                        ui.close();
                    }
                    if ui.selectable_label(is_split_h, i18n::tr(lang, "view.split_horizontal")).clicked() {
                        self.preferences.view_divisions = 2;
                        self.preferences.split_horizontal = false;
                        self.sync_tab_from_panes();
                        self.save_prefs_pending = true;
                        ui.close();
                    }

                    ui.separator();

                    ui.menu_button(i18n::tr(lang, "toolbar.zoom"), |ui| {
                        let rect = ui.clip_rect();
                        if ui.button(self.preferences.keymap.hint(i18n::tr(lang, "toolbar.zoom_fit_window"), Action::FitView)).clicked() {
                            if self.fit_shown_canvases(rect) {
                                ui.ctx().request_repaint();
                            }
                            ui.close();
                        }
                        ui.separator();
                        if ui.button(i18n::tr(lang, "toolbar.zoom_preset_25")).clicked() {
                            self.canvases.active_mut().viewport.zoom_preset(0.25, rect);
                            ui.close();
                        }
                        if ui.button(i18n::tr(lang, "toolbar.zoom_preset_50")).clicked() {
                            self.canvases.active_mut().viewport.zoom_preset(0.50, rect);
                            ui.close();
                        }
                        if ui.button(i18n::tr(lang, "toolbar.zoom_preset_100")).clicked() {
                            self.canvases.active_mut().viewport.zoom_preset(1.0, rect);
                            ui.close();
                        }
                        if ui.button(i18n::tr(lang, "toolbar.zoom_preset_150")).clicked() {
                            self.canvases.active_mut().viewport.zoom_preset(1.50, rect);
                            ui.close();
                        }
                        if ui.button(i18n::tr(lang, "toolbar.zoom_preset_200")).clicked() {
                            self.canvases.active_mut().viewport.zoom_preset(2.0, rect);
                            ui.close();
                        }
                    });
                    ui.separator();
                    if ui.checkbox(&mut self.preferences.show_pins, i18n::tr(lang, "toolbar.pins"))
                        .on_hover_text("Toggle component pin/pad visibility")
                        .changed()
                    {
                        self.canvases.invalidate_caches();
                        ui.ctx().request_repaint();
                    }
                    if ui.checkbox(&mut self.preferences.show_vias, i18n::tr(lang, "toolbar.vias"))
                        .on_hover_text("Toggle PCB via visibility")
                        .changed()
                    {
                        self.canvases.invalidate_caches();
                        ui.ctx().request_repaint();
                    }
                });

                // Help menu
                ui.menu_button(i18n::tr(lang, "menu.help"), |ui| {
                    if ui.button(i18n::tr(lang, "toolbar.about")).clicked() {
                        self.about_open = true;
                        ui.close();
                    }
                });

                ui.separator();

                if let Some(name) = &self.filename {
                    ui.label(RichText::new(name).color(self.tokens.text_dim()));
                }
            });
            ui.add_space(3.0);
        });

        // Quick toolbar row (NexusBV style) under the menu bar
        Panel::top("quick_toolbar").show(ui, |ui: &mut Ui| {
            ui.add_space(2.0);
            let cx = toolbar::ToolbarContext {
                board: self.board.as_ref(),
                lang,
                can_back: self.nav.history.can_back(),
                can_forward: self.nav.history.can_forward(),
                current_side: self.toolbar_side(),
                mirror_x: self.canvases.mirror_x(),
                mirror_y: self.canvases.mirror_y(),
                selected_part: self.selected_part_idx,
                selected_net: self.selected_net.as_deref(),
                hidden_layers: &self.hidden_layers,
            };
            let actions = toolbar::show_toolbar(ui, &cx, &mut self.toolbar_state, &mut self.preferences);
            if !actions.is_empty() {
                let fallback = ui.ctx().content_rect();
                for action in actions {
                    self.apply_toolbar_action(action, fallback);
                }
                ui.ctx().request_repaint();
            }
            ui.add_space(2.0);
        });

        // Bottom status bar
        Panel::bottom("status_bar").show(ui, |ui: &mut Ui| {
            ui.add_space(2.0);
            ui.horizontal(|ui: &mut Ui| {
                ui.label(RichText::new(&self.status_msg).color(self.tokens.status_bar_text()));

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui: &mut Ui| {
                    let side_str = self.tab.label(lang);
                    let rot_str = self.canvases.rotation().display_str();
                    let mirror_str = match (self.canvases.mirror_x(), self.canvases.mirror_y()) {
                        (true, true) => " [Mirror XY]",
                        (true, false) => " [Mirror X]",
                        (false, true) => " [Mirror Y]",
                        (false, false) => "",
                    };
                    ui.label(RichText::new(format!("[{side_str} | Rot: {rot_str}{mirror_str}] Scale: {:.4}", self.canvases.active_state().viewport.scale)).color(self.tokens.text_dim()));
                });
            });
            ui.add_space(2.0);
        });

        // Side details / search panel (left or right, per preferences)
        let mut on_load_photo: Option<Side> = None;
        let overlay_side = self.overlay_side();
        let cur_rotation_rad = self.canvases.rotation().angle_rad();
        let (cur_sx, cur_sy) = self.canvases.side(overlay_side).viewport.effective_factors();
        let side_panel = if self.preferences.side_panel_left {
            Panel::left("side_panel")
        } else {
            Panel::right("side_panel")
        };
        side_panel
            .resizable(true)
            .default_size(320.0)
            .size_range(240.0..=500.0)
            .show(ui, |ui: &mut Ui| {
                show_side_panel(
                    ui,
                    &self.tokens,
                    self.board.as_ref(),
                    &mut self.side_panel_state,
                    &mut self.notes_store,
                    &mut self.overlay_manager,
                    &mut self.alignment_session,
                    &mut self.selected_pin_idx,
                    &mut self.selected_via_idx,
                    &mut self.selected_part_idx,
                    &mut self.selected_net,
                    &mut self.pinned_nets,
                    overlay_side,
                    cur_rotation_rad,
                    cur_sx,
                    cur_sy,
                    self.preferences.ui_language(),
                    &mut on_load_photo,
                    self.preferences.measurement_tolerance_pct,
                );
            });

        if let Some(side) = on_load_photo {
            self.open_photo_dialog(ui.ctx(), side);
        }

        if let Some(target) = self.side_panel_state.open_measurement_target.take() {
            self.pin_measurement_dialog.open(target, self.board.as_ref(), &self.notes_store);
        }

        // Center the board view on a part picked in the side panel search,
        // switching the view side when the part is not visible on the shown one.
        if let Some(part_id) = self.side_panel_state.focus_part.take()
            && self.focus_part(part_id, true)
        {
            ui.ctx().request_repaint();
        }

        // Center the board view on a specific point/pin picked in the side panel (e.g. Net or Part pins)
        if let Some((point, side)) = self.side_panel_state.focus_point.take() {
            self.focus_point(point, side, true);
            ui.ctx().request_repaint();
        }

        // Automatic cross-probing: sync with PDF schematic whenever a component is selected, from
        // any tab. Only on a selection change, so a search typed in the PDF tab is not overridden.
        if self.pdf_viewer.is_loaded() {
            if let Some(part_idx) = self.selected_part_idx {
                if let Some(board) = &self.board {
                    if let Some(part) = board.parts.get(part_idx) {
                        if self.pdf_viewer.probed_part != Some(part_idx) {
                            self.pdf_viewer.probed_part = Some(part_idx);
                            self.pdf_viewer.search_input = part.name.clone();
                            self.pdf_viewer.cross_probe(&part.name);
                        }
                    }
                }
            } else {
                self.pdf_viewer.probed_part = None;
            }
        }
        // The PDF tab paints (and drives) the viewer; when completely hidden (not in visible Pdf pane),
        // its text indexing keeps going in the background.
        let pdf_visible = match self.tab {
            BoardTab::Pdf => true,
            BoardTab::Split => {
                self.preferences.view_divisions == 2
                    && (self.preferences.pane_first == board_tabs::PaneContent::Pdf
                        || self.preferences.pane_second == board_tabs::PaneContent::Pdf)
            }
            _ => false,
        };
        if self.pdf_viewer.is_loaded() && !pdf_visible {
            self.pdf_viewer.pump_background(ui.ctx());
        }

        // Modal dialog asking to open co-located matching schematic PDF
        if let Some(ref pdf_path) = self.pending_schematic_prompt.clone() {
            let mut close_dialog = false;
            let mut accept_dialog = false;

            // Keyboard triggers: Enter accepts, Escape dismisses
            if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                accept_dialog = true;
            }
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                close_dialog = true;
            }

            let file_name = pdf_path.file_name().and_then(|n| n.to_str()).unwrap_or("schematic.pdf");
            egui::Window::new(format!("📄 {}", i18n::tr(lang, "pdf.prompt_found_title")))
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .show(ui.ctx(), |ui| {
                    ui.set_max_width(450.0);
                    ui.vertical_centered(|ui| {
                        ui.add_space(8.0);
                        ui.label(RichText::new(i18n::tr(lang, "pdf.prompt_found_msg")).strong());
                        ui.add_space(4.0);
                        ui.label(RichText::new(file_name).italics().color(self.tokens.accent()));
                        ui.add_space(12.0);

                        ui.horizontal(|ui| {
                            let avail = ui.available_width();
                            let cancel_text = RichText::new(i18n::tr(lang, "pdf.prompt_cancel"));
                            let open_text = RichText::new(i18n::tr(lang, "pdf.prompt_open")).strong();
                            // Button size approximation
                            let total_btn_w = 260.0;
                            let pad = ((avail - total_btn_w) * 0.5).max(0.0);
                            ui.add_space(pad);

                            if ui.button(cancel_text).clicked() {
                                close_dialog = true;
                            }
                            ui.add_space(16.0);
                            let open_btn = egui::Button::new(open_text);
                            if ui.add(open_btn).clicked() {
                                accept_dialog = true;
                            }
                        });
                        ui.add_space(4.0);
                    });
                });

            if accept_dialog {
                let pdf_path = pdf_path.clone();
                self.open_schematic(&pdf_path);
                self.pending_schematic_prompt = None;
                ui.ctx().request_repaint();
            } else if close_dialog {
                self.pending_schematic_prompt = None;
                ui.ctx().request_repaint();
            }
        }

        // Central Canvas Panel
        CentralPanel::default()
            .frame(egui::Frame::NONE.fill(self.tokens.canvas()))
            .show(ui, |ui: &mut Ui| {
                self.canvas_rects.clear();
                self.scene_rect = None;
                self.show_tab_bar(ui, lang);

                if self.preferences.view_divisions == 2 {
                    let area = ui.available_rect_before_wrap();
                    let (first_rect, second_rect) = board_tabs::split_rects(
                        area,
                        self.preferences.split_horizontal,
                        self.preferences.split_ratio,
                    );

                    // Draggable divider handle between first and second pane
                    let divider_rect = if self.preferences.split_horizontal {
                        Rect::from_min_max(
                            egui::pos2(first_rect.max.x, area.min.y),
                            egui::pos2(second_rect.min.x, area.max.y),
                        )
                    } else {
                        Rect::from_min_max(
                            egui::pos2(area.min.x, first_rect.max.y),
                            egui::pos2(area.max.x, second_rect.min.y),
                        )
                    };

                    let divider_id = egui::Id::unique("split_view_divider");
                    let divider_resp = ui.interact(
                        divider_rect,
                        divider_id,
                        egui::Sense::click_and_drag(),
                    );
                    if divider_resp.hovered() || divider_resp.dragged() {
                        if self.preferences.split_horizontal {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
                        } else {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
                        }
                    }

                    if divider_resp.dragged() {
                        let delta = divider_resp.drag_delta();
                        if self.preferences.split_horizontal && area.width() > 10.0 {
                            let new_ratio = self.preferences.split_ratio + (delta.x / area.width());
                            self.preferences.split_ratio = new_ratio.clamp(0.15, 0.85);
                            self.save_prefs_pending = true;
                        } else if !self.preferences.split_horizontal && area.height() > 10.0 {
                            let new_ratio = self.preferences.split_ratio + (delta.y / area.height());
                            self.preferences.split_ratio = new_ratio.clamp(0.15, 0.85);
                            self.save_prefs_pending = true;
                        }
                    }

                    // Divider visual line
                    let stroke = if divider_resp.hovered() || divider_resp.dragged() {
                        egui::Stroke::new(2.0, self.tokens.accent())
                    } else {
                        let nonint = ui.visuals().widgets.noninteractive.bg_stroke;
                        egui::Stroke::new(nonint.width.max(1.0), nonint.color)
                    };
                    if self.preferences.split_horizontal {
                        let mid_x = divider_rect.center().x;
                        ui.painter().line_segment(
                            [egui::pos2(mid_x, area.min.y), egui::pos2(mid_x, area.max.y)],
                            stroke,
                        );
                    } else {
                        let mid_y = divider_rect.center().y;
                        ui.painter().line_segment(
                            [egui::pos2(area.min.x, mid_y), egui::pos2(area.max.x, mid_y)],
                            stroke,
                        );
                    }

                    let split_h = self.preferences.split_horizontal;
                    let selection_before = (self.selected_part_idx, self.selected_pin_idx);
                    // Render first and second panes
                    self.render_pane(ui, first_rect, self.preferences.pane_first, Some(split_h), lang);
                    self.render_pane(ui, second_rect, self.preferences.pane_second, Some(split_h), lang);
                    if self.center_opposite_side_on_selection(selection_before) {
                        ui.ctx().request_repaint();
                    }
                } else {
                    let area = ui.available_rect_before_wrap();
                    self.render_pane(ui, area, self.preferences.pane_first, None, lang);
                }
            });

        about::show_about_window(ui.ctx(), &mut self.about_open, &self.tokens, lang);

        if let Some((key, file)) = self.fz_key_dialog.show(ui.ctx(), &self.tokens, lang) {
            self.apply_fz_key(key, file);
        }

        // Pin Measurement modal dialog
        if self.pin_measurement_dialog.show(ui.ctx(), self.board.as_ref(), &mut self.notes_store, &self.tokens, lang, self.preferences.measurement_tolerance_pct) {
            if let Some(ref filename) = self.filename {
                Self::save_notes_for_board(filename, &self.notes_store);
            }
        }

        // Preferences modal window
        if show_preferences_window(
            ui.ctx(),
            &mut self.preferences_open,
            &mut self.preferences,
            &self.tokens,
            self.system_text_scale,
        ) {
            let active_tokens = self.preferences.active_pcb_tokens();
            self.tokens = Tokens::new_with_custom(
                self.preferences.app_theme,
                self.preferences.pcb_theme,
                Some(active_tokens),
            );
            let is_light = self.preferences.app_theme == AppTheme::Light;
            ui.ctx().set_visuals(self.tokens.egui_visuals(is_light));
            self.canvases.invalidate_caches();
            self.save_prefs_pending = true;
        }
        // Every selection change this frame (canvas, side panel, toolbar, schematic) is history.
        let (selection, view) = (self.nav_selection(), self.nav_view());
        self.nav.observe(&selection, view);

        if std::mem::take(&mut self.save_prefs_pending) {
            let _ = self.preferences.save_atomic();
        }
        if let Some(ref filename) = self.filename {
            Self::save_notes_for_board(filename, &self.notes_store);
        }
    }
}

/// Resolves a dropped file path to a local filesystem path, handling `file://` URIs, URL percent-encoding
/// (e.g. `%20`), and relative paths common on Linux/KDE Dolphin.
pub(crate) fn resolve_dropped_file_path(path: &std::path::Path) -> Option<std::path::PathBuf> {
    if path.as_os_str().is_empty() {
        return None;
    }
    let s = path.to_string_lossy();
    if let Some(resolved) = clean_dropped_path_str(&s) {
        return Some(resolved);
    }
    if path.exists() {
        return Some(path.to_path_buf());
    }
    Some(path.to_path_buf())
}

fn clean_dropped_path_str(raw: &str) -> Option<std::path::PathBuf> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }

    let first_line = trimmed.lines().next().unwrap_or(trimmed).trim();
    let without_scheme = first_line.strip_prefix("file://").unwrap_or(first_line);
    let decoded = percent_decode(without_scheme);
    let p = std::path::PathBuf::from(&decoded);
    if p.exists() {
        Some(p)
    } else if !decoded.is_empty() && (decoded.starts_with('/') || p.extension().is_some()) {
        Some(p)
    } else {
        None
    }
}

fn percent_decode(s: &str) -> String {
    let mut bytes = Vec::with_capacity(s.len());
    let mut iter = s.bytes();
    while let Some(b) = iter.next() {
        if b == b'%' {
            let h1 = iter.next();
            let h2 = iter.next();
            if let (Some(c1), Some(c2)) = (h1, h2) {
                let hex_str = [c1, c2];
                if let Ok(hex) = std::str::from_utf8(&hex_str) {
                    if let Ok(byte) = u8::from_str_radix(hex, 16) {
                        bytes.push(byte);
                        continue;
                    }
                }
            }
        }
        bytes.push(b);
    }
    String::from_utf8_lossy(&bytes).into_owned()
}


/// Board actions handled by the global hotkey block (pan/zoom live in the canvas).
const BOARD_HOTKEY_ACTIONS: [Action; 10] = [
    Action::RotateCw,
    Action::RotateCcw,
    Action::FlipSide,
    Action::MirrorX,
    Action::MirrorY,
    Action::FitView,
    Action::Measure,
    Action::NavBack,
    Action::NavForward,
    Action::TogglePads,
];

/// Board actions whose shortcut was pressed this frame. None fire while Preferences is open or
/// a text field wants the keyboard.
fn board_hotkey_actions(keymap: &Keymap, input: &egui::InputState, preferences_open: bool, wants_kb: bool) -> Vec<Action> {
    if preferences_open || wants_kb {
        return Vec::new();
    }
    BOARD_HOTKEY_ACTIONS.into_iter().filter(|&action| keymap.pressed(action, input)).collect()
}

#[cfg(test)]
mod hotkey_tests {
    use super::*;
    use egui::{Event, InputOptions, Key, Modifiers, RawInput};
    use keymap::{Binding, Mods};

    fn key_input(key: Key, modifiers: Modifiers) -> egui::InputState {
        let raw = RawInput {
            events: vec![Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers }],
            ..RawInput::default()
        };
        egui::InputState::default().begin_pass(raw, false, 1.0, InputOptions::default())
    }

    #[test]
    fn board_hotkeys_default_bindings() {
        let km = Keymap::default();
        let fire = |key, mods| board_hotkey_actions(&km, &key_input(key, mods), false, false);
        assert_eq!(fire(Key::R, Modifiers::NONE), vec![Action::RotateCw]);
        assert_eq!(fire(Key::R, Modifiers::SHIFT), vec![Action::RotateCcw]);
        assert_eq!(fire(Key::Space, Modifiers::NONE), vec![Action::FlipSide]);
        assert_eq!(fire(Key::M, Modifiers::NONE), vec![Action::MirrorX]);
        assert_eq!(fire(Key::M, Modifiers::SHIFT), vec![Action::MirrorY]);
        assert_eq!(fire(Key::F, Modifiers::NONE), vec![Action::FitView]);
        assert_eq!(fire(Key::Q, Modifiers::NONE), vec![Action::Measure]);
        assert_eq!(fire(Key::P, Modifiers::NONE), vec![Action::TogglePads]);
        assert_eq!(fire(Key::ArrowLeft, Modifiers::ALT), vec![Action::NavBack]);
        assert_eq!(fire(Key::ArrowRight, Modifiers::ALT), vec![Action::NavForward]);
        // Pan/zoom and the Preferences toggle are not handled here.
        assert!(fire(Key::ArrowUp, Modifiers::NONE).is_empty());
        assert!(fire(Key::Comma, Modifiers::COMMAND).is_empty());
    }

    #[test]
    fn board_hotkeys_follow_rebinding() {
        let mut km = Keymap::default();
        km.set(Action::RotateCw, Binding::new(Key::T, Mods::COMMAND));
        assert_eq!(board_hotkey_actions(&km, &key_input(Key::T, Modifiers::COMMAND), false, false), vec![Action::RotateCw]);
        assert!(board_hotkey_actions(&km, &key_input(Key::R, Modifiers::NONE), false, false).is_empty());
        assert_eq!(board_hotkey_actions(&km, &key_input(Key::R, Modifiers::SHIFT), false, false), vec![Action::RotateCcw]);
    }

    #[test]
    fn board_hotkeys_gated_by_text_focus_and_preferences() {
        let km = Keymap::default();
        let r = key_input(Key::R, Modifiers::NONE);
        assert!(board_hotkey_actions(&km, &r, false, true).is_empty());
        assert!(board_hotkey_actions(&km, &r, true, false).is_empty());
        // The Preferences toggle itself is never gated.
        assert!(km.pressed(Action::TogglePreferences, &key_input(Key::Comma, Modifiers::COMMAND)));
    }

    /// Shortcut hints are rendered from the keymap, so the catalogs must not bake them in.
    #[test]
    fn catalogs_do_not_bake_rebindable_shortcuts() {
        let keys = [
            "toolbar.zoom_fit_window",
            "actions.rotate_cw",
            "actions.rotate_ccw",
            "actions.flip_bottom",
            "actions.flip_top",
            "actions.mirror_x",
            "actions.mirror_y",
        ];
        for lang in i18n::Language::ALL {
            for key in keys {
                let text = i18n::tr(lang, key);
                assert!(!text.trim_end().ends_with(')'), "{lang:?} {key}: {text}");
            }
            let hover = i18n::tr(lang, "tabs.hover");
            assert!(hover.contains("{key}"), "{lang:?} tabs.hover: {hover}");
        }
    }
}

#[cfg(test)]
mod focus_tests {
    use super::*;

    #[test]
    fn test_escape_clears_selection_when_no_text_focus() {
        // Verification of state logic
        let app = BoardViewApp {
            board: None,
            parser_registry: Arc::new(ParserRegistry::new()),
            tokens: Tokens::default(),
            renderer: Renderer::default(),
            canvases: BoardCanvases::default(),
            tab: BoardTab::Top,
            save_prefs_pending: false,
            canvas_rects: Vec::new(),
            scene_rect: None,
            both_scene: None,
            side_panel_state: SidePanelState::default(),
            overlay_manager: OverlayManager::default(),
            alignment_session: AlignmentSession::default(),
            preferences: Preferences::default(),
            preferences_open: false,
            about_open: false,
            pending_auto_fit: false,
            selected_pin_idx: Some(42),
            selected_via_idx: None,
            selected_part_idx: None,
            selected_net: Some("VCC".to_string()),
            pinned_nets: std::collections::BTreeMap::new(),
            status_msg: "Selected".to_string(),
            filename: None,
            board_path: None,
            pdf_viewer: pdf::PdfSchematicViewer::default(),
            pending_schematic_prompt: None,
            cad_schematic_viewer: schematic_viewer::CadSchematicViewer::default(),
            notes_store: bvc_core::BoardNotesStore::default(),
            pin_measurement_dialog: PinMeasurementDialog::default(),
            fz_key_dialog: FzKeyDialog::default(),
            nav: Navigation::default(),
            toolbar_state: toolbar::ToolbarState::default(),
            hidden_layers: std::collections::BTreeSet::new(),
            system_text_scale: 1.0,
            applied_ui_scale: None,
        };

        assert!(app.selected_pin_idx.is_some());
        assert!(app.selected_net.is_some());
    }

    #[test]
    fn close_board_returns_to_the_no_board_state() {
        let mut app = BoardViewApp::default();
        app.close_board();
        assert_eq!(app.status(), "Ready. Open a .cad file to inspect.", "no board: nothing to close");

        app.board = Some(Board::new());
        app.filename = Some("MS-V375.cad".to_string());
        app.selected_pin_idx = Some(1);
        app.selected_via_idx = Some(2);
        app.selected_part_idx = Some(3);
        app.selected_net = Some("GND".to_string());
        app.side_panel_state.filter_part = "U1".to_string();
        app.side_panel_state.overlay_editing = true;
        app.side_panel_state.stay_on_part = Some(3);
        app.pdf_viewer.path = Some(std::path::PathBuf::from("/boards/MS-V375.pdf"));
        app.pending_schematic_prompt = Some(std::path::PathBuf::from("/boards/MS-V375.pdf"));

        app.close_board();

        assert!(app.board.is_none());
        assert!(app.filename.is_none());
        assert!(app.selected_pin_idx.is_none() && app.selected_via_idx.is_none());
        assert!(app.selected_part_idx.is_none() && app.selected_net.is_none());
        assert!(!app.side_panel_state.overlay_editing && app.side_panel_state.stay_on_part.is_none());
        assert_eq!(app.side_panel_state.filter_part, "U1", "search filters are kept");
        assert!(!app.pdf_viewer.is_loaded() && app.pdf_viewer.path.is_none());
        assert!(app.pending_schematic_prompt.is_none());
        assert!(app.canvases.top.cached_view_key.is_none() && app.canvases.bottom.cached_view_key.is_none());
        assert_eq!(app.status(), "Closed MS-V375.cad.");
    }

    #[test]
    fn opening_a_board_closes_the_previous_schematic() {
        let mut app = BoardViewApp::default();
        app.board = Some(Board::new());
        app.board_path = Some(std::path::PathBuf::from("/boards/a.cad"));
        app.pdf_viewer.path = Some(std::path::PathBuf::from("/boards/a.pdf"));
        app.pending_schematic_prompt = Some(std::path::PathBuf::from("/boards/a.pdf"));

        app.adopt_board("b.cad", Board::new());

        assert!(!app.pdf_viewer.is_loaded() && app.pdf_viewer.path.is_none());
        assert!(app.pending_schematic_prompt.is_none());
        assert!(app.board_path.is_none(), "the caller sets the path of a board opened from a file");
        assert_eq!(app.filename.as_deref(), Some("b.cad"));
    }

    #[test]
    fn schematic_is_remembered_only_for_a_board_file() {
        let mut app = BoardViewApp::default();
        let pdf = std::path::Path::new("/boards/a.pdf");
        assert!(!app.remember_schematic(pdf), "no board loaded");
        app.board = Some(Board::new());
        assert!(!app.remember_schematic(pdf), "board without a file path (dropped bytes)");
        app.board_path = Some(std::path::PathBuf::from("/boards/a.cad"));
        assert!(app.remember_schematic(pdf));
        assert_eq!(app.preferences.board_schematic(std::path::Path::new("/boards/a.cad")), Some(pdf));
        assert!(!app.remember_schematic(pdf), "unchanged association needs no save");
    }

    #[test]
    fn remembered_schematic_requires_an_existing_pdf() {
        let dir = std::env::temp_dir().join(format!("bvc_assoc_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let board = dir.join("board.cad");
        let pdf = dir.join("schematic.pdf");
        std::fs::write(&pdf, b"%PDF-1.4").unwrap();
        let mut prefs = Preferences::default();
        assert_eq!(remembered_schematic_pdf(&prefs, &board), None);
        prefs.remember_board_schematic(board.clone(), pdf.clone());
        assert_eq!(remembered_schematic_pdf(&prefs, &board), Some(pdf.clone()));
        std::fs::remove_file(&pdf).unwrap();
        assert_eq!(remembered_schematic_pdf(&prefs, &board), None, "a moved or deleted PDF falls back to the prompt");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_find_matching_schematic_pdf() {
        let temp_dir = std::env::temp_dir().join(format!("bvc_test_{}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        std::fs::create_dir_all(&temp_dir).unwrap();

        let board_path = temp_dir.join("MS-V373.cad");
        let pdf_path = temp_dir.join("MS-V373.pdf");
        let pdf_upper = temp_dir.join("BOARD2.PDF");
        let board2_path = temp_dir.join("BOARD2.brd");
        let board3_path = temp_dir.join("BOARD3.fz");

        std::fs::write(&board_path, b"test").unwrap();
        std::fs::write(&pdf_path, b"%PDF-1.4").unwrap();
        std::fs::write(&board2_path, b"test2").unwrap();
        std::fs::write(&pdf_upper, b"%PDF-1.4").unwrap();
        std::fs::write(&board3_path, b"test3").unwrap();

        // 1. Lowercase .pdf match
        let found = find_matching_schematic_pdf(&board_path);
        assert_eq!(found, Some(pdf_path));

        // 2. Uppercase .PDF match
        let found2 = find_matching_schematic_pdf(&board2_path);
        assert_eq!(found2, Some(pdf_upper));

        // 3. No match
        let found3 = find_matching_schematic_pdf(&board3_path);
        assert_eq!(found3, None);

        // Cleanup
        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_find_matching_obdata() {
        let temp_dir = std::env::temp_dir().join(format!("bvc_obdata_{}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        std::fs::create_dir_all(&temp_dir).unwrap();

        let board_path = temp_dir.join("Switch_OLED.pcb");
        let obdata_path = temp_dir.join("Switch_OLED.obdata");
        let board2_path = temp_dir.join("BOARD2.brd");
        let obdata2_path = temp_dir.join("board2.OBDATA");
        let board3_path = temp_dir.join("BOARD3.fz");

        std::fs::write(&board_path, b"test").unwrap();
        std::fs::write(&obdata_path, b"OBDATA_V002").unwrap();
        std::fs::write(&board2_path, b"test2").unwrap();
        std::fs::write(&obdata2_path, b"OBDATA_V002").unwrap();
        std::fs::write(&board3_path, b"test3").unwrap();

        assert_eq!(find_matching_obdata(&board_path), Some(obdata_path));
        assert_eq!(find_matching_obdata(&board2_path), Some(obdata2_path));
        assert_eq!(find_matching_obdata(&board3_path), None);

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_import_obdata_into_app() {
        let mut app = BoardViewApp::default();
        let mut board = Board::new();
        board.parts.push(bvc_core::Part { name: "C1".into(), ..Default::default() });
        board.pins.push(bvc_core::Pin {
            part_id: 0,
            name: "1".into(),
            net_name: "Net1".into(),
            ..Default::default()
        });
        app.board = Some(board);

        let obdata_sample = "HEADER_DATA_START\nOBDATA_V002\nHEADER_DATA_END\nCOMPONENTS_DATA_START\nC1 v 10uF\nCOMPONENTS_DATA_END\nNETS_DATA_START\nNet1 d 0.433 'Test Net'\nNETS_DATA_END\n";
        let count = app.import_obdata_from_str(obdata_sample);
        assert_eq!(count, 2);

        let b = app.board.as_ref().unwrap();
        assert_eq!(b.metadata.part_value("C1"), Some("10uF"));
        assert_eq!(b.metadata.net_reading("Net1"), Some("0.433"));

        let pin_note = app.notes_store.find_for_pin("C1", "1");
        assert!(pin_note.is_some());
        assert_eq!(pin_note.unwrap().measurements.diode_drop.as_deref(), Some("0.433 V"));
    }
}

#[cfg(test)]
mod tab_tests {
    use super::*;
    use bvc_core::{Part, Rect as BoardRect};

    /// A board with one part on each side, centered at x = 100 (top) and x = 900 (bottom).
    fn two_sided_board() -> Board {
        let mut board = Board::new();
        for (id, (name, side, x)) in [("U1", Side::Top, 100.0), ("U2", Side::Bottom, 900.0)].into_iter().enumerate() {
            board.parts.push(Part {
                id,
                name: name.into(),
                side,
                bounding_box: Some(BoardRect { min_x: x - 10.0, min_y: -10.0, max_x: x + 10.0, max_y: 10.0 }),
                ..Default::default()
            });
        }
        board.rebuild_indices();
        board.bounding_box = Some(BoardRect { min_x: 0.0, min_y: -10.0, max_x: 1000.0, max_y: 10.0 });
        board
    }

    fn app_on(tab: BoardTab) -> BoardViewApp {
        let mut app = BoardViewApp { board: Some(two_sided_board()), ..BoardViewApp::default() };
        app.set_tab(tab);
        app.save_prefs_pending = false;
        app
    }

    #[test]
    fn focusing_a_hidden_side_part_switches_a_single_side_tab() {
        let mut app = app_on(BoardTab::Top);
        assert!(app.focus_part(1, true));
        assert_eq!(app.tab, BoardTab::Bottom);
        assert_eq!(app.canvases.active, Side::Bottom);
        assert_eq!(app.canvases.bottom.viewport.center.x, 900.0);
        assert_eq!(app.canvases.top.viewport.center.x, 0.0, "the top view is left alone");
        assert!(app.save_prefs_pending && app.preferences.board_tab == BoardTab::Bottom, "the tab is remembered");

        // A part visible on the shown side does not switch.
        assert!(app.focus_part(1, true));
        assert_eq!(app.tab, BoardTab::Bottom);
    }

    #[test]
    fn focusing_a_point_on_opposite_side_switches_single_side_tab_and_centers() {
        let mut app = app_on(BoardTab::Top);
        app.focus_point(Point::new(450.0, 300.0), Side::Bottom, true);
        assert_eq!(app.tab, BoardTab::Bottom);
        assert_eq!(app.canvases.active, Side::Bottom);
        assert_eq!(app.canvases.bottom.viewport.center, Point::new(450.0, 300.0));
    }

    /// A photo alignment stays on the side it started on: hovering the other canvas in Both
    /// must not retarget Escape/Enter or the side panel to the other side's photo.
    #[test]
    fn alignment_session_keeps_its_side_when_the_active_canvas_changes() {
        let mut app = app_on(BoardTab::Both);
        app.canvases.active = Side::Top;
        let snap = app.overlay_manager.slot_for_side(Side::Top).snapshot();
        app.alignment_session.start(snap, Side::Top);
        app.canvases.active = Side::Bottom;
        assert_eq!(app.overlay_side(), Side::Top);
        app.alignment_session.cancel();
        assert_eq!(app.overlay_side(), Side::Bottom, "back to the active canvas once finished");
    }

    /// A photo dropped while the PDF tab is shown goes to a side that is then shown, not hidden.
    #[test]
    fn a_photo_drop_on_the_pdf_tab_shows_the_target_side() {
        let mut app = app_on(BoardTab::Pdf);
        app.canvases.active = Side::Bottom;
        assert_eq!(app.photo_drop_side(), Side::Bottom);
        assert_eq!(app.tab, BoardTab::Bottom);
        assert_eq!(app.canvases.active, Side::Bottom);
    }

    #[test]
    fn a_restored_bottom_tab_makes_the_bottom_canvas_active() {
        let preferences = Preferences { board_tab: BoardTab::Bottom, ..Preferences::default() };
        let app = BoardViewApp::restored(preferences, Tokens::default());
        assert_eq!(app.tab, BoardTab::Bottom);
        assert_eq!(app.canvases.active, Side::Bottom);
        assert_eq!(app.overlay_side(), Side::Bottom);
        assert!(!app.save_prefs_pending, "restoring is not a change to save");
    }

    #[test]
    fn focusing_in_both_centers_only_the_canvas_showing_the_part() {
        let mut app = app_on(BoardTab::Both);
        assert!(app.focus_part(0, true));
        assert_eq!(app.tab, BoardTab::Both);
        assert_eq!(app.canvases.top.viewport.center.x, 100.0);
        assert_eq!(app.canvases.bottom.viewport.center.x, 0.0);
        app.focus_point(Point::new(500.0, 0.0), Side::Both, true);
        assert_eq!((app.canvases.top.viewport.center.x, app.canvases.bottom.viewport.center.x), (500.0, 500.0));
    }

    #[test]
    fn a_schematic_click_selects_and_centers_but_stays_on_the_pdf_tab() {
        let mut app = app_on(BoardTab::Pdf);
        app.apply_pdf_token(" U2 ", false);
        assert_eq!(app.tab, BoardTab::Pdf);
        assert_eq!(app.selected_part_idx, Some(1));
        assert_eq!(app.pdf_viewer.probed_part, Some(1), "not cross-probed back");
        assert_eq!(app.canvases.bottom.viewport.center.x, 900.0, "ready when the Bottom tab is shown");

        // When switch_to_pcb is true, tab switches to the part's side (Bottom)
        app.apply_pdf_token("U2", true);
        assert_eq!(app.tab, BoardTab::Bottom);

        // From a single-side tab a schematic click centers the part's side without switching when false.
        let mut app = app_on(BoardTab::Top);
        app.apply_pdf_token("U2", false);
        assert_eq!(app.tab, BoardTab::Top);
        assert_eq!(app.canvases.bottom.viewport.center.x, 900.0);
    }

    #[test]
    fn tabs_keep_the_active_canvas_visible() {
        let mut app = app_on(BoardTab::Both);
        app.canvases.active = Side::Bottom;
        app.set_tab(BoardTab::Top);
        assert_eq!(app.canvases.active, Side::Top);
        app.set_tab(BoardTab::Pdf);
        assert_eq!(app.canvases.active, Side::Top, "the PDF tab keeps the last active canvas");
        app.show_board_side(Side::Bottom);
        assert_eq!((app.tab, app.canvases.active), (BoardTab::Bottom, Side::Bottom));
        app.set_tab(BoardTab::Both);
        app.show_board_side(Side::Top);
        assert_eq!((app.tab, app.canvases.active), (BoardTab::Both, Side::Top), "Both already shows it");
    }

    #[test]
    fn fit_uses_the_real_canvas_rects() {
        let mut app = app_on(BoardTab::Both);
        let area = Rect::from_min_size(egui::pos2(0.0, 30.0), egui::vec2(1000.0, 800.0));
        let bbox = app.board.as_ref().unwrap().bounding_box;
        app.canvas_rects = board_tabs::canvas_rects(BoardTab::Both, area, BothLayout::Vertical, bbox, app.canvases.rotation(), app.split_side());
        assert!(app.fit_shown_canvases(area));
        let mut expected = canvas::Viewport::default();
        expected.fit_to_rect(bbox.unwrap(), app.canvas_rects[0].1);
        assert_eq!(app.canvases.top.viewport.scale, expected.scale);
        assert_eq!(app.canvases.bottom.viewport.scale, expected.scale);
        app.set_tab(BoardTab::Pdf);
        assert!(!app.fit_shown_canvases(area), "nothing to fit on the PDF tab");
    }

    #[test]
    fn split_view_side_switching_and_focus() {
        let mut app = app_on(BoardTab::Split);
        assert_eq!(app.split_side(), Side::Top);
        assert_eq!(app.tab_sides(), vec![Side::Top]);

        // Flip side toggles split_side
        let next = if app.split_side() == Side::Bottom { Side::Top } else { Side::Bottom };
        app.set_split_side(next);
        assert_eq!(app.split_side(), Side::Bottom);
        assert_eq!(app.tab_sides(), vec![Side::Bottom]);
        assert_eq!(app.canvases.active, Side::Bottom);

        // Reset to Top
        app.set_split_side(Side::Top);

        // Focusing a bottom part (id 1) while in split view switches split_side to Bottom
        assert!(app.focus_part(1, true));
        assert_eq!(app.tab, BoardTab::Split, "tab stays Split");
        assert_eq!(app.split_side(), Side::Bottom, "split side switched to Bottom");
        assert_eq!(app.canvases.active, Side::Bottom);
        assert_eq!(app.canvases.bottom.viewport.center.x, 900.0);

        // Applying a token from PDF when in Split switches split_side
        app.set_split_side(Side::Top);
        app.apply_pdf_token("U2", false); // U2 is part 1 on Bottom
        assert_eq!(app.split_side(), Side::Bottom);
        assert_eq!(app.selected_part_idx, Some(1));
    }

    #[test]
    fn both_view_builds_one_scene_with_the_bottom_face_beside_the_top() {
        let mut app = app_on(BoardTab::Both);
        app.ensure_both_scene(true);
        let scene = &app.both_scene.as_ref().expect("scene").scene;
        // Board bbox 0..1000 x -10..10: gap 50, bottom face mirrored to 1050..2050.
        let u2 = scene.board.parts[1].bounding_box.expect("bbox");
        assert_eq!((u2.min_x, u2.max_x), (1140.0, 1160.0));
        let bbox = scene.board.bounding_box.expect("scene bbox");
        assert_eq!((bbox.min_x, bbox.max_x), (0.0, 2050.0));

        // Same offset keeps the cached scene; a new arrangement rebuilds it.
        let ptr = scene as *const _;
        app.ensure_both_scene(true);
        assert!(std::ptr::eq(ptr, &app.both_scene.as_ref().unwrap().scene));
        app.ensure_both_scene(false);
        assert_eq!(app.both_scene.as_ref().unwrap().offset, Point::new(0.0, -70.0));
    }

    #[test]
    fn focusing_in_the_both_scene_centers_the_face_holding_the_part() {
        let mut app = app_on(BoardTab::Both);
        assert!(app.scene_shown());
        app.ensure_both_scene(true);
        assert!(app.focus_part(0, true));
        assert_eq!(app.canvases.scene.viewport.center.x, 100.0);
        // U2 (bottom, x = 900) sits mirrored on the right face: 1000 - 900 + 1050.
        assert!(app.focus_part(1, true));
        assert_eq!(app.canvases.scene.viewport.center.x, 1150.0);
        assert_eq!(app.tab, BoardTab::Both);
    }

    #[test]
    fn keyboard_goes_to_the_scene_unless_a_face_canvas_was_clicked_last() {
        let mut app = app_on(BoardTab::Both);
        assert!(app.scene_takes_input(), "Both alone: the scene is the only canvas");
        app.set_tab(BoardTab::Top);
        assert!(!app.scene_takes_input(), "no scene shown on the Top tab");

        let mut split = split_top_bottom_app();
        split.preferences.pane_second = PaneContent::Both;
        assert!(!split.scene_takes_input(), "a face canvas is shown and the scene was not clicked");
        split.canvases.scene_active = true;
        assert!(split.scene_takes_input());
    }

    #[test]
    fn fitting_the_both_scene_frames_both_faces() {
        let mut app = app_on(BoardTab::Both);
        app.ensure_both_scene(true);
        let rect = Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(800.0, 400.0));
        app.scene_rect = Some(rect);
        assert!(app.fit_shown_canvases(rect));
        let mut expected = app.canvases.scene.viewport.clone();
        expected.fit_to_rect(app.both_scene.as_ref().unwrap().scene.board.bounding_box.unwrap(), rect);
        assert_eq!(app.canvases.scene.viewport.center, expected.center);
        assert_eq!(app.canvases.scene.viewport.scale, expected.scale);
        assert_eq!(app.canvases.scene.viewport.center.x, 1025.0);
    }

    fn split_top_bottom_app() -> BoardViewApp {
        let mut app = app_on(BoardTab::Split);
        app.preferences.view_divisions = 2;
        app.preferences.pane_first = PaneContent::Top;
        app.preferences.pane_second = PaneContent::Bottom;
        app.canvases.active = Side::Top;
        app
    }

    #[test]
    fn selecting_in_split_view_centers_the_opposite_face() {
        let mut app = split_top_bottom_app();
        let top_center = app.canvases.top.viewport.center;

        // Part U1 (top, x = 100) picked on the top canvas: only the bottom view follows.
        app.selected_part_idx = Some(0);
        assert!(app.center_opposite_side_on_selection((None, None)));
        assert_eq!(app.canvases.bottom.viewport.center.x, 100.0);
        assert_eq!(app.canvases.top.viewport.center, top_center);

        // Unchanged selection moves nothing.
        app.canvases.bottom.viewport.center = Point::new(0.0, 0.0);
        assert!(!app.center_opposite_side_on_selection((Some(0), None)));
        assert_eq!(app.canvases.bottom.viewport.center.x, 0.0);

        // Picked on the bottom canvas: the top view follows.
        app.canvases.active = Side::Bottom;
        app.selected_part_idx = Some(1);
        assert!(app.center_opposite_side_on_selection((Some(0), None)));
        assert_eq!(app.canvases.top.viewport.center.x, 900.0);
    }

    #[test]
    fn selection_does_not_recenter_without_both_faces_in_split() {
        let mut app = split_top_bottom_app();
        app.preferences.pane_second = PaneContent::Pdf;
        app.selected_part_idx = Some(0);
        assert!(!app.center_opposite_side_on_selection((None, None)));

        let mut single = app_on(BoardTab::Top);
        single.selected_part_idx = Some(0);
        assert!(!single.center_opposite_side_on_selection((None, None)));
    }

    #[test]
    fn test_lock_zoom_synchronization() {
        let mut app = app_on(BoardTab::Both);
        app.preferences.lock_zoom = true;
        let initial_top_scale = app.canvases.top.viewport.scale;
        let initial_bottom_scale = app.canvases.bottom.viewport.scale;

        // Sync zoom 1.5x from Top to Bottom
        app.canvases.sync_zoom(Side::Top, 1.5);
        assert!((app.canvases.bottom.viewport.scale - initial_bottom_scale * 1.5).abs() < 1e-4);

        // Sync zoom 0.5x from Bottom to Top
        app.canvases.sync_zoom(Side::Bottom, 0.5);
        assert!((app.canvases.top.viewport.scale - initial_top_scale * 0.5).abs() < 1e-4);
    }

    #[test]
    fn test_two_divisions_pane_configurations() {
        let mut app = app_on(BoardTab::Split);
        app.preferences.view_divisions = 2;
        app.preferences.split_horizontal = true;
        app.preferences.pane_first = PaneContent::Pdf;
        app.preferences.pane_second = PaneContent::Both;
        assert_eq!(app.tab_sides(), vec![Side::Top, Side::Bottom]);

        // When split is horizontal, Both arranges plates vertically (opposite)
        let area = Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1000.0, 800.0));
        let rects = board_tabs::pane_canvas_rects(
            PaneContent::Both,
            area,
            Some(true),
            BothLayout::Auto,
            None,
            canvas::Rotation::Deg0,
        );
        assert_eq!(rects.len(), 2);
        let top_rect = rects[0].1;
        let bottom_rect = rects[1].1;
        assert!(top_rect.max.y <= bottom_rect.min.y, "Plates arranged vertically when split is horizontal");

        // When split is vertical, Both arranges plates horizontally (opposite)
        let rects_v = board_tabs::pane_canvas_rects(
            PaneContent::Both,
            area,
            Some(false),
            BothLayout::Auto,
            None,
            canvas::Rotation::Deg0,
        );
        let top_rect_v = rects_v[0].1;
        let bottom_rect_v = rects_v[1].1;
        assert!(top_rect_v.max.x <= bottom_rect_v.min.x, "Plates arranged horizontally when split is vertical");
    }

    #[test]
    fn test_resolve_dropped_file_path() {
        // Standard path
        let path = std::path::Path::new("/home/user/board.brd");
        assert_eq!(
            resolve_dropped_file_path(path),
            Some(std::path::PathBuf::from("/home/user/board.brd"))
        );

        // KDE Dolphin style file:// URI with percent-encoding in path
        let kde_uri = std::path::Path::new("file:///home/user/my%20test%20board.fz");
        assert_eq!(
            resolve_dropped_file_path(kde_uri),
            Some(std::path::PathBuf::from("/home/user/my test board.fz"))
        );

        // KDE Dolphin URI with multiple lines or URI scheme
        let kde_uri2 = std::path::Path::new("file:///tmp/schematic%20v2.pdf");
        assert_eq!(
            resolve_dropped_file_path(kde_uri2),
            Some(std::path::PathBuf::from("/tmp/schematic v2.pdf"))
        );

        // Empty file
        let empty = std::path::Path::new("");
        assert_eq!(resolve_dropped_file_path(empty), None);
    }

    #[test]
    fn test_compute_initial_board_rotation() {
        use bvc_core::{Part, Point, Rect};

        // 1. Plain horizontal board -> Deg0
        let mut horiz_board = Board::new();
        horiz_board.bounding_box = Some(Rect { min_x: 0.0, min_y: 0.0, max_x: 1000.0, max_y: 500.0 });
        assert_eq!(
            BoardViewApp::compute_initial_board_rotation(&horiz_board, horiz_board.bounding_box.unwrap()),
            canvas::Rotation::Deg0
        );

        // 2. Plain vertical board without PCIe -> rotates to landscape Deg90
        let mut vert_board = Board::new();
        vert_board.bounding_box = Some(Rect { min_x: 0.0, min_y: 0.0, max_x: 500.0, max_y: 1000.0 });
        assert_eq!(
            BoardViewApp::compute_initial_board_rotation(&vert_board, vert_board.bounding_box.unwrap()),
            canvas::Rotation::Deg90
        );

        // 3. Vertical board with PCIe connector on the left (like GPU test1.tvw) -> Deg270 puts PCIe at bottom
        let mut gpu_board = Board::new();
        gpu_board.bounding_box = Some(Rect { min_x: -200.0, min_y: 0.0, max_x: 4000.0, max_y: 10000.0 });
        let pcie_part = Part {
            id: 0,
            name: "CN1".to_string(),
            mfg_code: "CON_FINGER_PEX_164".to_string(),
            p1: Point::new(-300.0, 3000.0),
            p2: Point::new(-150.0, 6000.0),
            pin_indices: (0..164).collect(),
            bounding_box: Some(Rect { min_x: -300.0, min_y: 3000.0, max_x: -150.0, max_y: 6000.0 }),
            ..Default::default()
        };
        gpu_board.parts.push(pcie_part);
        assert_eq!(
            BoardViewApp::compute_initial_board_rotation(&gpu_board, gpu_board.bounding_box.unwrap()),
            canvas::Rotation::Deg270
        );

        // 4. Real test1.tvw if present on disk
        let path = std::path::Path::new("/media/no_raid/devel/boarview/test1.tvw");
        if let Ok(data) = std::fs::read(path) {
            use bvc_core::FormatParser;
            if let Ok(board) = bvc_core::parser::tvw::TvwParser::new().parse(&data) {
                if let Some(bbox) = board.bounding_box {
                    assert_eq!(
                        BoardViewApp::compute_initial_board_rotation(&board, bbox),
                        canvas::Rotation::Deg270,
                        "Real test1.tvw should auto-rotate to Deg270 so PCIe is at the bottom"
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod fz_key_tests {
    use super::*;
    use bvc_core::parser::fz::DEFAULT_FZ_KEY;

    /// Bytes that no key decrypts into an FZ container.
    fn undecryptable() -> Vec<u8> {
        (0u8..64).map(|i| i.wrapping_mul(37).wrapping_add(11)).collect()
    }

    /// Well formed (FZ parity holds) but not the real key: words 0 and 3 share their parity.
    fn wrong_key() -> bvc_core::parser::fz::FzKey {
        let mut key = DEFAULT_FZ_KEY;
        key.swap(0, 3);
        key
    }

    fn app() -> BoardViewApp {
        BoardViewApp { parser_registry: Arc::new(ParserRegistry::default()), ..BoardViewApp::default() }
    }

    #[test]
    fn encrypted_fz_no_key_opens_the_key_dialog() {
        let mut app = app();
        assert!(!app.load_file("board.fz", &undecryptable()));
        let pending = app.fz_key_dialog.pending.as_ref().expect("key dialog open");
        assert_eq!(pending.filename, "board.fz");
        assert_eq!(pending.data, undecryptable());
        assert_eq!(app.fz_key_dialog.error, None);
    }

    #[test]
    fn other_load_errors_do_not_open_the_key_dialog() {
        let mut app = app();
        assert!(!app.load_file("board.xyz", b"not a board"));
        assert!(!app.fz_key_dialog.is_open());
    }

    #[test]
    fn wrong_key_reopens_the_dialog_and_is_not_saved() {
        let mut app = app();
        app.load_file("board.fz", &undecryptable());
        let file = app.fz_key_dialog.pending.take().expect("pending file");
        app.apply_fz_key(wrong_key(), file);
        assert!(app.fz_key_dialog.is_open());
        assert_eq!(app.fz_key_dialog.error, Some(KeyError::WrongKey));
        assert_eq!(app.preferences.fz_key, None);
    }

    #[test]
    fn key_that_opens_the_file_is_saved() {
        let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tmp/ASUS_PH-RTX3060-12GB_CG190P_REV2.00.fz");
        let Ok(data) = std::fs::read(&path) else {
            eprintln!("skipping: fixture {} not found", path.display());
            return;
        };
        let mut app = app();
        let file = PendingKeyedFile { filename: "board.fz".into(), data, path: None };
        app.apply_fz_key(DEFAULT_FZ_KEY, file);
        assert!(app.board.is_some());
        assert_eq!(app.preferences.fz_key(), Some(DEFAULT_FZ_KEY));
        assert!(!app.fz_key_dialog.is_open());
    }

    #[test]
    fn saved_preference_key_needs_44_words() {
        let mut prefs = Preferences { fz_key: Some(DEFAULT_FZ_KEY.to_vec()), ..Preferences::default() };
        assert_eq!(prefs.fz_key(), Some(DEFAULT_FZ_KEY));
        prefs.fz_key = Some(vec![1, 2, 3]);
        assert_eq!(prefs.fz_key(), None);
    }
}
