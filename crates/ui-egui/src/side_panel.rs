//! Side inspection panel for BoardViewCraft.

use crate::i18n::{self, Language};
use crate::overlay::OverlayManager;
use crate::overlay_align::{AlignmentSession, MAX_PAIRS};
use crate::theme::Tokens;
use bvc_core::{Board, Point, Side};
use egui::{Button, Color32, DragValue, RichText, ScrollArea, Slider, TextEdit, Ui};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SearchSubTab {
    #[default]
    Parts,
    Nets,
    Notes,
}

#[derive(Default)]
pub struct SidePanelState {
    pub filter_part: String,
    pub filter_net: String,
    pub filter_notes: String,
    pub search_tab: SearchSubTab,
    /// Quick component prefix filter (e.g. "U", "R", "C", "Q", "D", "L", "F", "J").
    pub selected_prefix: Option<&'static str>,
    /// Photo overlay adjustment is in progress: the panel shows the overlay view
    /// (and the canvas manipulates the photo) until the user presses "Done".
    pub overlay_editing: bool,
    /// Part the board view should be centered on, requested by a search click.
    /// Consumed (and cleared) by the app right after `show_side_panel` runs.
    pub focus_part: Option<usize>,
    /// Specific point and side the board view should be centered on (e.g. clicking a pin in Net or Part tab).
    pub focus_point: Option<(bvc_core::Point, bvc_core::Side)>,
    /// Part whose details stay on screen while one of its pins, picked from those
    /// details, is selected. Dropped as soon as a different part (or none) is selected.
    pub stay_on_part: Option<usize>,
    /// Search matches, recomputed only when the filter text or the board changes.
    pub search: SearchCache,
    pub note_active_target: Option<bvc_core::NoteTarget>,
    pub note_target_is_pin: Option<bool>,
    /// Target to open the pin measurement dialog for.
    pub open_measurement_target: Option<bvc_core::NoteTarget>,
}

/// Identity of the board a cached search belongs to (address plus sizes, so a new board
/// loaded at the same address is still detected).
type BoardStamp = (usize, usize, usize, usize);

fn board_stamp(b: &Board) -> BoardStamp {
    (b as *const Board as usize, b.parts.len(), b.pins.len(), b.nets.len())
}

fn get_clipboard_text() -> Option<String> {
    arboard::Clipboard::new().ok().and_then(|mut cb| cb.get_text().ok())
}

/// Cached results of the part and net search lists.
///
/// The lists are virtualised (only visible rows are laid out), so the per-frame cost
/// no longer grows with the number of parts and nets; the filtering itself only runs
/// when the filter text or the board changes.
#[derive(Default)]
pub struct SearchCache {
    parts: Option<(BoardStamp, String, Option<&'static str>, Vec<usize>)>,
    nets: Option<(BoardStamp, String, Vec<String>)>,
    /// Number of times the match lists were recomputed (for tests).
    pub recomputes: usize,
}

impl SearchCache {
    /// Forgets cached matches (e.g. after a board is opened or closed).
    pub fn invalidate(&mut self) {
        self.parts = None;
        self.nets = None;
    }

    /// Indices of the parts matching `filter` and optional `prefix`, in board order.
    pub fn parts(&mut self, b: &Board, filter: &str, prefix: Option<&'static str>) -> &[usize] {
        let stamp = board_stamp(b);
        let needle = filter.trim().to_ascii_uppercase();
        let fresh = matches!(&self.parts, Some((s, n, p, _)) if *s == stamp && *n == needle && *p == prefix);
        if !fresh {
            self.recomputes += 1;
            self.parts = Some((stamp, needle.clone(), prefix, filter_part_indices(b, &needle, prefix)));
        }
        self.parts.as_ref().map(|(_, _, _, v)| v.as_slice()).unwrap_or_default()
    }

    /// Names of the nets matching `filter`, in name order.
    pub fn nets(&mut self, b: &Board, filter: &str) -> &[String] {
        let stamp = board_stamp(b);
        let needle = filter.trim().to_ascii_uppercase();
        let fresh = matches!(&self.nets, Some((s, n, _)) if *s == stamp && *n == needle);
        if !fresh {
            self.recomputes += 1;
            self.nets = Some((stamp, needle.clone(), filter_net_names(b, &needle)));
        }
        self.nets.as_ref().map(|(_, _, v)| v.as_slice()).unwrap_or_default()
    }
}

/// Matches a string against a pattern supporting wildcards (`*` and `?`).
/// If the pattern contains no wildcard characters, checks if `text` contains `pattern`.
pub fn wildcard_match(pattern: &str, text: &str) -> bool {
    if pattern.is_empty() {
        return true;
    }
    if !pattern.contains('*') && !pattern.contains('?') {
        return text.contains(pattern);
    }

    let p_bytes = pattern.as_bytes();
    let t_bytes = text.as_bytes();
    let mut p_idx = 0;
    let mut t_idx = 0;
    let mut star_idx = None;
    let mut match_idx = 0;

    while t_idx < t_bytes.len() {
        if p_idx < p_bytes.len() && (p_bytes[p_idx] == b'?' || p_bytes[p_idx] == t_bytes[t_idx]) {
            p_idx += 1;
            t_idx += 1;
        } else if p_idx < p_bytes.len() && p_bytes[p_idx] == b'*' {
            star_idx = Some(p_idx);
            p_idx += 1;
            match_idx = t_idx;
        } else if let Some(s) = star_idx {
            p_idx = s + 1;
            match_idx += 1;
            t_idx = match_idx;
        } else {
            return false;
        }
    }

    while p_idx < p_bytes.len() && p_bytes[p_idx] == b'*' {
        p_idx += 1;
    }

    p_idx == p_bytes.len()
}

/// Parts whose name matches the upper-case `needle` (with wildcard or substring)
/// and optional `prefix`.
pub fn filter_part_indices(b: &Board, needle: &str, prefix: Option<&str>) -> Vec<usize> {
    b.parts
        .iter()
        .enumerate()
        .filter(|(_, part)| {
            let name_upper = part.name.to_ascii_uppercase();
            if let Some(pfx) = prefix {
                if !name_upper.starts_with(pfx) {
                    return false;
                }
            }
            wildcard_match(needle, &name_upper)
        })
        .map(|(idx, _)| idx)
        .collect()
}

/// Nets whose name matches the upper-case `needle` (with wildcard or substring).
pub fn filter_net_names(b: &Board, needle: &str) -> Vec<String> {
    b.nets
        .keys()
        .filter(|name| {
            let name_upper = name.to_ascii_uppercase();
            wildcard_match(needle, &name_upper)
        })
        .cloned()
        .collect()
}

/// The selection-driven view of the side panel. The photo overlay view is not a
/// variant: it is shown while `SidePanelState::overlay_editing` is set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Net,
    Part,
    Search,
}

/// The detail view the side panel shows for the current selection: a pin, via or
/// net shows the net details, a part alone (or an unconnected pin) shows the part
/// details and an empty selection shows the search. `stay_on_part` keeps the part
/// details while browsing the pins of that part.
pub fn auto_view(part: bool, pin: bool, via: bool, net: bool, stay_on_part: bool) -> Tab {
    if part && stay_on_part {
        Tab::Part
    } else if net || via {
        Tab::Net
    } else if part || pin {
        Tab::Part
    } else {
        Tab::Search
    }
}

/// Selects only `part_id`, clearing any pin, via or net selection.
pub fn select_part_only(
    part_id: usize,
    selected_pin_idx: &mut Option<usize>,
    selected_via_idx: &mut Option<usize>,
    selected_part_idx: &mut Option<usize>,
    selected_net: &mut Option<String>,
) {
    *selected_part_idx = Some(part_id);
    *selected_pin_idx = None;
    *selected_via_idx = None;
    *selected_net = None;
}

/// Selects net `name` and its first pin (and that pin's part), as a net search click does.
/// The via selection is left as it is. Does nothing for an unknown net.
pub fn select_net(
    b: &Board,
    name: &str,
    selected_pin_idx: &mut Option<usize>,
    selected_part_idx: &mut Option<usize>,
    selected_net: &mut Option<String>,
) {
    let Some(net) = b.nets.get(name) else { return };
    *selected_net = Some(net.name.clone());
    *selected_pin_idx = net.pin_indices.first().copied();
    if let Some(p_idx) = *selected_pin_idx {
        *selected_part_idx = b.pins.get(p_idx).map(|p| p.part_id);
    }
}

/// Where the board view should move to show `part_id`: the world-space center of
/// the part (bounding box center, falling back to its first pin) and the view
/// side to display (unchanged when the part is already visible on `view_side`).
pub fn part_focus_target(board: &Board, part_id: usize, view_side: Side) -> Option<(Point, Side)> {
    let part = board.parts.get(part_id)?;
    let center = match part.bounding_box {
        Some(bbox) => bbox.center(),
        None => board.pins.get(*part.pin_indices.first()?)?.pos,
    };
    let side = if part.side.visible_on(view_side) { view_side } else { part.side };
    Some((center, side))
}

