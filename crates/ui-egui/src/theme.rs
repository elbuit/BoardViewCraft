//! Design tokens and theme styling for BoardViewCraft.
//! Separated into Application UI theme (Light, Dark) and PCB Board theme (Light, Dark, Warm, Blue Carrot).

use egui::Color32;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum AppTheme {
    Light,
    #[default]
    Dark,
}

impl AppTheme {
    pub const ALL: [AppTheme; 2] = [AppTheme::Light, AppTheme::Dark];

    pub fn display_name(&self) -> &'static str {
        match self {
            AppTheme::Light => "Light",
            AppTheme::Dark => "Dark",
        }
    }

    pub fn tokens(&self) -> AppTokens {
        match self {
            AppTheme::Light => AppTokens::LIGHT,
            AppTheme::Dark => AppTokens::DARK,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum PcbTheme {
    Light,
    #[serde(alias = "Forest", alias = "Solarized", alias = "Monokai", alias = "Synthwave")]
    Dark,
    Warm,
    #[default]
    #[serde(alias = "SweetBlue", alias = "SweetCold")]
    BlueCarrot,
    Cyberpunk,
    #[serde(alias = "RealisticGreen", alias = "ClassicGreen", alias = "Green", alias = "RealGreen")]
    Olive,
    #[serde(alias = "CadcraftDark", alias = "Cadcraft")]
    Custom,
}

impl PcbTheme {
    pub const ALL: [PcbTheme; 7] = [
        PcbTheme::Dark,
        PcbTheme::Light,
        PcbTheme::Warm,
        PcbTheme::BlueCarrot,
        PcbTheme::Cyberpunk,
        PcbTheme::Olive,
        PcbTheme::Custom,
    ];

    pub const BUILTIN: [PcbTheme; 6] = [
        PcbTheme::BlueCarrot,
        PcbTheme::Olive,
        PcbTheme::Dark,
        PcbTheme::Light,
        PcbTheme::Warm,
        PcbTheme::Cyberpunk,
    ];

    pub fn display_name(&self) -> &'static str {
        match self {
            PcbTheme::Dark => "Dark",
            PcbTheme::Light => "Light",
            PcbTheme::Warm => "Warm",
            PcbTheme::BlueCarrot => "Blue Carrot",
            PcbTheme::Cyberpunk => "Cyberpunk",
            PcbTheme::Olive => "Olive",
            PcbTheme::Custom => "Custom...",
        }
    }

    pub fn tokens(&self) -> PcbTokens {
        match self {
            PcbTheme::Dark => PcbTokens::DARK,
            PcbTheme::Light => PcbTokens::LIGHT,
            PcbTheme::Warm => PcbTokens::WARM,
            PcbTheme::BlueCarrot => PcbTokens::BLUE_CARROT,
            PcbTheme::Cyberpunk => PcbTokens::CYBERPUNK,
            PcbTheme::Olive => PcbTokens::OLIVE,
            PcbTheme::Custom => PcbTokens::DARK,
        }
    }
}


#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct AppTokens {
    pub chrome: Color32,
    pub chrome_dark: Color32,
    pub panel: Color32,
    pub panel_header: Color32,
    pub tab_active: Color32,
    pub control: Color32,
    pub control_hover: Color32,
    pub border: Color32,
    pub text: Color32,
    pub text_dim: Color32,
    pub text_faint: Color32,
    pub accent: Color32,
    pub selection: Color32,
    pub hover: Color32,
    pub status_bar_bg: Color32,
    pub status_bar_text: Color32,
}

impl AppTokens {
    pub const DARK: AppTokens = AppTokens {
        chrome: Color32::from_rgb(0x3b, 0x44, 0x53),
        chrome_dark: Color32::from_rgb(0x31, 0x38, 0x44),
        panel: Color32::from_rgb(0x28, 0x2e, 0x38),
        panel_header: Color32::from_rgb(0x22, 0x27, 0x30),
        tab_active: Color32::from_rgb(0x4e, 0x5a, 0x6e),
        control: Color32::from_rgb(0x3d, 0x46, 0x56),
        control_hover: Color32::from_rgb(0x4c, 0x58, 0x6c),
        border: Color32::from_rgb(0x1c, 0x21, 0x28),
        text: Color32::from_rgb(0xdd, 0xe2, 0xe8),
        text_dim: Color32::from_rgb(0x9a, 0xa3, 0xb0),
        text_faint: Color32::from_rgb(0x6c, 0x75, 0x82),
        accent: Color32::from_rgb(0x3d, 0x8b, 0xfd),
        selection: Color32::from_rgb(0xff, 0xc8, 0x32),
        hover: Color32::from_rgb(0x6b, 0xad, 0xff),
        status_bar_bg: Color32::from_rgb(0x18, 0x1c, 0x22),
        status_bar_text: Color32::from_rgb(0xaa, 0xb2, 0xbd),
    };

    pub const LIGHT: AppTokens = AppTokens {
        chrome: Color32::from_rgb(0xe5, 0xe9, 0xf0),
        chrome_dark: Color32::from_rgb(0xd8, 0xde, 0xe9),
        panel: Color32::from_rgb(0xf2, 0xf4, 0xf8),
        panel_header: Color32::from_rgb(0xe8, 0xec, 0xf2),
        tab_active: Color32::from_rgb(0xd0, 0xd7, 0xe5),
        control: Color32::from_rgb(0xd8, 0xdf, 0xeb),
        control_hover: Color32::from_rgb(0xc8, 0xd2, 0xe2),
        border: Color32::from_rgb(0xc4, 0xcc, 0xd8),
        text: Color32::from_rgb(0x24, 0x29, 0x2f),
        text_dim: Color32::from_rgb(0x57, 0x60, 0x6a),
        text_faint: Color32::from_rgb(0x8c, 0x95, 0x9f),
        accent: Color32::from_rgb(0x09, 0x69, 0xda),
        selection: Color32::from_rgb(0xbf, 0x87, 0x00),
        hover: Color32::from_rgb(0x21, 0x8b, 0xff),
        status_bar_bg: Color32::from_rgb(0xe1, 0xe5, 0xee),
        status_bar_text: Color32::from_rgb(0x42, 0x4a, 0x53),
    };

