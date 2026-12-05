//! GenCAD mechanical pseudo-components (mounting holes spread over the board) get no drawn body.

use bvc_core::{Board, FormatParser, GenCadParser};

const TEXT: &str = "$HEADER\nGENCAD 1.4\nUNITS USER 1000\nORIGIN 0 0\n$ENDHEADER\n\
$BOARD\nLINE 0 0 1000 0\nLINE 1000 0 1000 1000\nLINE 1000 1000 0 1000\nLINE 0 1000 0 0\n$ENDBOARD\n\
$SHAPES\n\
SHAPE HOLES\nPIN 1 PAD1 100 100 TOP 0 0\nPIN 2 PAD1 900 100 TOP 0 0\nPIN 3 PAD1 100 900 TOP 0 0\nPIN 4 PAD1 900 900 TOP 0 0\n\
SHAPE SMALL\nPIN 1 PAD1 -20 0 TOP 0 0\nPIN 2 PAD1 20 0 TOP 0 0\n\
$ENDSHAPES\n\
$COMPONENTS\n\
COMPONENT MEC1\nPLACE 0 0\nLAYER TOP\nROTATION 0\nSHAPE HOLES 0 0\nDEVICE D1\n\
COMPONENT CN1\nPLACE 10 10\nLAYER TOP\nROTATION 0\nSHAPE HOLES 0 0\nDEVICE D1\n\
COMPONENT R1\nPLACE 500 500\nLAYER TOP\nROTATION 0\nSHAPE SMALL 0 0\nDEVICE D1\n\
$ENDCOMPONENTS\n\
$SIGNALS\nSIGNAL GND\nNODE MEC1 1\nNODE MEC1 2\nSIGNAL VCC\nNODE CN1 1\n$ENDSIGNALS\n";

fn board() -> Board {
    GenCadParser::new().parse(TEXT.as_bytes()).expect("parse GenCAD")
}

fn part<'a>(board: &'a Board, name: &str) -> &'a bvc_core::model::Part {
    &board.parts[board.part_by_name[name]]
}

/// A body-less shape whose pins are all unconnected or grounded and that spans a large part of the board is mechanical.
#[test]
fn unconnected_board_sized_part_has_hidden_body() {
    let board = board();
    let mec = part(&board, "MEC1");
    assert!(mec.body_hidden);
    assert_eq!(mec.pin_indices.len(), 4, "the holes stay as pins");
}

/// One pin on a signal net is enough to keep the body: it is a real component.
#[test]
fn connected_board_sized_part_keeps_body() {
    assert!(!part(&board(), "CN1").body_hidden);
}

/// A small unconnected part keeps its body.
#[test]
fn small_unconnected_part_keeps_body() {
    assert!(!part(&board(), "R1").body_hidden);
}

/// Clicking empty board inside the hidden body selects nothing instead of the mechanical part.
#[test]
fn hidden_body_is_not_picked() {
    let board = board();
    let picked = board.find_part_near(bvc_core::model::Point::new(300.0, 700.0), bvc_core::model::Side::Top);
    assert_ne!(picked, Some(board.part_by_name["MEC1"]));
}

/// Real file: MEC1 in V397_40.cad is the board's mounting-hole set.
#[test]
fn v397_mec1_has_hidden_body() {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tmp/V397_40.cad");
    let Ok(data) = std::fs::read(&path) else {
        eprintln!("skipping: fixture {} not found", path.display());
        return;
    };
    let board = GenCadParser::new().parse(&data).expect("parse V397_40");
    assert!(part(&board, "MEC1").body_hidden);
    let hidden = board.parts.iter().filter(|p| p.body_hidden).count();
    assert!(hidden <= 3, "too many hidden bodies: {hidden}");
}