fn show_pinned_nets_section(
    ui: &mut Ui,
    b: &Board,
    tokens: &Tokens,
    pinned_nets: &mut std::collections::BTreeMap<String, egui::Color32>,
    selected_pin_idx: &mut Option<usize>,
    selected_part_idx: &mut Option<usize>,
    selected_net: &mut Option<String>,
    lang: Language,
) {
    if pinned_nets.is_empty() {
        return;
    }
    ui.add_space(8.0);
    ui.separator();
    ui.horizontal(|ui| {
        ui.label(RichText::new(format!("{} ({})", i18n::tr(lang, "side_panel.pinned_nets"), pinned_nets.len())).strong());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.small_button(i18n::tr(lang, "side_panel.unpin_all")).clicked() {
                pinned_nets.clear();
            }
        });
    });
    let mut to_remove = None;
    for (name, color) in pinned_nets.iter() {
        ui.horizontal(|ui| {
            ui.label(RichText::new("●").color(*color).size(14.0));
            if ui.link(RichText::new(name).strong()).on_hover_text("Select net").clicked() {
                select_net(b, name, selected_pin_idx, selected_part_idx, selected_net);
            }
            if let Some(net) = b.get_net(name) {
                ui.label(RichText::new(format!("({}p, {}v)", net.pin_indices.len(), net.via_indices.len())).color(tokens.text_dim()).size(11.0));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("✖").on_hover_text(i18n::tr(lang, "side_panel.unpin_net")).clicked() {
                    to_remove = Some(name.clone());
                }
            });
        });
    }
    if let Some(rem) = to_remove {
        pinned_nets.remove(&rem);
    }
}