    pub fn egui_visuals(&self, is_light: bool) -> egui::Visuals {
        let mut visuals = if is_light {
            egui::Visuals::light()
        } else {
            egui::Visuals::dark()
        };
        visuals.panel_fill = self.panel;
        visuals.window_fill = self.panel;
        visuals.widgets.noninteractive.bg_fill = self.panel;
        visuals.widgets.noninteractive.fg_stroke.color = self.text;
        visuals.widgets.inactive.bg_fill = self.control;
        visuals.widgets.inactive.fg_stroke.color = self.text;
        visuals.widgets.hovered.bg_fill = self.control_hover;
        visuals.widgets.hovered.fg_stroke.color = self.text;
        visuals.widgets.active.bg_fill = self.tab_active;
        visuals.widgets.active.fg_stroke.color = self.text;
        visuals
    }
}

/// Geometric pattern rendered on the board substrate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum BoardHatchingPattern {
    Horizontal,
    // `Dots` and `Weave` briefly existed during development and were dropped; they map to no pattern.
    #[serde(alias = "Dots", alias = "Weave")]
    #[default]
    None,
    Diagonal,
    CrossHatch,
    Grid,
}

impl BoardHatchingPattern {
    pub const ALL: [BoardHatchingPattern; 5] = [
        BoardHatchingPattern::Horizontal,
        BoardHatchingPattern::Diagonal,
        BoardHatchingPattern::CrossHatch,
        BoardHatchingPattern::Grid,
        BoardHatchingPattern::None,
    ];

