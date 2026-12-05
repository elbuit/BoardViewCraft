//! GenCAD board outline: only geometry placed directly under `$BOARD` is the outline.

use bvc_core::{Board, FormatParser, GenCadParser};

const HEADER: &str = "$HEADER\nGENCAD 1.4\nUNITS USER 1000\nORIGIN 0 0\n$ENDHEADER\n";

const PARTS: &str = "$SHAPES\nSHAPE S1\nPIN 1 PAD1 0 0 TOP 0 0\n$ENDSHAPES\n\
$COMPONENTS\nCOMPONENT U1\nPLACE 100 100\nLAYER TOP\nROTATION 0\nSHAPE S1 0 0\nDEVICE D1\n\
COMPONENT U2\nPLACE 900 400\nLAYER TOP\nROTATION 0\nSHAPE S1 0 0\nDEVICE D1\n$ENDCOMPONENTS\n";

fn parse(board_section: &str) -> Board {
    let text = format!("{HEADER}{board_section}{PARTS}");
    GenCadParser::new().parse(text.as_bytes()).expect("parse GenCAD")
}

fn outline_extent(board: &Board) -> (f64, f64, f64, f64) {
    let pts = &board.outline_polygon;
    assert!(!pts.is_empty(), "board has no outline");
    let fold = |f: fn(f64, f64) -> f64, init: f64, get: fn(&bvc_core::model::Point) -> f64| {
        pts.iter().map(get).fold(init, f)
    };
    (
        fold(f64::min, f64::INFINITY, |p| p.x),
        fold(f64::min, f64::INFINITY, |p| p.y),
        fold(f64::max, f64::NEG_INFINITY, |p| p.x),
        fold(f64::max, f64::NEG_INFINITY, |p| p.y),
    )
}

/// Lines directly under `$BOARD` keep defining the outline.
#[test]
fn direct_board_lines_define_the_outline() {
    let board = parse(
        "$BOARD\nLINE 0 0 1000 0\nLINE 1000 0 1000 500\nLINE 1000 500 0 500\nLINE 0 500 0 0\n$ENDBOARD\n",
    );
    assert_eq!(outline_extent(&board), (0.0, 0.0, 1000.0, 500.0));
}

/// Geometry inside `ARTWORK` blocks is artwork, not outline: a far-away logo must not stretch the board.
#[test]
fn artwork_geometry_is_not_the_outline() {
    let board = parse(
        "$BOARD\nLINE 0 0 1000 0\nLINE 1000 0 1000 500\nLINE 1000 500 0 500\nLINE 0 500 0 0\n\
ARTWORK logo TOP\nLINE 0 3000 1000 3000\nLINE 1000 3000 1000 3200\n$ENDBOARD\n",
    );
    assert_eq!(outline_extent(&board), (0.0, 0.0, 1000.0, 500.0));
}

/// A `$BOARD` holding only `ARTWORK` blocks has no outline geometry: fall back to the pin bounds plus margin.
#[test]
fn artwork_only_board_falls_back_to_pin_bounds() {
    let board = parse("$BOARD\nARTWORK logo TOP\nLINE 0 3000 1000 3000\nLINE 1000 3000 1000 3200\n$ENDBOARD\n");
    let pin_max_y = board.pins.iter().map(|p| p.pos.y).fold(f64::NEG_INFINITY, f64::max);
    let (_, _, _, max_y) = outline_extent(&board);
    assert!(!board.pins.is_empty());
    assert!((max_y - (pin_max_y + 20.0)).abs() < 1e-6, "max_y={max_y} pin_max_y={pin_max_y}");
}

/// Real file: V397_40.cad has only ARTWORK blocks in `$BOARD`, two of them far above the components.
#[test]
fn v397_outline_does_not_reach_stray_artwork() {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tmp/V397_40.cad");
    let Ok(data) = std::fs::read(&path) else {
        eprintln!("skipping: fixture {} not found", path.display());
        return;
    };
    let board = GenCadParser::new().parse(&data).expect("parse V397_40");
    let (_, _, _, max_y) = outline_extent(&board);
    assert!(max_y < 5000.0, "outline reaches stray artwork: max_y={max_y}");
}