pub fn show_side_panel(
    ui: &mut Ui,
    tokens: &Tokens,
    board: Option<&Board>,
    state: &mut SidePanelState,
    notes_store: &mut bvc_core::BoardNotesStore,
    overlay_manager: &mut OverlayManager,
    alignment_session: &mut AlignmentSession,
    selected_pin_idx: &mut Option<usize>,
    selected_via_idx: &mut Option<usize>,
    selected_part_idx: &mut Option<usize>,
    selected_net: &mut Option<String>,
    pinned_nets: &mut std::collections::BTreeMap<String, egui::Color32>,
    current_side: Side,
    current_rotation_rad: f32,
    current_sx: f32,
    current_sy: f32,
    lang: Language,
    on_load_photo: &mut Option<Side>,
    tolerance_pct: f32,
) {
    // Overlay adjustment stays on screen while a pin alignment is running, so it
    // can always be finished or cancelled.
    let calibrating = alignment_session.is_active();
    if state.overlay_editing || calibrating {
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let done = ui.add_enabled(!calibrating, Button::new(i18n::tr(lang, "overlay.done")));
                let done = if calibrating {
                    done.on_disabled_hover_text(i18n::tr(lang, "overlay.done_calibrating_hint"))
                } else {
                    done
                };
                if done.clicked() {
                    state.overlay_editing = false;
                }
            });
        });
        show_overlay_panel(
            ui,
            tokens,
            overlay_manager,
            alignment_session,
            current_side,
            current_rotation_rad,
            current_sx,
            current_sy,
            lang,
            on_load_photo,
        );
        return;
    }

    let Some(b) = board else {
        ui.label(RichText::new(i18n::tr(lang, "side_panel.no_board_loaded")).color(tokens.text_dim()));
        return;
    };

    if state.stay_on_part != *selected_part_idx {
        state.stay_on_part = None;
    }
    let view = auto_view(
        selected_part_idx.is_some(),
        selected_pin_idx.is_some(),
        selected_via_idx.is_some(),
        selected_net.is_some(),
        state.stay_on_part.is_some(),
    );

    // Detail views get a way back to the search, which clears the selection.
    if view != Tab::Search {
        if ui.button(i18n::tr(lang, "side_panel.back_to_search")).clicked() {
            *selected_part_idx = None;
            *selected_pin_idx = None;
            *selected_via_idx = None;
            *selected_net = None;
            return;
        }
        ui.separator();
    }

    match view {
        Tab::Net => {
            if let Some(net_name) = selected_net {
                ui.horizontal(|ui| {
                    ui.heading(RichText::new(format!("Net: {net_name}")).color(tokens.accent()));
                    if ui.button("📋").on_hover_text("Copy full net details (TSV) to clipboard").clicked() {
                        let text = export_net_details_tsv(b, net_name);
                        ui.ctx().copy_text(text);
                    }
                    let is_pinned = pinned_nets.contains_key(net_name);
                    let pin_label = if is_pinned {
                        format!("📌 {}", i18n::tr(lang, "side_panel.unpin_net"))
                    } else {
                        format!("📌 {}", i18n::tr(lang, "side_panel.pin_net"))
                    };
                    if ui.button(pin_label).clicked() {
                        if is_pinned {
                            pinned_nets.remove(net_name);
                        } else {
                            let color = crate::canvas::next_pinned_color(pinned_nets);
                            pinned_nets.insert(net_name.clone(), color);
                        }
                    }
                });
                if let Some(color_mut) = pinned_nets.get_mut(net_name) {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Color:").color(tokens.text_dim()));
                        for &pal_color in &crate::canvas::PINNED_NET_PALETTE {
                            let is_active = *color_mut == pal_color;
                            let marker = if is_active { "●" } else { "○" };
                            if ui.selectable_label(is_active, RichText::new(marker).color(pal_color).size(15.0)).clicked() {
                                *color_mut = pal_color;
                            }
                        }
                    });
                }
                if let Some(net) = b.get_net(net_name) {
                    ui.label(
                        RichText::new(format!(
                            "Connected: {} pins, {} vias",
                            net.pin_indices.len(),
                            net.via_indices.len()
                        ))
                        .color(tokens.text_dim()),
                    );
                    for (key, value) in [
                        ("side_panel.diode", b.metadata.net_reading(net_name)),
                        ("side_panel.resistance", b.metadata.net_resistance(net_name)),
                        ("side_panel.voltage", b.metadata.net_voltage(net_name)),
                        ("side_panel.signal", b.metadata.net_signal(net_name)),
                    ] {
                        if let Some(value) = value {
                            ui.label(RichText::new(format!("{}: {value}", i18n::tr(lang, key))).color(tokens.text_dim()));
                        }
                    }

                    let related = b.related_nets(net_name);
                    if !related.is_empty() {
                        ui.add_space(8.0);
                        ui.label(RichText::new(i18n::tr(lang, "side_panel.related_nets")).strong());
                        for rel in &related {
                            ui.horizontal(|ui| {
                                let comp_desc = if let Some(val) = &rel.component_value {
                                    format!("{} ({val})", rel.component_name)
                                } else {
                                    rel.component_name.clone()
                                };
                                if let Some(&part_id) = b.part_by_name.get(&rel.component_name.to_ascii_uppercase()) {
                                    if ui.link(RichText::new(&comp_desc).color(tokens.text())).on_hover_text("Select bridge component").clicked() {
                                        select_part_only(part_id, selected_pin_idx, selected_via_idx, selected_part_idx, selected_net);
                                    }
                                } else {
                                    ui.label(RichText::new(&comp_desc).color(tokens.text()));
                                }
                                ui.label(RichText::new("→").color(tokens.text_dim()));
                                if ui.link(RichText::new(&rel.net_name).color(tokens.accent()).strong()).on_hover_text("Select related net").clicked() {
                                    select_net(b, &rel.net_name, selected_pin_idx, selected_part_idx, selected_net);
                                }
                            });
                        }
                    }

                    ui.add_space(8.0);
                    ui.label(RichText::new(i18n::tr(lang, "side_panel.pins_on_net")).strong());

                    let row_height = 20.0;
                    ScrollArea::vertical()
                        .id_salt("net_pins_scroll")
                        .max_height(280.0)
                        .show_rows(ui, row_height, net.pin_indices.len(), |ui, row_range| {
                            for row_idx in row_range {
                                let pin_idx = net.pin_indices[row_idx];
                                if let Some(pin) = b.pins.get(pin_idx) {
                                    let part_name = b
                                        .parts
                                        .get(pin.part_id)
                                        .map(|p| p.name.as_str())
                                        .unwrap_or("?");

                                    let side_str = match pin.side {
                                        Side::Top => "Top",
                                        Side::Bottom => "Bottom",
                                        Side::Both => "Both",
                                    };

                                    let is_cur_side = pin.side.visible_on(current_side);
                                    let meta = pin_metadata(b, part_name, pin);
                                    let meas_suffix = pin_technician_measurements_suffix(notes_store, part_name, &pin.name, Some(&meta), tolerance_pct);
                                    let label_text = format!(
                                        "{}.{} ({}) [{:.1}, {:.1}]{}{}",
                                        part_name,
                                        pin.name,
                                        side_str,
                                        pin.pos.x,
                                        pin.pos.y,
                                        // Net-level voltage/reading are shown once above; rows only add pin readings.
                                        b.metadata
                                            .pin_reading(part_name, &pin.name)
                                            .map(|r| format!(" · {}: {r}", i18n::tr(lang, "side_panel.diode")))
                                            .unwrap_or_default(),
                                        meas_suffix
                                    );

                                    let color = if is_cur_side {
                                        tokens.pin_highlight_cur_side()
                                    } else {
                                        tokens.pin_highlight_opp_side()
                                    };

                                    let is_selected = *selected_pin_idx == Some(pin_idx);
                                    // The side colour comes from the board theme, which may not contrast
                                    // with the app theme's panel background: show it as a swatch and keep
                                    // the label in the app's own text colour.
                                    let response = ui
                                        .horizontal(|ui| {
                                            let size = ui.text_style_height(&egui::TextStyle::Body) * 0.6;
                                            let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
                                            ui.painter().circle_filled(rect.center(), size / 2.0, color);
                                            ui.selectable_label(is_selected, label_text.as_str())
                                        })
                                        .inner;
                                    if response.clicked() {
                                        *selected_pin_idx = Some(pin_idx);
                                        *selected_via_idx = None;
                                        *selected_part_idx = Some(pin.part_id);
                                        state.focus_point = Some((pin.pos, pin.side));
                                    }
                                    response.context_menu(|ui| {
                                        let pin_has_meas = notes_store.find_for_pin(part_name, &pin.name).is_some();
                                        let meas_text = if pin_has_meas {
                                            format!("📏 {}", i18n::tr(lang, "context_menu.edit_measurement"))
                                        } else {
                                            format!("📏 {}", i18n::tr(lang, "context_menu.add_measurement"))
                                        };
                                        if ui.button(RichText::new(meas_text).color(tokens.accent()).strong()).clicked() {
                                            state.open_measurement_target = Some(bvc_core::NoteTarget::pin(part_name, &pin.name));
                                            ui.close();
                                        }
                                        if ui.button("Copy Pin Details").clicked() {
                                            ui.ctx().copy_text(label_text.clone());
                                            ui.close();
                                        }
                                        if ui.button("Copy Coordinates").clicked() {
                                            ui.ctx().copy_text(format!("{:.3}, {:.3}", pin.pos.x, pin.pos.y));
                                            ui.close();
                                        }
                                    });
                                }
                            }
                        });

                    if !net.via_indices.is_empty() {
                        ui.add_space(8.0);
                        ui.label(RichText::new(i18n::tr(lang, "side_panel.vias_on_net")).strong());
                        let via_row_height = 18.0;
                        ScrollArea::vertical()
                            .id_salt("net_vias_scroll")
                            .max_height(150.0)
                            .show_rows(ui, via_row_height, net.via_indices.len(), |ui, row_range| {
                                for row_idx in row_range {
                                    let via_idx = net.via_indices[row_idx];
                                    if let Some(via) = b.vias.get(via_idx) {
                                        let side_str = match via.side {
                                            Side::Top => "Top",
                                            Side::Bottom => "Bottom",
                                            Side::Both => "Both",
                                        };
                                        ui.label(
                                            RichText::new(format!(
                                                "Via #{} ({}) [{:.1}, {:.1}]",
                                                via.id, side_str, via.pos.x, via.pos.y
                                            ))
                                            .color(tokens.text_dim()),
                                        );
                                    }
                                }
                            });
                    }
                    show_pinned_nets_section(ui, b, tokens, pinned_nets, selected_pin_idx, selected_part_idx, selected_net, lang);
                }
            } else {
                ui.label(RichText::new(i18n::tr(lang, "side_panel.click_pin_view_net")).color(tokens.text_dim()));
                show_pinned_nets_section(ui, b, tokens, pinned_nets, selected_pin_idx, selected_part_idx, selected_net, lang);
            }
        }
        Tab::Part => {
            if let Some(part_id) = selected_part_idx {
                if let Some(part) = b.parts.get(*part_id) {
                    ui.horizontal(|ui| {
                        ui.heading(RichText::new(format!("Part: {}", part.name)).color(tokens.accent()));
                        if ui.button("📋").on_hover_text("Copy full part details (TSV) to clipboard").clicked() {
                            let text = export_part_details_tsv(b, part);
                            ui.ctx().copy_text(text);
                        }
                    });
                    let side_str = match part.side {
                        Side::Top => "Top",
                        Side::Bottom => "Bottom",
                        Side::Both => "Both",
                    };
                    ui.label(
                        RichText::new(format!("Side: {side_str} | Pins: {}", part.pin_indices.len()))
                            .color(tokens.text_dim()),
                    );
                    if !part.mfg_code.is_empty() {
                        ui.label(
                            RichText::new(format!("{}: {}", i18n::tr(lang, "side_panel.package"), part.mfg_code))
                                .color(tokens.text_dim()),
                        );
                    }
                    if let Some(value) = b.metadata.part_value(&part.name) {
                        ui.label(
                            RichText::new(format!("{}: {value}", i18n::tr(lang, "side_panel.value")))
                                .color(tokens.text_dim()),
                        );
                    }

                    ui.add_space(8.0);
                    ui.label(RichText::new(i18n::tr(lang, "side_panel.pins")).strong());

                    let row_height = 20.0;
                    ScrollArea::vertical()
                        .id_salt("part_pins_scroll")
                        .max_height(220.0)
                        .show_rows(ui, row_height, part.pin_indices.len(), |ui, row_range| {
                            for row_idx in row_range {
                                let pin_idx = part.pin_indices[row_idx];
                                if let Some(pin) = b.pins.get(pin_idx) {
                                    let is_selected = *selected_pin_idx == Some(pin_idx);
                                    let meta = pin_metadata(b, &part.name, pin);
                                    let meas_suffix = pin_technician_measurements_suffix(notes_store, &part.name, &pin.name, Some(&meta), tolerance_pct);
                                    let pin_label = format!(
                                        "Pin {}: Net '{}'{}{}",
                                        pin.name,
                                        if pin.net_name.is_empty() {
                                            "UNCONNECTED"
                                        } else {
                                            &pin.net_name
                                        },
                                        pin_metadata_suffix(b, lang, &part.name, pin),
                                        meas_suffix
                                    );

                                    if is_selected {
                                        *selected_pin_idx = Some(pin_idx);
                                        *selected_net = if pin.net_name.is_empty() {
                                            None
                                        } else {
                                            Some(pin.net_name.clone())
                                        };
                                    }

                                    let response = ui.selectable_label(
                                        is_selected,
                                        RichText::new(&pin_label).color(tokens.text()),
                                    );
                                    if response.clicked() {
                                        *selected_pin_idx = Some(pin_idx);
                                        *selected_via_idx = None;
                                        state.stay_on_part = *selected_part_idx;
                                        *selected_net = if pin.net_name.is_empty() {
                                            None
                                        } else {
                                            Some(pin.net_name.clone())
                                        };
                                        state.focus_point = Some((pin.pos, pin.side));
                                    }
                                    response.context_menu(|ui| {
                                        let pin_has_meas = notes_store.find_for_pin(&part.name, &pin.name).is_some();
                                        let meas_text = if pin_has_meas {
                                            format!("📏 {}", i18n::tr(lang, "context_menu.edit_measurement"))
                                        } else {
                                            format!("📏 {}", i18n::tr(lang, "context_menu.add_measurement"))
                                        };
                                        if ui.button(RichText::new(meas_text).color(tokens.accent()).strong()).clicked() {
                                            state.open_measurement_target = Some(bvc_core::NoteTarget::pin(&part.name, &pin.name));
                                            ui.close();
                                        }
                                        if ui.button("Copy Pin Label").clicked() {
                                            ui.ctx().copy_text(pin_label.clone());
                                            ui.close();
                                        }
                                        if !pin.net_name.is_empty() {
                                            if ui.button("Copy Net Name").clicked() {
                                                ui.ctx().copy_text(pin.net_name.clone());
                                                ui.close();
                                            }
                                        }
                                    });
                                }
                            }
                        });

                    // Pin Measurements Section: Collect all pins that have measurements (D, R, V, comments)
                    struct MeasuredPin<'a> {
                        pin_idx: usize,
                        pin_name: &'a str,
                        net_name: &'a str,
                        d_val: Option<String>,
                        r_val: Option<String>,
                        v_val: Option<String>,
                        d_comp: Option<bvc_core::MeasurementComparison>,
                        r_comp: Option<bvc_core::MeasurementComparison>,
                        v_comp: Option<bvc_core::MeasurementComparison>,
                        comments: Option<String>,
                        has_user_note: bool,
                    }

                    let mut measured_pins = Vec::new();
                    for &pidx in &part.pin_indices {
                        if let Some(pin) = b.pins.get(pidx) {
                            let note = notes_store.find_for_pin(&part.name, &pin.name);
                            let user_d = note.and_then(|n| n.measurements.diode_drop.clone());
                            let user_r = note.and_then(|n| n.measurements.resistance.clone());
                            let user_v = note.and_then(|n| n.measurements.voltage.clone());
                            let user_comm = note.and_then(|n| (!n.text.trim().is_empty()).then(|| n.text.clone()));

                            let ref_d = b.metadata.pin_reading(&part.name, &pin.name);
                            let ref_r = (!pin.net_name.is_empty()).then(|| b.metadata.net_resistance(&pin.net_name)).flatten();
                            let ref_v = (!pin.net_name.is_empty()).then(|| b.metadata.net_voltage(&pin.net_name)).flatten();

                            let d_comp = user_d.as_deref().zip(ref_d).and_then(|(u, r)| bvc_core::compare_measurement(u, r, tolerance_pct));
                            let r_comp = user_r.as_deref().zip(ref_r).and_then(|(u, r)| bvc_core::compare_measurement(u, r, tolerance_pct));
                            let v_comp = user_v.as_deref().zip(ref_v).and_then(|(u, r)| bvc_core::compare_measurement(u, r, tolerance_pct));

                            let d_val = user_d.or_else(|| ref_d.map(String::from));
                            let r_val = user_r.or_else(|| ref_r.map(String::from));
                            let v_val = user_v.or_else(|| ref_v.map(String::from));
                            let comments = user_comm;

                            if d_val.is_some() || r_val.is_some() || v_val.is_some() || comments.is_some() {
                                measured_pins.push(MeasuredPin {
                                    pin_idx: pidx,
                                    pin_name: &pin.name,
                                    net_name: &pin.net_name,
                                    d_val,
                                    r_val,
                                    v_val,
                                    d_comp,
                                    r_comp,
                                    v_comp,
                                    comments,
                                    has_user_note: note.is_some(),
                                });
                            }
                        }
                    }

                    // Button to add a new measurement to a pin of this component
                    ui.add_space(6.0);
                    let add_meas_btn_label = format!("+ 📏 {}", i18n::tr(lang, "side_panel.add_pin_measurement"));
                    if ui.button(RichText::new(add_meas_btn_label).color(tokens.accent()).small()).clicked() {
                        let target_pin = (*selected_pin_idx)
                            .and_then(|idx| b.pins.get(idx))
                            .map(|p| p.name.as_str())
                            .or_else(|| part.pin_indices.first().and_then(|&idx| b.pins.get(idx)).map(|p| p.name.as_str()))
                            .unwrap_or("1");
                        state.open_measurement_target = Some(bvc_core::NoteTarget::pin(&part.name, target_pin));
                    }

                    // ONLY display the Pin Measurements section IF there are measurements!
                    // "si no hay medida que no lo muestre"
                    if !measured_pins.is_empty() {
                        ui.add_space(8.0);
                        ui.separator();
                        ui.add_space(4.0);

                        ui.heading(RichText::new(format!("📏 {}", i18n::tr(lang, "side_panel.pin_measurements"))).color(tokens.accent()).small());

                        ScrollArea::vertical()
                            .id_salt("part_measured_pins_scroll")
                            .max_height(240.0)
                            .show(ui, |ui| {
                                for mp in &measured_pins {
                                    let is_pin_selected = *selected_pin_idx == Some(mp.pin_idx);
                                    let net_str = if mp.net_name.is_empty() { "UNCONNECTED" } else { mp.net_name };

                                    ui.group(|ui| {
                                        ui.horizontal(|ui| {
                                            let pin_text = RichText::new(format!("📌 Pin {}", mp.pin_name)).strong().color(if is_pin_selected { tokens.accent() } else { tokens.text() });
                                            if ui.selectable_label(is_pin_selected, pin_text).clicked() {
                                                *selected_pin_idx = Some(mp.pin_idx);
                                                *selected_via_idx = None;
                                                state.stay_on_part = *selected_part_idx;
                                                *selected_net = if mp.net_name.is_empty() { None } else { Some(mp.net_name.to_string()) };
                                                if let Some(pin) = b.pins.get(mp.pin_idx) {
                                                    state.focus_point = Some((pin.pos, pin.side));
                                                }
                                            }
                                            ui.label(RichText::new(format!("({net_str})")).color(tokens.text_dim()).small());

                                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                if ui.small_button("✏️").on_hover_text(i18n::tr(lang, "measurement.edit")).clicked() {
                                                    state.open_measurement_target = Some(bvc_core::NoteTarget::pin(&part.name, mp.pin_name));
                                                }
                                                if mp.has_user_note {
                                                    if ui.small_button("🗑").on_hover_text(i18n::tr(lang, "notes.delete")).clicked() {
                                                        let target = bvc_core::NoteTarget::pin(&part.name, mp.pin_name);
                                                        notes_store.remove(&target);
                                                    }
                                                }
                                            });
                                        });

                                        ui.horizontal_wrapped(|ui| {
                                            if let Some(ref d) = mp.d_val {
                                                ui.label(RichText::new(format!("D: {d}")).color(tokens.accent()).strong());
                                                if let Some(ref comp) = mp.d_comp {
                                                    let badge_color = if comp.is_pass {
                                                        egui::Color32::from_rgb(0x40, 0xc0, 0x57)
                                                    } else {
                                                        egui::Color32::from_rgb(0xfa, 0x52, 0x52)
                                                    };
                                                    ui.label(RichText::new(comp.badge_text()).color(badge_color).strong().small());
                                                }
                                            }
                                            if let Some(ref r) = mp.r_val {
                                                ui.label(RichText::new(format!("R: {r}")).color(tokens.text()).strong());
                                                if let Some(ref comp) = mp.r_comp {
                                                    let badge_color = if comp.is_pass {
                                                        egui::Color32::from_rgb(0x40, 0xc0, 0x57)
                                                    } else {
                                                        egui::Color32::from_rgb(0xfa, 0x52, 0x52)
                                                    };
                                                    ui.label(RichText::new(comp.badge_text()).color(badge_color).strong().small());
                                                }
                                            }
                                            if let Some(ref v) = mp.v_val {
                                                ui.label(RichText::new(format!("V: {v}")).color(tokens.accent()).strong());
                                                if let Some(ref comp) = mp.v_comp {
                                                    let badge_color = if comp.is_pass {
                                                        egui::Color32::from_rgb(0x40, 0xc0, 0x57)
                                                    } else {
                                                        egui::Color32::from_rgb(0xfa, 0x52, 0x52)
                                                    };
                                                    ui.label(RichText::new(comp.badge_text()).color(badge_color).strong().small());
                                                }
                                            }
                                        });

                                        if let Some(ref comment) = mp.comments {
                                            ui.label(RichText::new(format!("💬 {comment}")).color(tokens.text_dim()).small());
                                        }
                                    });
                                    ui.add_space(2.0);
                                }
                            });
                    }
                }
            } else {
                ui.label(RichText::new(i18n::tr(lang, "side_panel.click_pin_view_part")).color(tokens.text_dim()));
            }
        }
        Tab::Search => {
            // Sub-tabs: Components, Nets, Notes
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(4.0, 0.0);
                let parts_active = state.search_tab == SearchSubTab::Parts;
                let nets_active = state.search_tab == SearchSubTab::Nets;
                let notes_active = state.search_tab == SearchSubTab::Notes;

                let notes_count = notes_store.notes.len();
                let notes_label = if notes_count > 0 {
                    format!("📝 {} ({})", i18n::tr(lang, "side_panel.tab_notes"), notes_count)
                } else {
                    format!("📝 {}", i18n::tr(lang, "side_panel.tab_notes"))
                };

                if ui.selectable_label(parts_active, format!("🔍 {}", i18n::tr(lang, "side_panel.tab_parts"))).clicked() {
                    state.search_tab = SearchSubTab::Parts;
                }
                if ui.selectable_label(nets_active, format!("🌐 {}", i18n::tr(lang, "side_panel.tab_nets"))).clicked() {
                    state.search_tab = SearchSubTab::Nets;
                }
                if ui.selectable_label(notes_active, notes_label).clicked() {
                    state.search_tab = SearchSubTab::Notes;
                }
            });
            ui.separator();

            match state.search_tab {
                SearchSubTab::Parts => {
                    ui.label(RichText::new(i18n::tr(lang, "side_panel.search_parts")).strong());
                    let part_input = ui.add(
                        TextEdit::singleline(&mut state.filter_part)
                            .hint_text(i18n::tr(lang, "side_panel.search_parts_hint")),
                    );
                    part_input.context_menu(|ui| {
                        if ui.button(i18n::tr(lang, "context_menu.paste")).clicked() {
                            if let Some(text) = get_clipboard_text() {
                                let text = text.replace("\r\n", "\n").replace('\n', " ");
                                state.filter_part.push_str(text.trim());
                            } else {
                                ui.ctx().send_viewport_cmd(egui::ViewportCommand::RequestPaste);
                            }
                            ui.close();
                        }
                        if !state.filter_part.is_empty() && ui.button(i18n::tr(lang, "context_menu.clear")).clicked() {
                            state.filter_part.clear();
                            ui.close();
                        }
                    });

                    // Quick prefix filter chips: All, U, R, C, Q, D, L, F, J
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(3.0, 3.0);
                        let all_selected = state.selected_prefix.is_none();
                        if ui.selectable_label(all_selected, "All").clicked() {
                            state.selected_prefix = None;
                        }
                        const PREFIXES: [&str; 8] = ["U", "R", "C", "Q", "D", "L", "F", "J"];
                        for &pfx in &PREFIXES {
                            let is_active = state.selected_prefix == Some(pfx);
                            if ui.selectable_label(is_active, pfx).clicked() {
                                state.selected_prefix = if is_active { None } else { Some(pfx) };
                            }
                        }
                    });

                    let row_height = ui.spacing().interact_size.y;
                    let part_matches = state.search.parts(b, &state.filter_part, state.selected_prefix);
                    let mut clicked_part = None;
                    ScrollArea::vertical()
                        .id_salt("search_parts_scroll")
                        .max_height(340.0)
                        .show_rows(ui, row_height, part_matches.len(), |ui, row_range| {
                            for &idx in &part_matches[row_range] {
                                let Some(part) = b.parts.get(idx) else { continue };
                                let is_selected = *selected_part_idx == Some(part.id);
                                let has_note = notes_store.notes.iter().any(|n| n.target.component_name == part.name);
                                let note_badge = if has_note { " 📝" } else { "" };
                                let response = ui.selectable_label(
                                    is_selected,
                                    format!("{} ({:?}){}", part.name, part.side, note_badge),
                                );
                                if response.clicked() {
                                    clicked_part = Some(part.id);
                                }
                                response.context_menu(|ui| {
                                    if ui.button(i18n::tr(lang, "context_menu.copy_part_name")).clicked() {
                                        ui.ctx().copy_text(part.name.clone());
                                        ui.close();
                                    }
                                    if ui.button(i18n::tr(lang, "context_menu.copy_part_details")).clicked() {
                                        let tsv = export_part_details_tsv(b, part);
                                        ui.ctx().copy_text(tsv);
                                        ui.close();
                                    }
                                });
                            }
                        });
                    if let Some(part_id) = clicked_part {
                        select_part_only(part_id, selected_pin_idx, selected_via_idx, selected_part_idx, selected_net);
                        state.focus_part = Some(part_id);
                    }
                }
                SearchSubTab::Nets => {
                    ui.label(RichText::new(i18n::tr(lang, "side_panel.search_nets")).strong());
                    let net_input = ui.add(
                        TextEdit::singleline(&mut state.filter_net)
                            .hint_text(i18n::tr(lang, "side_panel.search_nets_hint")),
                    );
                    net_input.context_menu(|ui| {
                        if ui.button(i18n::tr(lang, "context_menu.paste")).clicked() {
                            if let Some(text) = get_clipboard_text() {
                                let text = text.replace("\r\n", "\n").replace('\n', " ");
                                state.filter_net.push_str(text.trim());
                            } else {
                                ui.ctx().send_viewport_cmd(egui::ViewportCommand::RequestPaste);
                            }
                            ui.close();
                        }
                        if !state.filter_net.is_empty() && ui.button(i18n::tr(lang, "context_menu.clear")).clicked() {
                            state.filter_net.clear();
                            ui.close();
                        }
                    });

                    let row_height = ui.spacing().interact_size.y;
                    let net_matches = state.search.nets(b, &state.filter_net);
                    ScrollArea::vertical()
                        .id_salt("search_nets_scroll")
                        .max_height(340.0)
                        .show_rows(ui, row_height, net_matches.len(), |ui, row_range| {
                            for name in &net_matches[row_range] {
                                let Some(net) = b.nets.get(name) else { continue };
                                let is_selected = selected_net.as_deref() == Some(name.as_str());
                                let is_pinned = pinned_nets.get(name).copied();
                                ui.horizontal(|ui| {
                                    if let Some(pin_col) = is_pinned {
                                        ui.label(RichText::new("●").color(pin_col).size(13.0));
                                    }
                                    let response = ui.selectable_label(
                                        is_selected,
                                        format!("{} ({} pins)", name, net.pin_indices.len()),
                                    );
                                    if response.clicked() {
                                        select_net(b, name, selected_pin_idx, selected_part_idx, selected_net);
                                    }
                                    response.context_menu(|ui| {
                                        let pin_act = if is_pinned.is_some() {
                                            format!("📌 {}", i18n::tr(lang, "side_panel.unpin_net"))
                                        } else {
                                            format!("📌 {}", i18n::tr(lang, "side_panel.pin_net"))
                                        };
                                        if ui.button(pin_act).clicked() {
                                            if is_pinned.is_some() {
                                                pinned_nets.remove(name);
                                            } else {
                                                let col = crate::canvas::next_pinned_color(pinned_nets);
                                                pinned_nets.insert(name.clone(), col);
                                            }
                                            ui.close();
                                        }
                                        if ui.button(i18n::tr(lang, "context_menu.copy_net")).clicked() {
                                            ui.ctx().copy_text(name.clone());
                                            ui.close();
                                        }
                                        if ui.button(i18n::tr(lang, "context_menu.copy_net_details")).clicked() {
                                            let tsv = export_net_details_tsv(b, name);
                                            ui.ctx().copy_text(tsv);
                                            ui.close();
                                        }
                                    });
                                });
                            }
                        });
                    show_pinned_nets_section(ui, b, tokens, pinned_nets, selected_pin_idx, selected_part_idx, selected_net, lang);
                }
                SearchSubTab::Notes => {
                    ui.label(RichText::new(i18n::tr(lang, "side_panel.notes_list")).strong());
                    ui.add(
                        TextEdit::singleline(&mut state.filter_notes)
                            .hint_text(i18n::tr(lang, "side_panel.filter_notes_hint")),
                    );

                    let filter_lower = state.filter_notes.trim().to_ascii_lowercase();
                    let matching_notes: Vec<_> = notes_store
                        .notes
                        .iter()
                        .filter(|note| {
                            if filter_lower.is_empty() {
                                return true;
                            }
                            let label = note.target.display_label().to_ascii_lowercase();
                            let text = note.text.to_ascii_lowercase();
                            label.contains(&filter_lower) || text.contains(&filter_lower)
                        })
                        .collect();

                    if matching_notes.is_empty() {
                        ui.add_space(8.0);
                        ui.label(RichText::new(i18n::tr(lang, "side_panel.no_notes")).color(tokens.text_dim()).italics());
                    } else {
                        let mut target_to_select = None;
                        ScrollArea::vertical()
                            .id_salt("search_notes_scroll")
                            .max_height(340.0)
                            .show(ui, |ui| {
                                for note in matching_notes {
                                    let target_label = note.target.display_label();
                                    let icon = if note.target.pin_name.is_some() { "📌" } else { "📦" };
                                    let mut summary_parts = Vec::new();
                                    if let Some(ref v) = note.measurements.voltage {
                                        summary_parts.push(v.as_str());
                                    }
                                    if let Some(ref r) = note.measurements.resistance {
                                        summary_parts.push(r.as_str());
                                    }
                                    if let Some(ref d) = note.measurements.diode_drop {
                                        summary_parts.push(d.as_str());
                                    }
                                    let meas_str = if summary_parts.is_empty() {
                                        String::new()
                                    } else {
                                        format!(" [{}]", summary_parts.join(", "))
                                    };

                                    let header = format!("{icon} {target_label}{meas_str}");
                                    let is_active = state.note_active_target.as_ref() == Some(&note.target);
                                    let resp = ui.selectable_label(is_active, RichText::new(header).strong());
                                    if !note.text.is_empty() {
                                        ui.label(RichText::new(&note.text).color(tokens.text_dim()).small());
                                    }
                                    ui.add_space(2.0);

                                    if resp.clicked() {
                                        target_to_select = Some(note.target.clone());
                                    }
                                }
                            });

                        if let Some(target) = target_to_select {
                            if let Some(part) = b.parts.iter().find(|p| p.name == target.component_name) {
                                let part_id = part.id;
                                if let Some(ref pin_name) = target.pin_name {
                                    let pin_opt = part.pin_indices.iter().find_map(|&pidx| {
                                        b.pins.get(pidx).filter(|pin| &pin.name == pin_name).map(|pin| (pidx, pin))
                                    });
                                    if let Some((pidx, pin)) = pin_opt {
                                        *selected_pin_idx = Some(pidx);
                                        *selected_via_idx = None;
                                        *selected_part_idx = Some(part_id);
                                        *selected_net = if pin.net_name.is_empty() {
                                            None
                                        } else {
                                            Some(pin.net_name.clone())
                                        };
                                        state.stay_on_part = Some(part_id);
                                        state.note_target_is_pin = Some(true);
                                    } else {
                                        select_part_only(part_id, selected_pin_idx, selected_via_idx, selected_part_idx, selected_net);
                                        state.note_target_is_pin = Some(false);
                                    }
                                } else {
                                    select_part_only(part_id, selected_pin_idx, selected_via_idx, selected_part_idx, selected_net);
                                    state.note_target_is_pin = Some(false);
                                }
                                state.focus_part = Some(part_id);
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn show_overlay_panel(
    ui: &mut Ui,
    tokens: &Tokens,
    overlay_manager: &mut OverlayManager,
    alignment_session: &mut AlignmentSession,
    current_side: Side,
    current_rotation_rad: f32,
    current_sx: f32,
    current_sy: f32,
    lang: Language,
    on_load_photo: &mut Option<Side>,
) {
    let side_name = match current_side {
        Side::Top => i18n::tr(lang, "overlay.side_top"),
        Side::Bottom => i18n::tr(lang, "overlay.side_bottom"),
        Side::Both => i18n::tr(lang, "overlay.side_both"),
    };

    ui.heading(RichText::new(format!("{}: {}", i18n::tr(lang, "overlay.title"), side_name)).color(tokens.accent()));
    ui.add_space(4.0);

    let slot = overlay_manager.slot_for_side(current_side);

    if !slot.is_loaded() {
        ui.label(RichText::new(i18n::tr(lang, "overlay.no_photo_loaded")).color(tokens.text_dim()));
        ui.add_space(8.0);
        if ui.button(format!("📷 {}", i18n::tr(lang, "overlay.load_photo"))).clicked() {
            *on_load_photo = Some(current_side);
        }
        return;
    }

    if let Some(path) = &slot.file_path {
        let file_name = path.file_name().and_then(|f| f.to_str()).unwrap_or("photo");
        ui.label(RichText::new(format!("{}: {}", i18n::tr(lang, "overlay.file"), file_name)).color(tokens.text_dim()));
        ui.label(RichText::new(format!("{}x{} px", slot.orig_dimensions.0, slot.orig_dimensions.1)).color(tokens.text_dim()));
    }

    ui.add_space(8.0);

    // Pin Alignment Calibration Section
    if !alignment_session.is_active() {
        if ui.button(format!("🎯 {}", i18n::tr(lang, "overlay.align_pins"))).clicked() {
            let snap = slot.snapshot();
            alignment_session.start(snap, current_side);
        }
    } else {
        ui.group(|ui| {
            let pairs_count = alignment_session.pairs.len();
            ui.horizontal(|ui| {
                ui.heading(
                    RichText::new(format!(
                        "🎯 {} ({}/{})",
                        i18n::tr(lang, "overlay.align_active_title"),
                        pairs_count,
                        MAX_PAIRS
                    ))
                    .color(tokens.accent())
                    .strong(),
                );
            });
            ui.add_space(4.0);

            // Table of pin pairs
            let mut repick_idx = None;
            let mut delete_idx = None;

            ScrollArea::vertical()
                .max_height(140.0)
                .show(ui, |ui| {
                    egui::Grid::new("pin_alignment_table")
                        .striped(true)
                        .spacing([6.0, 4.0])
                        .show(ui, |ui| {
                            ui.label(RichText::new(i18n::tr(lang, "overlay.align_col_num")).strong());
                            ui.label(RichText::new(i18n::tr(lang, "overlay.align_col_pin")).strong());
                            ui.label(RichText::new(i18n::tr(lang, "overlay.align_col_residual")).strong());
                            ui.label("");
                            ui.end_row();

                            for (i, pair) in alignment_session.pairs.iter().enumerate() {
                                ui.label(format!("{}", i + 1));
                                ui.label(format!("{}.{}", pair.part_name, pair.pin_name));

                                if let Some(Ok(ref res)) = alignment_session.live_result {
                                    if let Some(res_val) = res.residuals_mils.get(i) {
                                        let col = if *res_val < 2.0 {
                                            Color32::from_rgb(0x4c, 0xaf, 0x50)
                                        } else if *res_val <= 5.0 {
                                            Color32::from_rgb(0xff, 0xeb, 0x3b)
                                        } else {
                                            Color32::from_rgb(0xf4, 0x43, 0x36)
                                        };
                                        ui.label(RichText::new(format!("{:.1} mil", res_val)).color(col));
                                    } else {
                                        ui.label("-");
                                    }
                                } else {
                                    ui.label(if pair.photo_pos.is_some() { "OK" } else { "..." });
                                }

                                ui.horizontal(|ui| {
                                    if ui.small_button(i18n::tr(lang, "overlay.align_repick")).clicked() {
                                        repick_idx = Some(i);
                                    }
                                    if ui.small_button(RichText::new(i18n::tr(lang, "overlay.align_delete")).color(Color32::from_rgb(0xd0, 0x50, 0x50))).clicked() {
                                        delete_idx = Some(i);
                                    }
                                });
                                ui.end_row();
                            }
                        });
                });

            if let Some(idx) = repick_idx {
                alignment_session.repick_pair(idx);
            }
            if let Some(idx) = delete_idx {
                alignment_session.delete_pair(idx);
            }

            ui.add_space(4.0);

            // RMSE metric badge
            if let Some(Ok(ref res)) = alignment_session.live_result {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(i18n::tr(lang, "overlay.align_rmse")).strong());
                    ui.label(RichText::new(format!("{:.2} mils", res.rmse_mils)).strong().color(tokens.accent()));
                });
            } else if pairs_count < 2 {
                ui.label(RichText::new(i18n::tr(lang, "overlay.align_status_min_points")).color(tokens.text_dim()).small());
            }

            // Add pin pair button (if < 5)
            if pairs_count < MAX_PAIRS {
                if ui.button(format!("➕ {}", i18n::tr(lang, "overlay.align_add_pair"))).clicked() {
                    alignment_session.add_pair();
                }
            }

            // Auto-lock toggle
            ui.checkbox(&mut alignment_session.auto_lock_on_apply, i18n::tr(lang, "overlay.align_auto_lock"));

            ui.add_space(4.0);

            // Action row: Apply | Reset | Cancel
            ui.horizontal(|ui| {
                let can_apply = alignment_session.live_result.as_ref().map(|r| r.is_ok()).unwrap_or(false);
                let apply_btn = Button::new(RichText::new(i18n::tr(lang, "overlay.align_apply")).color(Color32::BLACK))
                    .fill(Color32::from_rgb(0x4c, 0xaf, 0x50));

                if ui.add_enabled(can_apply, apply_btn).clicked() {
                    if let Some(Ok(ref res)) = alignment_session.live_result {
                        slot.apply_alignment_result(
                            res,
                            alignment_session.auto_lock_on_apply,
                            current_rotation_rad,
                            current_sx,
                            current_sy,
                        );
                        alignment_session.cancel(); // Clears session markers and resets to Idle
                    }
                }

                if ui.button(i18n::tr(lang, "overlay.align_reset")).clicked() {
                    if let Some(snap) = alignment_session.snapshot {
                        slot.restore_snapshot(snap);
                        alignment_session.pairs.clear();
                        alignment_session.live_result = None;
                        alignment_session.state = crate::overlay_align::AlignmentState::SelectingCadPin { pair_index: 0 };
                    }
                }

                if ui.button(i18n::tr(lang, "overlay.align_cancel")).clicked() {
                    if let Some(snap) = alignment_session.cancel() {
                        slot.restore_snapshot(snap);
                    }
                }
            });
        });
    }

    ui.add_space(8.0);
    ui.horizontal(|ui| {
        let lock_icon = if slot.locked { "🔒" } else { "🔓" };
        let lock_label = format!("{} {}", lock_icon, if slot.locked { i18n::tr(lang, "overlay.locked") } else { i18n::tr(lang, "overlay.unlocked") });
        if ui.selectable_label(slot.locked, lock_label).clicked() {
            slot.toggle_lock(current_rotation_rad, current_sx, current_sy);
        }

        ui.checkbox(&mut slot.visible, i18n::tr(lang, "overlay.visible"));
    });

    ui.add_space(8.0);
    ui.separator();
    ui.add_space(4.0);

    // Opacity
    ui.horizontal(|ui| {
        ui.label(i18n::tr(lang, "overlay.opacity"));
        ui.add(Slider::new(&mut slot.opacity, 0.0..=1.0).show_value(true).custom_formatter(|n, _| format!("{:.0}%", n * 100.0)));
    });

    ui.add_space(6.0);

    // Position X / Y
    ui.label(RichText::new(i18n::tr(lang, "overlay.position")).strong());
    ui.horizontal(|ui| {
        ui.label("X (mil):");
        ui.add_enabled(!slot.locked, DragValue::new(&mut slot.center.x).speed(1.0));
        ui.label("Y (mil):");
        ui.add_enabled(!slot.locked, DragValue::new(&mut slot.center.y).speed(1.0));
    });

    ui.add_space(6.0);

    // Size / Scaling
    ui.label(RichText::new(i18n::tr(lang, "overlay.size")).strong());

    // Zoom slider (% scaling)
    ui.horizontal(|ui| {
        ui.label(format!("{}:", i18n::tr(lang, "overlay.zoom")));
        let mut zoom_pct = slot.zoom * 100.0;
        if ui
            .add_enabled(
                !slot.locked,
                Slider::new(&mut zoom_pct, 10.0..=500.0)
                    .suffix("%")
                    .logarithmic(true)
                    .show_value(true),
            )
            .changed()
        {
            slot.set_zoom(zoom_pct / 100.0);
        }
        if ui.add_enabled(!slot.locked, Button::new("100%")).clicked() {
            slot.set_zoom(1.0);
        }
    });

    ui.horizontal(|ui| {
        let aspect = if slot.orig_dimensions.1 > 0 {
            slot.orig_dimensions.0 as f32 / slot.orig_dimensions.1 as f32
        } else {
            1.0
        };

        ui.label("W:");
        let mut w = slot.size.x;
        if ui.add_enabled(!slot.locked, DragValue::new(&mut w).speed(2.0).range(10.0..=1_000_000.0)).changed() {
            slot.size.x = w;
            if slot.aspect_locked {
                slot.size.y = w / aspect.max(0.001);
            }
            if slot.base_size.x > 0.0 {
                slot.zoom = slot.size.x / slot.base_size.x;
            }
        }

        ui.label("H:");
        let mut h = slot.size.y;
        if ui.add_enabled(!slot.locked, DragValue::new(&mut h).speed(2.0).range(10.0..=1_000_000.0)).changed() {
            slot.size.y = h;
            if slot.aspect_locked {
                slot.size.x = h * aspect;
            }
            if slot.base_size.y > 0.0 {
                slot.zoom = slot.size.y / slot.base_size.y;
            }
        }
    });

    ui.checkbox(&mut slot.aspect_locked, i18n::tr(lang, "overlay.aspect_locked"));

    ui.add_space(6.0);

    // Mirror horizontal & vertical
    ui.label(RichText::new(i18n::tr(lang, "overlay.mirror_title")).strong());
    ui.horizontal(|ui| {
        let mx_label = format!("{} [{}]", i18n::tr(lang, "overlay.mirror_x"), if slot.mirror_x { "ON" } else { "OFF" });
        if ui.add_enabled(!slot.locked, Button::new(mx_label)).clicked() {
            slot.mirror_x = !slot.mirror_x;
        }
        let my_label = format!("{} [{}]", i18n::tr(lang, "overlay.mirror_y"), if slot.mirror_y { "ON" } else { "OFF" });
        if ui.add_enabled(!slot.locked, Button::new(my_label)).clicked() {
            slot.mirror_y = !slot.mirror_y;
        }
    });

    ui.add_space(6.0);

    // Fine rotation
    ui.label(RichText::new(i18n::tr(lang, "overlay.fine_rotation")).strong());
    ui.horizontal(|ui| {
        ui.add_enabled(
            !slot.locked,
            Slider::new(&mut slot.fine_rotation_deg, -180.0..=180.0)
                .suffix("°")
                .show_value(true),
        );
        if ui.add_enabled(!slot.locked, Button::new(i18n::tr(lang, "overlay.reset_rot"))).clicked() {
            slot.fine_rotation_deg = 0.0;
        }
    });

    ui.add_space(10.0);
    ui.separator();
    ui.add_space(6.0);

    ui.horizontal(|ui| {
        if ui.button(format!("🔄 {}", i18n::tr(lang, "overlay.replace"))).clicked() {
            *on_load_photo = Some(current_side);
        }

        if ui.button(RichText::new(format!("🗑 {}", i18n::tr(lang, "overlay.remove"))).color(Color32::from_rgb(0xd0, 0x50, 0x50))).clicked() {
            slot.clear();
        }
    });

    ui.add_space(8.0);
    ui.label(RichText::new(i18n::tr(lang, "overlay.hint_drag")).color(tokens.text_dim()).small());
}

pub fn export_net_details_tsv(b: &Board, net_name: &str) -> String {
    let mut out = String::new();
    out.push_str(&format!("Net:\t{}\n", net_name));
    if let Some(net) = b.get_net(net_name) {
        out.push_str(&format!("Pins:\t{}\tVias:\t{}\n\n", net.pin_indices.len(), net.via_indices.len()));
        out.push_str("Pins on Net:\n");
        out.push_str("Part\tPin\tSide\tX (mil)\tY (mil)\n");
        for &pin_idx in &net.pin_indices {
            if let Some(pin) = b.pins.get(pin_idx) {
                let part_name = b.parts.get(pin.part_id).map(|p| p.name.as_str()).unwrap_or("?");
                let side_str = match pin.side {
                    Side::Top => "Top",
                    Side::Bottom => "Bottom",
                    Side::Both => "Both",
                };
                out.push_str(&format!("{}\t{}\t{}\t{:.2}\t{:.2}\n", part_name, pin.name, side_str, pin.pos.x, pin.pos.y));
            }
        }

        if !net.via_indices.is_empty() {
            out.push_str("\nVias on Net:\n");
            out.push_str("Via ID\tSide\tX (mil)\tY (mil)\n");
            for &via_idx in &net.via_indices {
                if let Some(via) = b.vias.get(via_idx) {
                    let side_str = match via.side {
                        Side::Top => "Top",
                        Side::Bottom => "Bottom",
                        Side::Both => "Both",
                    };
                    out.push_str(&format!("{}\t{}\t{:.2}\t{:.2}\n", via.id, side_str, via.pos.x, via.pos.y));
                }
            }
        }
    }
    out
}

/// Reference (OpenBoardData / board file) measurements of a pin. Several can coexist, e.g. a
/// diode drop and a resistance on the same net.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct PinMetadata<'a> {
    /// Diode-mode reading: the pin's own, falling back to its net's.
    pub diode: Option<&'a str>,
    /// Resistance of the pin's net.
    pub resistance: Option<&'a str>,
    /// Expected voltage of the pin's net.
    pub voltage: Option<&'a str>,
}