    pub fn display_name(&self, lang: crate::i18n::Language) -> &'static str {
        match self {
            BoardHatchingPattern::None => crate::i18n::tr(lang, "prefs.hatching_none"),
            BoardHatchingPattern::Horizontal => crate::i18n::tr(lang, "prefs.hatching_horizontal"),
            BoardHatchingPattern::Diagonal => crate::i18n::tr(lang, "prefs.hatching_diagonal"),
            BoardHatchingPattern::CrossHatch => crate::i18n::tr(lang, "prefs.hatching_crosshatch"),
            BoardHatchingPattern::Grid => crate::i18n::tr(lang, "prefs.hatching_grid"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct PcbTokens {
    pub canvas: Color32,
    pub grid_minor: Color32,
    pub grid_major: Color32,
    pub axis_x: Color32,
    pub axis_y: Color32,
    pub text: Color32,
    pub selection: Color32,
    pub hover: Color32,

    // Board elements
    pub board_outline: Color32,
    pub board_fill: Color32,
    /// Subtle hatching lines across the substrate (FlexBV style).
    #[serde(default = "PcbTokens::default_board_hatching")]
    pub board_hatching: Color32,
    /// Substrate hatching pattern (Horizontal, Diagonal, CrossHatch/Diamonds, None).
    #[serde(default)]
    pub board_hatching_pattern: BoardHatchingPattern,
    /// Fill of part bodies.
    pub part_body: Color32,
    /// Stroke of part bodies (missing in older saved custom themes, hence the default).
    #[serde(default = "PcbTokens::default_part_body_line")]
    pub part_body_line: Color32,
    pub part_text: Color32,
    /// Fill of ordinary pads.
    pub pin_default: Color32,
    /// Fill of pads with OpenBoardData measurements.
    #[serde(default = "PcbTokens::default_pin_obdata")]
    pub pin_obdata: Color32,
    /// Fill of pads on ground nets; `None` derives a slightly darker shade of `pin_default`.
    #[serde(default)]
    pub pin_ground: Option<Color32>,
    pub pin_unconnected: Color32,
    pub pin_highlight_cur_side: Color32,
    pub pin_highlight_opp_side: Color32,
    pub via_cur_side: Color32,
    pub via_opp_side: Color32,
    pub via_highlight: Color32,
    pub net_web: Color32,

    /// Optional specific body fill for resistors (e.g. SMD black).
    #[serde(default)]
    pub part_resistor: Option<Color32>,
    /// Optional specific body fill for capacitors (e.g. SMD brown/tan).
    #[serde(default)]
    pub part_capacitor: Option<Color32>,
    /// Optional specific body fill for integrated circuits (e.g. IC matte black).
    #[serde(default)]
    pub part_ic: Option<Color32>,
}

/// Body and pad colours of the dark/light themes come from TRACE Boardviewer's board palette.
/// Portions adapted from TRACE Boardviewer (MIT), Copyright (c) 2026 TRACE Boardviewer contributors
/// (`src/components/board-palette.ts`).
impl PcbTokens {
    /// Subtle horizontal hatching lines across the substrate (FlexBV style).
    pub fn default_board_hatching() -> Color32 {
        Color32::from_rgba_premultiplied(0x35, 0x40, 0x50, 0x50)
    }

    /// Default pad color for pins with OpenBoardData values.
    pub fn default_pin_obdata() -> Color32 {
        Color32::from_rgb(0x38, 0xd8, 0xd0)
    }

    /// Pad color of ground-net pins: the theme's own, or `pin_default` dimmed to ~72 %.
    pub const fn pin_ground_color(&self) -> Color32 {
        match self.pin_ground {
            Some(c) => c,
            None => {
                let c = self.pin_default;
                Color32::from_rgb(
                    (c.r() as u16 * 184 / 255) as u8,
                    (c.g() as u16 * 184 / 255) as u8,
                    (c.b() as u16 * 184 / 255) as u8,
                )
            }
        }
    }

    /// Body stroke for custom themes saved before the token existed (trace dark `chipLine`).
    pub fn default_part_body_line() -> Color32 {
        Color32::from_rgb(0x96, 0xb3, 0xc7)
    }

    pub const CADCRAFT: PcbTokens = PcbTokens {
        canvas: Color32::from_rgb(0x1a, 0x1e, 0x24),
        grid_minor: Color32::from_rgb(0x22, 0x28, 0x32),
        grid_major: Color32::from_rgb(0x2b, 0x33, 0x40),
        axis_x: Color32::from_rgb(0x70, 0x30, 0x30),
        axis_y: Color32::from_rgb(0x30, 0x60, 0x35),
        text: Color32::from_rgb(0xdd, 0xe2, 0xe8),
        selection: Color32::from_rgb(0xff, 0xc8, 0x32), // Gold/Amber highlight for selected pin
        hover: Color32::from_rgb(0x6b, 0xad, 0xff),

        board_outline: Color32::from_rgb(0xb0, 0xb8, 0xc4),
        board_fill: Color32::from_rgba_premultiplied(0x1e, 0x26, 0x30, 0x80),
        board_hatching: Color32::from_rgba_premultiplied(0x2e, 0x38, 0x44, 0x60),
        board_hatching_pattern: BoardHatchingPattern::None,
        part_body: Color32::from_rgb(0x35, 0x4b, 0x5d), // trace dark chip
        part_body_line: Color32::from_rgb(0x96, 0xb3, 0xc7), // trace dark chipLine
        part_text: Color32::from_rgb(0xc0, 0xc6, 0xd0),
        pin_default: Color32::from_rgb(0xd6, 0xdd, 0xc8), // trace dark pad
        pin_obdata: Color32::from_rgb(0x38, 0xd8, 0xd0),
        pin_ground: None,
        pin_unconnected: Color32::from_rgb(0x70, 0x78, 0x84), // Gray for unconnected pins
        pin_highlight_cur_side: Color32::from_rgb(0x32, 0xdd, 0x66), // Bright vivid emerald green
        pin_highlight_opp_side: Color32::from_rgb(0xff, 0x4f, 0xd8), // Magenta, opposite of the green current side
        via_cur_side: Color32::from_rgb(0xe0, 0xa0, 0x30),
        via_opp_side: Color32::from_rgba_premultiplied(0x38, 0x2a, 0x10, 128),
        via_highlight: Color32::from_rgb(0x32, 0xdd, 0x66),
        net_web: Color32::from_rgba_premultiplied(0x32, 0xdd, 0x66, 0xcc),
        part_resistor: None,
        part_capacitor: None,
        part_ic: None,
    };

    pub const DARK: PcbTokens = PcbTokens {
        canvas: Color32::from_rgb(0x12, 0x14, 0x18),
        grid_minor: Color32::from_rgb(0x1b, 0x1f, 0x24),
        grid_major: Color32::from_rgb(0x24, 0x2b, 0x33),
        axis_x: Color32::from_rgb(0x8a, 0x2a, 0x2a),
        axis_y: Color32::from_rgb(0x2a, 0x7a, 0x35),
        text: Color32::from_rgb(0xf0, 0xf3, 0xf6),
        selection: Color32::from_rgb(0xff, 0xd0, 0x00),
        hover: Color32::from_rgb(0x58, 0xa6, 0xff),

        board_outline: Color32::from_rgb(0xc0, 0xc8, 0xd4),
        board_fill: Color32::from_rgba_premultiplied(0x18, 0x20, 0x28, 0x90),
        board_hatching: Color32::from_rgba_premultiplied(0x28, 0x34, 0x42, 0x60),
        board_hatching_pattern: BoardHatchingPattern::None,
        part_body: Color32::from_rgb(0x35, 0x4b, 0x5d), // trace dark chip
        part_body_line: Color32::from_rgb(0x96, 0xb3, 0xc7), // trace dark chipLine
        part_text: Color32::from_rgb(0xd5, 0xdc, 0xe5),
        pin_default: Color32::from_rgb(0xd6, 0xdd, 0xc8), // trace dark pad
        pin_obdata: Color32::from_rgb(0x38, 0xd8, 0xd0),
        pin_ground: None,
        pin_unconnected: Color32::from_rgb(0x65, 0x70, 0x80),
        pin_highlight_cur_side: Color32::from_rgb(0x2e, 0xe0, 0x60),
        pin_highlight_opp_side: Color32::from_rgb(0xff, 0x4f, 0xd8), // Magenta, opposite of the green current side
        via_cur_side: Color32::from_rgb(0xeb, 0xaa, 0x30),
        via_opp_side: Color32::from_rgba_premultiplied(0x3a, 0x2c, 0x11, 128),
        via_highlight: Color32::from_rgb(0x2e, 0xe0, 0x60),
        net_web: Color32::from_rgba_premultiplied(0x2e, 0xe0, 0x60, 0xd0),
        part_resistor: None,
        part_capacitor: None,
        part_ic: None,
    };

    pub const LIGHT: PcbTokens = PcbTokens {
        canvas: Color32::from_rgb(0xca, 0xc8, 0xc8),
        grid_minor: Color32::from_rgb(0xe8, 0xeb, 0xf0),
        grid_major: Color32::from_rgb(0xd4, 0xd8, 0xe0),
        axis_x: Color32::from_rgb(0xd0, 0x50, 0x50),
        axis_y: Color32::from_rgb(0x40, 0x9a, 0x50),
        text: Color32::from_rgb(0x1f, 0x23, 0x28),
        selection: Color32::from_rgb(0xe3, 0x88, 0x00),
        hover: Color32::from_rgb(0x09, 0x69, 0xda),

        board_outline: Color32::from_rgb(0x35, 0x40, 0x50),
        board_fill: Color32::from_rgb(0xbd, 0xbc, 0xbc),
        board_hatching: Color32::from_rgba_premultiplied(0x5a, 0x64, 0x72, 0xa0),
        board_hatching_pattern: BoardHatchingPattern::None,
        part_body: Color32::from_rgb(0xa5, 0xb7, 0xc2),
        part_body_line: Color32::from_rgb(0x46, 0x4c, 0xa2),
        part_text: Color32::from_rgb(0x24, 0x29, 0x2f),
        pin_default: Color32::from_rgb(0x66, 0x65, 0xd7),
        pin_obdata: Color32::from_rgb(0x00, 0x85, 0x8a),
        pin_ground: Some(Color32::from_rgba_premultiplied(0x4c, 0x4c, 0x7d, 0xc3)),
        pin_unconnected: Color32::from_rgb(0x7a, 0x75, 0x75),
        pin_highlight_cur_side: Color32::from_rgb(0xff, 0xe7, 0x00), // yellow
        pin_highlight_opp_side: Color32::from_rgba_unmultiplied_const(0x50, 0x32, 0xdc, 0xcc), // blue-violet
        via_cur_side: Color32::from_rgb(0x42, 0x35, 0x27),
        via_opp_side: Color32::from_rgba_premultiplied(0x40, 0x2d, 0x10, 128),
        via_highlight: Color32::from_rgb(0x1a, 0x9e, 0x3d),
        net_web: Color32::from_rgba_premultiplied(0xa7, 0x1d, 0x26, 0xcc), // red
        part_resistor: None,
        part_capacitor: None,
        part_ic: None,
    };

    pub const WARM: PcbTokens = PcbTokens {
        canvas: Color32::from_rgb(0x11, 0x11, 0x11), // charcoal black
        grid_minor: Color32::from_rgb(0x1c, 0x1c, 0x1c),
        grid_major: Color32::from_rgb(0x2a, 0x2a, 0x2a),
        axis_x: Color32::from_rgb(0x80, 0x20, 0x20),
        axis_y: Color32::from_rgb(0x20, 0x80, 0x20),
        text: Color32::from_rgb(0xee, 0xee, 0xee),
        selection: Color32::from_rgb(0xff, 0xd0, 0x00), // bright yellow
        hover: Color32::from_rgb(0xff, 0xe0, 0x55),

        board_outline: Color32::from_rgb(0xff, 0xff, 0xff), // crisp white
        board_fill: Color32::from_rgba_premultiplied(0x18, 0x18, 0x18, 0x40),
        board_hatching: Color32::from_rgba_premultiplied(0x30, 0x30, 0x30, 0x60),
        board_hatching_pattern: BoardHatchingPattern::None,
        part_body: Color32::from_rgb(0x3a, 0x3a, 0x3a),
        part_body_line: Color32::from_rgb(0x8a, 0x8a, 0x8a),
        part_text: Color32::from_rgb(0xdd, 0xdd, 0xdd),
        pin_default: Color32::from_rgb(0xcc, 0x44, 0x33), // orange-red
        pin_obdata: Color32::from_rgb(0x30, 0xd5, 0xc8),
        pin_ground: None,
        pin_unconnected: Color32::from_rgb(0x60, 0x60, 0x60),
        pin_highlight_cur_side: Color32::from_rgb(0xff, 0xd0, 0x00), // bright yellow/gold
        pin_highlight_opp_side: Color32::from_rgb(0x3a, 0xa0, 0xff), // bright royal blue
        via_cur_side: Color32::from_rgb(0xbb, 0x88, 0x22),
        via_opp_side: Color32::from_rgba_premultiplied(0x2a, 0x22, 0x0c, 128),
        via_highlight: Color32::from_rgb(0xff, 0xd0, 0x00),
        net_web: Color32::from_rgba_premultiplied(0xff, 0xd0, 0x00, 0xb4),
        part_resistor: None,
        part_capacitor: None,
        part_ic: None,
    };

    pub const BLUE_CARROT: PcbTokens = PcbTokens {
        canvas: Color32::from_rgb(0x0f, 0x14, 0x1d), // deep navy pastel canvas
        grid_minor: Color32::from_rgb(0x17, 0x1f, 0x2c),
        grid_major: Color32::from_rgb(0x22, 0x2d, 0x3d),
        axis_x: Color32::from_rgb(0x7a, 0x38, 0x38),
        axis_y: Color32::from_rgb(0x30, 0x6a, 0x78),
        text: Color32::from_rgb(0xde, 0xe7, 0xf3),
        selection: Color32::from_rgb(0xff, 0x9e, 0x3b), // agy warm pastel orange
        hover: Color32::from_rgb(0x79, 0xc0, 0xff),

        board_outline: Color32::from_rgb(0x79, 0xa8, 0xd8), // soft steel blue border
        board_fill: Color32::from_rgba_premultiplied(0x15, 0x20, 0x30, 0x90),
        board_hatching: Color32::from_rgba_premultiplied(0x24, 0x34, 0x48, 0x60),
        board_hatching_pattern: BoardHatchingPattern::None,
        part_body: Color32::from_rgb(0x2c, 0x3c, 0x54),
        part_body_line: Color32::from_rgb(0x79, 0xa8, 0xd8),
        part_text: Color32::from_rgb(0xd0, 0xdf, 0xf0),
        pin_default: Color32::from_rgb(0x4d, 0x90, 0xcd), // pastel soft slate blue
        pin_obdata: Color32::from_rgb(0x26, 0xd6, 0xc8),
        pin_ground: None,
        pin_unconnected: Color32::from_rgb(0x55, 0x64, 0x78),
        pin_highlight_cur_side: Color32::from_rgb(0xff, 0x9e, 0x3b), // agy warm pastel orange
        pin_highlight_opp_side: Color32::from_rgb(0x79, 0xc0, 0xff), // agy pastel cyan-blue
        via_cur_side: Color32::from_rgb(0xd9, 0x8a, 0x32), // soft warm amber
        via_opp_side: Color32::from_rgba_premultiplied(0x2d, 0x24, 0x16, 128),
        via_highlight: Color32::from_rgb(0xff, 0xb4, 0x54),
        net_web: Color32::from_rgba_premultiplied(0xff, 0x9e, 0x3b, 0xd0),
        part_resistor: None,
        part_capacitor: None,
        part_ic: None,
    };

    pub const CYBERPUNK: PcbTokens = PcbTokens {
        canvas: Color32::from_rgb(0x0c, 0x0d, 0x14),
        grid_minor: Color32::from_rgb(0x18, 0x18, 0x26),
        grid_major: Color32::from_rgb(0x28, 0x24, 0x40),
        axis_x: Color32::from_rgb(0xa0, 0x20, 0x50),
        axis_y: Color32::from_rgb(0x00, 0x90, 0x90),
        text: Color32::from_rgb(0xf0, 0xf0, 0xff),
        selection: Color32::from_rgb(0x00, 0xf0, 0xff),
        hover: Color32::from_rgb(0xff, 0x00, 0x7f),

        board_outline: Color32::from_rgb(0x00, 0xf0, 0xff),
        board_fill: Color32::from_rgba_premultiplied(0x14, 0x10, 0x28, 0x99),
        board_hatching: Color32::from_rgba_premultiplied(0x28, 0x20, 0x44, 0x70),
        board_hatching_pattern: BoardHatchingPattern::None,
        part_body: Color32::from_rgb(0x28, 0x1c, 0x42),
        part_body_line: Color32::from_rgb(0x8a, 0x42, 0xb4),
        part_text: Color32::from_rgb(0xee, 0xd0, 0xff),
        pin_default: Color32::from_rgb(0x38, 0xd8, 0xd0),
        pin_obdata: Color32::from_rgb(0x00, 0xf0, 0xff),
        pin_ground: None,
        pin_unconnected: Color32::from_rgb(0x60, 0x55, 0x78),
        pin_highlight_cur_side: Color32::from_rgb(0xff, 0x00, 0x7f),
        pin_highlight_opp_side: Color32::from_rgb(0x00, 0xf0, 0xff),
        via_cur_side: Color32::from_rgb(0xff, 0xd0, 0x00),
        via_opp_side: Color32::from_rgba_premultiplied(0x38, 0x2a, 0x0c, 128),
        via_highlight: Color32::from_rgb(0xff, 0x00, 0x7f),
        net_web: Color32::from_rgba_premultiplied(0xff, 0x00, 0x7f, 0xd0),
        part_resistor: None,
        part_capacitor: None,
        part_ic: None,
    };

    pub const OLIVE: PcbTokens = PcbTokens {
        canvas: Color32::from_rgb(0x11, 0x14, 0x18), // Deep neutral dark workbench
        grid_minor: Color32::from_rgb(0x19, 0x20, 0x26),
        grid_major: Color32::from_rgb(0x23, 0x2d, 0x36),
        axis_x: Color32::from_rgb(0x8a, 0x30, 0x30),
        axis_y: Color32::from_rgb(0x28, 0x7a, 0x38),
        text: Color32::from_rgb(0xee, 0xf2, 0xf6),
        selection: Color32::from_rgb(0xff, 0xc8, 0x20), // Vivid gold/amber
        hover: Color32::from_rgb(0x4d, 0xb8, 0xff), // Bright cyan

        // Real green PCB elements
        board_outline: Color32::from_rgb(0xe0, 0xe8, 0xec), // White silkscreen / routed edge
        board_fill: Color32::from_rgba_premultiplied(0x13, 0x47, 0x23, 0xc0), // Rich classic solder mask green (#134723)
        board_hatching: Color32::from_rgba_premultiplied(0x18, 0x55, 0x2b, 0x70),
        board_hatching_pattern: BoardHatchingPattern::None,
        part_body: Color32::from_rgb(0x26, 0x2a, 0x30), // Dark charcoal for generic parts
        part_body_line: Color32::from_rgb(0xe0, 0xe8, 0xf0), // Crisp white silkscreen component outline
        part_text: Color32::from_rgb(0xf2, 0xf6, 0xfa), // White silkscreen refdes text
        pin_default: Color32::from_rgb(0xd2, 0xd8, 0xe2), // Solder tinned silver / lead-free finish
        pin_obdata: Color32::from_rgb(0x30, 0xd0, 0xc0),
        pin_ground: None,
        pin_unconnected: Color32::from_rgb(0x72, 0x7c, 0x88), // Unconnected / unpopulated matte solder
        pin_highlight_cur_side: Color32::from_rgb(0xff, 0xc8, 0x20), // Vivid amber-gold highlight
        pin_highlight_opp_side: Color32::from_rgb(0x4a, 0xa8, 0xff), // Bright dodger blue, readable over the green mask
        via_cur_side: Color32::from_rgb(0xc8, 0x90, 0x30), // Copper / ENIG gold via ring
        via_opp_side: Color32::from_rgba_premultiplied(0x38, 0x28, 0x10, 128),
        via_highlight: Color32::from_rgb(0xff, 0xc8, 0x20),
        net_web: Color32::from_rgba_premultiplied(0xff, 0xc8, 0x20, 0xd0), // Amber-gold flight lines

        part_resistor: Some(Color32::from_rgb(0x14, 0x14, 0x16)), // SMD Resistor: pitch black center
        part_capacitor: Some(Color32::from_rgb(0x94, 0x5e, 0x38)), // SMD MLCC Capacitor: authentic ceramic brown/tan center
        part_ic: Some(Color32::from_rgb(0x1e, 0x1e, 0x22)), // IC / Transistor: matte molded epoxy black
    };

    pub const REALISTIC_GREEN: PcbTokens = Self::OLIVE;
}

/// Consolidated tokens for UI and PCB rendering
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tokens {
    pub app: AppTokens,
    pub pcb: PcbTokens,

    // App UI delegates as fields for ergonomics
    pub chrome: Color32,
    pub chrome_dark: Color32,
    pub panel: Color32,
    pub panel_header: Color32,
    pub tab_active: Color32,
    pub control: Color32,
    pub control_hover: Color32,
    pub border: Color32,
    pub text: Color32,
    pub text_dim: Color32,
    pub text_faint: Color32,
    pub accent: Color32,
    pub selection: Color32,
    pub hover: Color32,
    pub status_bar_bg: Color32,
    pub status_bar_text: Color32,

    // PCB delegates as fields for ergonomics
    pub canvas: Color32,
    pub grid_minor: Color32,
    pub grid_major: Color32,
    pub axis_x: Color32,
    pub axis_y: Color32,
    pub part_text: Color32,
    pub board_outline: Color32,
    pub board_fill: Color32,
    pub board_hatching: Color32,
    pub board_hatching_pattern: BoardHatchingPattern,
    pub part_body: Color32,
    pub part_body_line: Color32,
    pub pin_default: Color32,
    pub pin_obdata: Color32,
    pub pin_ground: Color32,
    pub pin_unconnected: Color32,
    pub pin_highlight_cur_side: Color32,
    pub pin_highlight_opp_side: Color32,
    pub via_cur_side: Color32,
    pub via_opp_side: Color32,
    pub via_highlight: Color32,
    pub net_web: Color32,

    /// Optional specific body fill for resistors (e.g. SMD black).
    #[serde(default)]
    pub part_resistor: Option<Color32>,
    /// Optional specific body fill for capacitors (e.g. SMD brown/tan).
    #[serde(default)]
    pub part_capacitor: Option<Color32>,
    /// Optional specific body fill for integrated circuits (e.g. IC matte black).
    #[serde(default)]
    pub part_ic: Option<Color32>,
}

impl Default for Tokens {
    fn default() -> Self {
        Self::new(AppTheme::Dark, PcbTheme::Dark)
    }
}

impl Tokens {
    #[allow(dead_code)]
    pub fn new(app_theme: AppTheme, pcb_theme: PcbTheme) -> Self {
        Self::new_with_custom(app_theme, pcb_theme, None)
    }

    pub fn new_with_custom(
        app_theme: AppTheme,
        pcb_theme: PcbTheme,
        custom_pcb: Option<PcbTokens>,
    ) -> Self {
        let app = app_theme.tokens();
        let pcb = if let Some(custom) = custom_pcb {
            custom
        } else if pcb_theme == PcbTheme::Custom {
            PcbTokens::DARK
        } else {
            pcb_theme.tokens()
        };
        Self {
            app,
            pcb,
            chrome: app.chrome,
            chrome_dark: app.chrome_dark,
            panel: app.panel,
            panel_header: app.panel_header,
            tab_active: app.tab_active,
            control: app.control,
            control_hover: app.control_hover,
            border: app.border,
            text: app.text,
            text_dim: app.text_dim,
            text_faint: app.text_faint,
            accent: app.accent,
            selection: app.selection,
            hover: app.hover,
            status_bar_bg: app.status_bar_bg,
            status_bar_text: app.status_bar_text,

            canvas: pcb.canvas,
            grid_minor: pcb.grid_minor,
            grid_major: pcb.grid_major,
            axis_x: pcb.axis_x,
            axis_y: pcb.axis_y,
            part_text: pcb.part_text,
            board_outline: pcb.board_outline,
            board_fill: pcb.board_fill,
            board_hatching: pcb.board_hatching,
            board_hatching_pattern: pcb.board_hatching_pattern,
            part_body: pcb.part_body,
            part_body_line: pcb.part_body_line,
            pin_default: pcb.pin_default,
            pin_obdata: pcb.pin_obdata,
            pin_ground: pcb.pin_ground_color(),
            pin_unconnected: pcb.pin_unconnected,
            pin_highlight_cur_side: pcb.pin_highlight_cur_side,
            pin_highlight_opp_side: pcb.pin_highlight_opp_side,
            via_cur_side: pcb.via_cur_side,
            via_opp_side: pcb.via_opp_side,
            via_highlight: pcb.via_highlight,
            net_web: pcb.net_web,
            part_resistor: pcb.part_resistor,
            part_capacitor: pcb.part_capacitor,
            part_ic: pcb.part_ic,
        }
    }

    /// Returns the body fill color for `part`, applying component-specific colors (resistor,
    /// capacitor, IC) when configured in the PCB theme.
    pub fn part_body_color(&self, part: &bvc_core::Part) -> Color32 {
        match part.component_kind() {
            bvc_core::ComponentKind::Resistor => {
                self.part_resistor.unwrap_or(Color32::from_rgb(0x14, 0x14, 0x16))
            }
            bvc_core::ComponentKind::Capacitor => {
                self.part_capacitor.unwrap_or(Color32::from_rgb(0x94, 0x5e, 0x38))
            }
            bvc_core::ComponentKind::IntegratedCircuit
            | bvc_core::ComponentKind::Transistor
            | bvc_core::ComponentKind::Diode => {
                self.part_ic.unwrap_or(Color32::from_rgb(0x1e, 0x1e, 0x22))
            }
            _ => self.part_body,
        }
    }

    #[allow(dead_code)]
    pub fn egui_visuals(&self, is_light: bool) -> egui::Visuals {
        self.app.egui_visuals(is_light)
    }

    // Convenience delegates for app UI
    #[allow(dead_code)]
    pub fn chrome(&self) -> Color32 { self.app.chrome }
    #[allow(dead_code)]
    pub fn chrome_dark(&self) -> Color32 { self.app.chrome_dark }
    #[allow(dead_code)]
    pub fn panel(&self) -> Color32 { self.app.panel }
    #[allow(dead_code)]
    pub fn panel_header(&self) -> Color32 { self.app.panel_header }
    #[allow(dead_code)]
    pub fn tab_active(&self) -> Color32 { self.app.tab_active }
    #[allow(dead_code)]
    pub fn control(&self) -> Color32 { self.app.control }
    #[allow(dead_code)]
    pub fn control_hover(&self) -> Color32 { self.app.control_hover }
    #[allow(dead_code)]
    pub fn border(&self) -> Color32 { self.app.border }
    #[allow(dead_code)]
    pub fn text(&self) -> Color32 { self.app.text }
    #[allow(dead_code)]
    pub fn text_dim(&self) -> Color32 { self.app.text_dim }
    #[allow(dead_code)]
    pub fn text_faint(&self) -> Color32 { self.app.text_faint }
    #[allow(dead_code)]
    pub fn accent(&self) -> Color32 { self.app.accent }
    #[allow(dead_code)]
    pub fn selection(&self) -> Color32 { self.app.selection }
    #[allow(dead_code)]
    pub fn hover(&self) -> Color32 { self.app.hover }
    #[allow(dead_code)]
    pub fn status_bar_bg(&self) -> Color32 { self.app.status_bar_bg }
    #[allow(dead_code)]
    pub fn status_bar_text(&self) -> Color32 { self.app.status_bar_text }

    // Convenience delegates for PCB
    #[allow(dead_code)]
    pub fn canvas(&self) -> Color32 { self.pcb.canvas }
    #[allow(dead_code)]
    pub fn grid_minor(&self) -> Color32 { self.pcb.grid_minor }
    #[allow(dead_code)]
    pub fn grid_major(&self) -> Color32 { self.pcb.grid_major }
    #[allow(dead_code)]
    pub fn axis_x(&self) -> Color32 { self.pcb.axis_x }
    #[allow(dead_code)]
    pub fn axis_y(&self) -> Color32 { self.pcb.axis_y }
    #[allow(dead_code)]
    pub fn pcb_selection(&self) -> Color32 { self.pcb.selection }
    #[allow(dead_code)]
    pub fn pcb_hover(&self) -> Color32 { self.pcb.hover }
    #[allow(dead_code)]
    pub fn board_outline(&self) -> Color32 { self.pcb.board_outline }
    #[allow(dead_code)]
    pub fn board_fill(&self) -> Color32 { self.pcb.board_fill }
    #[allow(dead_code)]
    pub fn board_hatching(&self) -> Color32 { self.pcb.board_hatching }
    #[allow(dead_code)]
    pub fn board_hatching_pattern(&self) -> BoardHatchingPattern { self.pcb.board_hatching_pattern }
    #[allow(dead_code)]
    pub fn part_body(&self) -> Color32 { self.pcb.part_body }
    #[allow(dead_code)]
    pub fn part_text(&self) -> Color32 { self.pcb.part_text }
    #[allow(dead_code)]
    pub fn pin_default(&self) -> Color32 { self.pcb.pin_default }
    #[allow(dead_code)]
    pub fn pin_obdata(&self) -> Color32 { self.pcb.pin_obdata }
    #[allow(dead_code)]
    pub fn pin_unconnected(&self) -> Color32 { self.pcb.pin_unconnected }
    #[allow(dead_code)]
    pub fn pin_highlight_cur_side(&self) -> Color32 { self.pcb.pin_highlight_cur_side }
    #[allow(dead_code)]
    pub fn pin_highlight_opp_side(&self) -> Color32 { self.pcb.pin_highlight_opp_side }
    #[allow(dead_code)]
    pub fn via_cur_side(&self) -> Color32 { self.pcb.via_cur_side }
    #[allow(dead_code)]
    pub fn via_opp_side(&self) -> Color32 { self.pcb.via_opp_side }
    #[allow(dead_code)]
    pub fn via_highlight(&self) -> Color32 { self.pcb.via_highlight }
    #[allow(dead_code)]
    pub fn net_web(&self) -> Color32 { self.pcb.net_web }

    pub const DARK: Tokens = Tokens {
        app: AppTokens::DARK,
        pcb: PcbTokens::DARK,
        chrome: AppTokens::DARK.chrome,
        chrome_dark: AppTokens::DARK.chrome_dark,
        panel: AppTokens::DARK.panel,
        panel_header: AppTokens::DARK.panel_header,
        tab_active: AppTokens::DARK.tab_active,
        control: AppTokens::DARK.control,
        control_hover: AppTokens::DARK.control_hover,
        border: AppTokens::DARK.border,
        text: AppTokens::DARK.text,
        text_dim: AppTokens::DARK.text_dim,
        text_faint: AppTokens::DARK.text_faint,
        accent: AppTokens::DARK.accent,
        selection: AppTokens::DARK.selection,
        hover: AppTokens::DARK.hover,
        status_bar_bg: AppTokens::DARK.status_bar_bg,
        status_bar_text: AppTokens::DARK.status_bar_text,

        canvas: PcbTokens::DARK.canvas,
        grid_minor: PcbTokens::DARK.grid_minor,
        grid_major: PcbTokens::DARK.grid_major,
        axis_x: PcbTokens::DARK.axis_x,
        axis_y: PcbTokens::DARK.axis_y,
        part_text: PcbTokens::DARK.part_text,
        board_outline: PcbTokens::DARK.board_outline,
        board_fill: PcbTokens::DARK.board_fill,
        board_hatching: PcbTokens::DARK.board_hatching,
        board_hatching_pattern: PcbTokens::DARK.board_hatching_pattern,
        part_body: PcbTokens::DARK.part_body,
        part_body_line: PcbTokens::DARK.part_body_line,
        pin_default: PcbTokens::DARK.pin_default,
        pin_obdata: PcbTokens::DARK.pin_obdata,
        pin_ground: PcbTokens::DARK.pin_ground_color(),
        pin_unconnected: PcbTokens::DARK.pin_unconnected,
        pin_highlight_cur_side: PcbTokens::DARK.pin_highlight_cur_side,
        pin_highlight_opp_side: PcbTokens::DARK.pin_highlight_opp_side,
        via_cur_side: PcbTokens::DARK.via_cur_side,
        via_opp_side: PcbTokens::DARK.via_opp_side,
        via_highlight: PcbTokens::DARK.via_highlight,
        net_web: PcbTokens::DARK.net_web,
        part_resistor: PcbTokens::DARK.part_resistor,
        part_capacitor: PcbTokens::DARK.part_capacitor,
        part_ic: PcbTokens::DARK.part_ic,
    };
    #[allow(dead_code)]
    pub const LIGHT: Tokens = Tokens {
        app: AppTokens::LIGHT,
        pcb: PcbTokens::LIGHT,
        chrome: AppTokens::LIGHT.chrome,
        chrome_dark: AppTokens::LIGHT.chrome_dark,
        panel: AppTokens::LIGHT.panel,
        panel_header: AppTokens::LIGHT.panel_header,
        tab_active: AppTokens::LIGHT.tab_active,
        control: AppTokens::LIGHT.control,
        control_hover: AppTokens::LIGHT.control_hover,
        border: AppTokens::LIGHT.border,
        text: AppTokens::LIGHT.text,
        text_dim: AppTokens::LIGHT.text_dim,
        text_faint: AppTokens::LIGHT.text_faint,
        accent: AppTokens::LIGHT.accent,
        selection: AppTokens::LIGHT.selection,
        hover: AppTokens::LIGHT.hover,
        status_bar_bg: AppTokens::LIGHT.status_bar_bg,
        status_bar_text: AppTokens::LIGHT.status_bar_text,

        canvas: PcbTokens::LIGHT.canvas,
        grid_minor: PcbTokens::LIGHT.grid_minor,
        grid_major: PcbTokens::LIGHT.grid_major,
        axis_x: PcbTokens::LIGHT.axis_x,
        axis_y: PcbTokens::LIGHT.axis_y,
        part_text: PcbTokens::LIGHT.part_text,
        board_outline: PcbTokens::LIGHT.board_outline,
        board_fill: PcbTokens::LIGHT.board_fill,
        board_hatching: PcbTokens::LIGHT.board_hatching,
        board_hatching_pattern: PcbTokens::LIGHT.board_hatching_pattern,
        part_body: PcbTokens::LIGHT.part_body,
        part_body_line: PcbTokens::LIGHT.part_body_line,
        pin_default: PcbTokens::LIGHT.pin_default,
        pin_obdata: PcbTokens::LIGHT.pin_obdata,
        pin_ground: PcbTokens::LIGHT.pin_ground_color(),
        pin_unconnected: PcbTokens::LIGHT.pin_unconnected,
        pin_highlight_cur_side: PcbTokens::LIGHT.pin_highlight_cur_side,
        pin_highlight_opp_side: PcbTokens::LIGHT.pin_highlight_opp_side,
        via_cur_side: PcbTokens::LIGHT.via_cur_side,
        via_opp_side: PcbTokens::LIGHT.via_opp_side,
        via_highlight: PcbTokens::LIGHT.via_highlight,
        net_web: PcbTokens::LIGHT.net_web,
        part_resistor: PcbTokens::LIGHT.part_resistor,
        part_capacitor: PcbTokens::LIGHT.part_capacitor,
        part_ic: PcbTokens::LIGHT.part_ic,
    };
    #[allow(dead_code)]
    pub const OLIVE: Tokens = Tokens {
        app: AppTokens::DARK,
        pcb: PcbTokens::OLIVE,
        chrome: AppTokens::DARK.chrome,
        chrome_dark: AppTokens::DARK.chrome_dark,
        panel: AppTokens::DARK.panel,
        panel_header: AppTokens::DARK.panel_header,
        tab_active: AppTokens::DARK.tab_active,
        control: AppTokens::DARK.control,
        control_hover: AppTokens::DARK.control_hover,
        border: AppTokens::DARK.border,
        text: AppTokens::DARK.text,
        text_dim: AppTokens::DARK.text_dim,
        text_faint: AppTokens::DARK.text_faint,
        accent: AppTokens::DARK.accent,
        selection: AppTokens::DARK.selection,
        hover: AppTokens::DARK.hover,
        status_bar_bg: AppTokens::DARK.status_bar_bg,
        status_bar_text: AppTokens::DARK.status_bar_text,

        canvas: PcbTokens::OLIVE.canvas,
        grid_minor: PcbTokens::OLIVE.grid_minor,
        grid_major: PcbTokens::OLIVE.grid_major,
        axis_x: PcbTokens::OLIVE.axis_x,
        axis_y: PcbTokens::OLIVE.axis_y,
        part_text: PcbTokens::OLIVE.part_text,
        board_outline: PcbTokens::OLIVE.board_outline,
        board_fill: PcbTokens::OLIVE.board_fill,
        board_hatching: PcbTokens::OLIVE.board_hatching,
        board_hatching_pattern: PcbTokens::OLIVE.board_hatching_pattern,
        part_body: PcbTokens::OLIVE.part_body,
        part_body_line: PcbTokens::OLIVE.part_body_line,
        pin_default: PcbTokens::OLIVE.pin_default,
        pin_obdata: PcbTokens::OLIVE.pin_obdata,
        pin_ground: PcbTokens::OLIVE.pin_ground_color(),
        pin_unconnected: PcbTokens::OLIVE.pin_unconnected,
        pin_highlight_cur_side: PcbTokens::OLIVE.pin_highlight_cur_side,
        pin_highlight_opp_side: PcbTokens::OLIVE.pin_highlight_opp_side,
        via_cur_side: PcbTokens::OLIVE.via_cur_side,
        via_opp_side: PcbTokens::OLIVE.via_opp_side,
        via_highlight: PcbTokens::OLIVE.via_highlight,
        net_web: PcbTokens::OLIVE.net_web,
        part_resistor: PcbTokens::OLIVE.part_resistor,
        part_capacitor: PcbTokens::OLIVE.part_capacitor,
        part_ic: PcbTokens::OLIVE.part_ic,
    };

    #[allow(dead_code)]
    pub const REALISTIC_GREEN: Tokens = Self::OLIVE;
}

#[cfg(test)]
/// Calculate relative luminance for WCAG AA contrast ratio calculations
fn relative_luminance(c: Color32) -> f64 {
    fn channel(v: u8) -> f64 {
        let s = v as f64 / 255.0;
        if s <= 0.03928 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    }
    0.2126 * channel(c.r()) + 0.7152 * channel(c.g()) + 0.0722 * channel(c.b())
}

#[cfg(test)]
/// Calculate WCAG contrast ratio between two colors
pub fn contrast_ratio(c1: Color32, c2: Color32) -> f64 {
    let l1 = relative_luminance(c1);
    let l2 = relative_luminance(c2);
    let lighter = l1.max(l2);
    let darker = l1.min(l2);
    (lighter + 0.05) / (darker + 0.05)
}

#[cfg(test)]
mod tests {
    #[test]
    fn substrate_defaults_to_solid() {
        assert_eq!(BoardHatchingPattern::default(), BoardHatchingPattern::None);
        for pcb_theme in PcbTheme::ALL {
            assert_eq!(pcb_theme.tokens().board_hatching_pattern, BoardHatchingPattern::None, "{pcb_theme:?}");
        }
    }

    #[test]
    fn themes_saved_without_ground_color_derive_it_from_the_pad_color() {
        let mut json = serde_json::to_value(PcbTokens::DARK).expect("serialize");
        json.as_object_mut().expect("object").remove("pin_ground");
        let loaded: PcbTokens = serde_json::from_value(json).expect("old theme loads");
        assert_eq!(loaded.pin_ground, None);
        assert_eq!(loaded.pin_ground_color(), PcbTokens::DARK.pin_ground_color());
        assert_ne!(loaded.pin_ground_color(), loaded.pin_default);

        let custom = PcbTokens { pin_ground: Some(Color32::RED), ..PcbTokens::DARK };
        assert_eq!(custom.pin_ground_color(), Color32::RED);
    }

    use super::*;

    #[test]
    fn test_via_opp_side_transparency_in_all_presets() {
        for pcb_theme in PcbTheme::ALL {
            let tokens = pcb_theme.tokens();
            assert_eq!(
                tokens.via_opp_side.a(),
                128,
                "Theme {:?} via_opp_side alpha should be 128 (50% transparency)",
                pcb_theme
            );
        }
    }

    #[test]
    fn test_theme_tokens_presets() {
        for app_theme in AppTheme::ALL {
            for pcb_theme in PcbTheme::ALL {
                let tokens = Tokens::new(app_theme, pcb_theme);
                assert!(tokens.pcb.canvas.r() > 0 || tokens.pcb.canvas.g() > 0 || tokens.pcb.canvas.b() > 0);
                assert!(tokens.app.accent.r() > 0 || tokens.app.accent.g() > 0 || tokens.app.accent.b() > 0);
                assert!(tokens.pcb.selection.r() > 0 || tokens.pcb.selection.g() > 0 || tokens.pcb.selection.b() > 0);
                assert!(tokens.pcb.pin_highlight_cur_side.r() > 0 || tokens.pcb.pin_highlight_cur_side.g() > 0 || tokens.pcb.pin_highlight_cur_side.b() > 0);
                assert!(tokens.pcb.board_outline.r() > 0 || tokens.pcb.board_outline.g() > 0 || tokens.pcb.board_outline.b() > 0);
            }
        }
    }

    #[test]
    fn test_theme_contrast_ratios() {
        for app_theme in AppTheme::ALL {
            let tokens = app_theme.tokens();
            let ratio = contrast_ratio(tokens.text, tokens.panel);
            assert!(
                ratio >= 4.5,
                "Theme {:?} failed WCAG AA text contrast: ratio was {:.2}:1, expected >= 4.5:1",
                app_theme,
                ratio
            );
        }
    }
}