impl<'a> PinMetadata<'a> {
    pub fn is_empty(&self) -> bool {
        self.diode.is_none() && self.resistance.is_none() && self.voltage.is_none()
    }

    /// `(i18n label key, value)` for every present measurement, in display order.
    pub fn entries(&self) -> impl Iterator<Item = (&'static str, &'a str)> {
        [("side_panel.diode", self.diode), ("side_panel.resistance", self.resistance), ("side_panel.voltage", self.voltage)]
            .into_iter()
            .filter_map(|(key, value)| value.map(|v| (key, v)))
    }

    /// Short on-canvas form such as `D 0.433 · R 120 · V 1.8`; `None` when empty.
    pub fn compact(&self) -> Option<String> {
        let parts: Vec<String> = [("D", self.diode), ("R", self.resistance), ("V", self.voltage)]
            .into_iter()
            .filter_map(|(tag, value)| value.map(|v| format!("{tag} {v}")))
            .collect();
        (!parts.is_empty()).then(|| parts.join(" · "))
    }
}

/// Repair metadata for a pin (see [`PinMetadata`]).
pub(crate) fn pin_metadata<'a>(b: &'a Board, part_name: &str, pin: &bvc_core::Pin) -> PinMetadata<'a> {
    let net = (!pin.net_name.is_empty()).then_some(pin.net_name.as_str());
    PinMetadata {
        diode: b.metadata.pin_reading(part_name, &pin.name).or_else(|| net.and_then(|n| b.metadata.net_reading(n))),
        resistance: net.and_then(|n| b.metadata.net_resistance(n)),
        voltage: net.and_then(|n| b.metadata.net_voltage(n)),
    }
}

/// Pin-row suffix such as ` · Diode drop: 318 · Voltage: 3.3V`; empty when the pin has no metadata.
fn pin_metadata_suffix(b: &Board, lang: Language, part_name: &str, pin: &bvc_core::Pin) -> String {
    pin_metadata(b, part_name, pin)
        .entries()
        .map(|(key, value)| format!(" · {}: {value}", i18n::tr(lang, key)))
        .collect()
}

/// Suffix for technician measurements on a pin (e.g. ` · C: 100nF · D: 0.450V · R: 10k · V: 3.3V [PASS +2.2%] 📝`). Empty if none.
fn pin_technician_measurements_suffix(
    notes_store: &bvc_core::BoardNotesStore,
    part_name: &str,
    pin_name: &str,
    ref_meta: Option<&PinMetadata<'_>>,
    tolerance_pct: f32,
) -> String {
    let Some(note) = notes_store.find_for_pin(part_name, pin_name) else {
        return String::new();
    };
    let mut parts = Vec::new();
    let mut comp_badges = Vec::new();

    if let Some(d) = note.measurements.diode_drop.as_deref() {
        parts.push(format!("D: {d}"));
        if let Some(ref_d) = ref_meta.and_then(|m| m.diode) {
            if let Some(comp) = bvc_core::compare_measurement(d, ref_d, tolerance_pct) {
                comp_badges.push(format!("D: {}", comp.badge_text()));
            }
        }
    }
    if let Some(r) = note.measurements.resistance.as_deref() {
        parts.push(format!("R: {r}"));
        if let Some(ref_r) = ref_meta.and_then(|m| m.resistance) {
            if let Some(comp) = bvc_core::compare_measurement(r, ref_r, tolerance_pct) {
                comp_badges.push(format!("R: {}", comp.badge_text()));
            }
        }
    }
    if let Some(v) = note.measurements.voltage.as_deref() {
        parts.push(format!("V: {v}"));
        if let Some(ref_v) = ref_meta.and_then(|m| m.voltage) {
            if let Some(comp) = bvc_core::compare_measurement(v, ref_v, tolerance_pct) {
                comp_badges.push(format!("V: {}", comp.badge_text()));
            }
        }
    }

    let badge_str = if comp_badges.is_empty() {
        String::new()
    } else {
        format!(" [{}]", comp_badges.join(", "))
    };

    if parts.is_empty() {
        if !note.text.trim().is_empty() {
            " 📝".to_string()
        } else {
            String::new()
        }
    } else {
        let note_icon = if !note.text.trim().is_empty() { " 📝" } else { "" };
        format!(" · {}{}{}", parts.join(" · "), badge_str, note_icon)
    }
}

pub fn export_part_details_tsv(b: &Board, part: &bvc_core::Part) -> String {
    let mut out = String::new();
    let side_str = match part.side {
        Side::Top => "Top",
        Side::Bottom => "Bottom",
        Side::Both => "Both",
    };
    out.push_str(&format!("Part:\t{}\nSide:\t{}\n", part.name, side_str));
    if !part.mfg_code.is_empty() {
        out.push_str(&format!("Package:\t{}\n", part.mfg_code));
    }
    if let Some(value) = b.metadata.part_value(&part.name) {
        out.push_str(&format!("Value:\t{value}\n"));
    }
    out.push_str(&format!("Pins:\t{}\n\n", part.pin_indices.len()));
    out.push_str("Pins:\n");
    out.push_str("Pin\tNet\tSide\tX (mil)\tY (mil)\tDiode\tResistance\tVoltage\n");
    for &pin_idx in &part.pin_indices {
        if let Some(pin) = b.pins.get(pin_idx) {
            let net = if pin.net_name.is_empty() { "UNCONNECTED" } else { &pin.net_name };
            let pin_side = match pin.side {
                Side::Top => "Top",
                Side::Bottom => "Bottom",
                Side::Both => "Both",
            };
            let meta = pin_metadata(b, &part.name, pin);
            out.push_str(&format!(
                "{}\t{}\t{}\t{:.2}\t{:.2}\t{}\t{}\t{}\n",
                pin.name,
                net,
                pin_side,
                pin.pos.x,
                pin.pos.y,
                meta.diode.unwrap_or(""),
                meta.resistance.unwrap_or(""),
                meta.voltage.unwrap_or("")
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use bvc_core::{Part, PartType, Pin, Point};

    fn search_board() -> Board {
        let mut b = Board::new();
        for name in ["U1", "R10", "C3", "R2"] {
            b.parts.push(Part { name: name.into(), ..Default::default() });
        }
        for (i, net) in ["GND", "VCC", "PCIE_RX0"].into_iter().enumerate() {
            b.pins.push(Pin { id: i, part_id: 0, net_name: net.into(), ..Default::default() });
        }
        b.rebuild_indices();
        b
    }

    #[test]
    fn search_filters_parts_and_nets_case_insensitively() {
        let b = search_board();
        assert_eq!(filter_part_indices(&b, "", None), vec![0, 1, 2, 3]);
        assert_eq!(filter_part_indices(&b, "R", None), vec![1, 3]);
        assert_eq!(filter_part_indices(&b, "", Some("R")), vec![1, 3]);
        assert_eq!(filter_part_indices(&b, "10", Some("R")), vec![1]);
        assert_eq!(filter_part_indices(&b, "R*0", None), vec![1]);
        assert_eq!(filter_part_indices(&b, "*2", None), vec![3]);
        assert_eq!(filter_part_indices(&b, "R?", None), vec![3]);
        assert_eq!(filter_net_names(&b, ""), vec!["GND", "PCIE_RX0", "VCC"]);
        assert_eq!(filter_net_names(&b, "C"), vec!["PCIE_RX0", "VCC"]);
        assert_eq!(filter_net_names(&b, "PCIE*"), vec!["PCIE_RX0"]);
        assert_eq!(filter_net_names(&b, "*RX0"), vec!["PCIE_RX0"]);
        assert_eq!(filter_net_names(&b, "V?C"), vec!["VCC"]);
    }

    /// The match lists are recomputed only when the filter text, prefix or the board changes,
    /// not on every frame.
    #[test]
    fn search_cache_recomputes_only_on_change() {
        let b = search_board();
        let mut cache = SearchCache::default();
        assert_eq!(cache.parts(&b, "r", None), &[1, 3]);
        assert_eq!(cache.nets(&b, ""), &["GND", "PCIE_RX0", "VCC"]);
        assert_eq!(cache.recomputes, 2);
        for _ in 0..10 {
            cache.parts(&b, " r ", None);
            cache.nets(&b, "");
        }
        assert_eq!(cache.recomputes, 2, "idle frames reuse the cached matches");
        assert_eq!(cache.parts(&b, "r", Some("R")), &[1, 3]);
        assert_eq!(cache.recomputes, 3);
        assert_eq!(cache.parts(&b, "u", None), &[0]);
        assert_eq!(cache.recomputes, 4);
        cache.invalidate();
        cache.nets(&b, "");
        assert_eq!(cache.recomputes, 5);
    }

    #[test]
    fn test_auto_view_empty_selection_shows_search() {
        assert_eq!(auto_view(false, false, false, false, false), Tab::Search);
    }

    #[test]
    fn test_auto_view_part_only_shows_part() {
        assert_eq!(auto_view(true, false, false, false, false), Tab::Part);
    }

    #[test]
    fn test_auto_view_pin_via_or_net_shows_net() {
        assert_eq!(auto_view(true, true, false, true, false), Tab::Net);
        assert_eq!(auto_view(false, false, true, true, false), Tab::Net);
        assert_eq!(auto_view(false, false, false, true, false), Tab::Net);
        assert_eq!(auto_view(false, false, true, false, false), Tab::Net);
    }

    #[test]
    fn test_auto_view_unconnected_pin_shows_its_part() {
        // A pin without a net has no net details to show; its part is shown instead.
        assert_eq!(auto_view(true, true, false, false, false), Tab::Part);
    }

    #[test]
    fn test_auto_view_stays_on_part_while_browsing_its_pins() {
        // A pin picked from the part details keeps the part details on screen.
        assert_eq!(auto_view(true, true, false, true, true), Tab::Part);
        assert_eq!(auto_view(false, false, false, true, true), Tab::Net);
    }

    #[test]
    fn test_export_net_details_tsv() {
        let mut board = Board::default();
        board.parts.push(Part {
            id: 0,
            name: "U1".to_string(),
            mfg_code: String::new(),
            side: Side::Top,
            part_type: PartType::Smd,
            p1: Point::ZERO,
            p2: Point::ZERO,
            bounding_box: None,
            pin_indices: vec![0],
            ..Default::default()
        });
        board.pins.push(Pin {
            id: 0,
            name: "1".to_string(),
            part_id: 0,
            net_name: "VCC".to_string(),
            pos: Point::new(10.5, 20.25),
            radius: 15.0,
            side: Side::Top,
            ..Default::default()
        });
        board.rebuild_indices();

        let tsv = export_net_details_tsv(&board, "VCC");
        assert!(tsv.contains("Net:\tVCC"));
        assert!(tsv.contains("U1\t1\tTop\t10.50\t20.25"));
    }

    #[test]
    fn test_export_part_details_tsv() {
        let mut board = Board::default();
        let part = Part {
            id: 0,
            name: "R1".to_string(),
            mfg_code: String::new(),
            side: Side::Bottom,
            part_type: PartType::Smd,
            p1: Point::ZERO,
            p2: Point::ZERO,
            bounding_box: None,
            pin_indices: vec![0],
            ..Default::default()
        };
        board.parts.push(part.clone());
        board.pins.push(Pin {
            id: 0,
            name: "1".to_string(),
            part_id: 0,
            net_name: "GND".to_string(),
            pos: Point::new(5.0, 5.0),
            radius: 10.0,
            side: Side::Bottom,
            ..Default::default()
        });
        board.rebuild_indices();

        let tsv = export_part_details_tsv(&board, &part);
        assert!(tsv.contains("Part:\tR1"));
        assert!(tsv.contains("Side:\tBottom"));
        assert!(tsv.contains("1\tGND\tBottom\t5.00\t5.00"));
    }

    #[test]
    fn test_export_part_details_tsv_includes_repair_metadata() {
        let mut board = board_with_part(Side::Top, None);
        board.metadata.set_part_value("U7", "10k");
        board.metadata.set_pin_reading("U7", "1", "0.512");
        board.metadata.set_net_voltage("VCC", "3.3V");
        let part = board.parts[0].clone();

        let tsv = export_part_details_tsv(&board, &part);
        assert!(tsv.contains("Value:\t10k\n"));
        assert!(tsv.contains("Pin\tNet\tSide\tX (mil)\tY (mil)\tDiode\tResistance\tVoltage\n"));
        assert!(tsv.contains("1\tVCC\tTop\t3.00\t4.00\t0.512\t\t3.3V\n"));
    }

    #[test]
    fn test_pin_reading_falls_back_to_net_reading() {
        let mut board = board_with_part(Side::Top, None);
        board.metadata.set_net_reading("VCC", "OL");
        let meta = pin_metadata(&board, "U7", &board.pins[0]);
        assert_eq!(meta.diode, Some("OL"));
        assert_eq!(meta.voltage, None);
        let suffix = pin_metadata_suffix(&board, Language::default(), "U7", &board.pins[0]);
        assert!(suffix.contains("OL"));
    }

    #[test]
    fn pin_metadata_shows_every_measurement_of_the_pin() {
        let mut board = board_with_part(Side::Top, None);
        board.metadata.set_net_reading("VCC", "0.433");
        board.metadata.set_net_resistance("VCC", "120");
        board.metadata.set_net_voltage("VCC", "1.8");
        let meta = pin_metadata(&board, "U7", &board.pins[0]);
        assert_eq!(meta.compact().as_deref(), Some("D 0.433 · R 120 · V 1.8"));
        let suffix = pin_metadata_suffix(&board, Language::English, "U7", &board.pins[0]);
        assert_eq!(suffix, " · Diode drop: 0.433 · Resistance: 120 · Voltage: 1.8");
        // Resistance alone is still shown.
        let mut only_r = board_with_part(Side::Top, None);
        only_r.metadata.set_net_resistance("VCC", "1.2M");
        assert_eq!(pin_metadata(&only_r, "U7", &only_r.pins[0]).compact().as_deref(), Some("R 1.2M"));
        assert!(PinMetadata::default().compact().is_none());
    }

    #[test]
    fn test_pin_technician_measurements_suffix() {
        let mut notes_store = bvc_core::BoardNotesStore::default();
        // No notes yet
        assert_eq!(pin_technician_measurements_suffix(&notes_store, "U7", "1", None, 10.0), "");

        // With measurements but no reference metadata
        notes_store.upsert(
            bvc_core::NoteTarget::pin("U7", "1"),
            "Tested OK".to_string(),
            bvc_core::TechnicalMeasurements {
                voltage: Some("3.3V".to_string()),
                resistance: Some("10k".to_string()),
                diode_drop: Some("0.450V".to_string()),
                capacitance: None,
                other: None,
            },
        );
        let suffix = pin_technician_measurements_suffix(&notes_store, "U7", "1", None, 10.0);
        assert!(!suffix.contains("C:"));
        assert!(suffix.contains("D: 0.450V"));
        assert!(suffix.contains("R: 10k"));
        assert!(suffix.contains("V: 3.3V"));
        assert!(suffix.contains("📝"));
        assert!(!suffix.contains("PASS"));

        // With reference metadata within tolerance (10%)
        let ref_meta = PinMetadata {
            diode: Some("0.460V"),
            resistance: Some("9.8k"),
            voltage: Some("3.3V"),
        };
        let suffix_with_ref = pin_technician_measurements_suffix(&notes_store, "U7", "1", Some(&ref_meta), 10.0);
        assert!(suffix_with_ref.contains("PASS"));

        // With reference metadata out of tolerance
        let ref_meta_fail = PinMetadata {
            diode: Some("0.300V"), // > 10% diff
            resistance: None,
            voltage: None,
        };
        let suffix_fail = pin_technician_measurements_suffix(&notes_store, "U7", "1", Some(&ref_meta_fail), 10.0);
        assert!(suffix_fail.contains("FAIL"));
    }

    fn board_with_part(side: Side, bbox: Option<bvc_core::Rect>) -> Board {
        let mut board = Board::default();
        board.parts.push(Part {
            id: 0,
            name: "U7".to_string(),
            mfg_code: String::new(),
            side,
            part_type: PartType::Smd,
            p1: Point::ZERO,
            p2: Point::ZERO,
            bounding_box: bbox,
            pin_indices: vec![0],
            ..Default::default()
        });
        board.pins.push(Pin {
            id: 0,
            name: "1".to_string(),
            part_id: 0,
            net_name: "VCC".to_string(),
            pos: Point::new(3.0, 4.0),
            radius: 1.0,
            side,
            ..Default::default()
        });
        board.rebuild_indices();
        board
    }

    #[test]
    fn test_select_part_only_clears_pin_via_and_net() {
        let mut pin = Some(5);
        let mut via = Some(2);
        let mut part = Some(9);
        let mut net = Some("GND".to_string());
        select_part_only(3, &mut pin, &mut via, &mut part, &mut net);
        assert_eq!(part, Some(3));
        assert_eq!(pin, None);
        assert_eq!(via, None);
        assert_eq!(net, None);
    }

    #[test]
    fn test_related_nets_integrated_with_board() {
        let mut board = Board::new();
        board.parts.push(Part { id: 0, name: "R1".into(), ..Default::default() });
        board.pins.push(Pin { id: 0, part_id: 0, name: "1".into(), net_name: "NET_A".into(), ..Default::default() });
        board.pins.push(Pin { id: 1, part_id: 0, name: "2".into(), net_name: "NET_B".into(), ..Default::default() });
        board.metadata.set_part_value("R1", "0R");
        board.rebuild_indices();

        let related = board.related_nets("NET_A");
        assert_eq!(related.len(), 1);
        assert_eq!(related[0].net_name, "NET_B");
        assert_eq!(related[0].component_name, "R1");
        assert_eq!(related[0].component_value.as_deref(), Some("0R"));
    }

    #[test]
    fn test_part_focus_target_uses_bbox_center_and_keeps_visible_side() {
        let bbox = bvc_core::Rect { min_x: 10.0, min_y: 20.0, max_x: 30.0, max_y: 60.0 };
        let board = board_with_part(Side::Top, Some(bbox));
        let (center, side) = part_focus_target(&board, 0, Side::Top).unwrap();
        assert_eq!(center, Point::new(20.0, 40.0));
        assert_eq!(side, Side::Top);
        // Viewing both sides already shows the part: keep the view side.
        assert_eq!(part_focus_target(&board, 0, Side::Both).unwrap().1, Side::Both);
    }

    #[test]
    fn test_part_focus_target_flips_to_part_side() {
        let board = board_with_part(Side::Bottom, None);
        let (center, side) = part_focus_target(&board, 0, Side::Top).unwrap();
        // No bounding box: falls back to the first pin position.
        assert_eq!(center, Point::new(3.0, 4.0));
        assert_eq!(side, Side::Bottom);
        assert!(part_focus_target(&board, 42, Side::Top).is_none());
    }
}



