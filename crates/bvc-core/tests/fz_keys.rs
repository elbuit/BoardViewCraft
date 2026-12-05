//! Encrypted ASUS `.fz`: published default key, user key, key parity and the key-required error.

use bvc_core::parser::fz::{key_parity_valid, parse_key_text, FzParser, DEFAULT_FZ_KEY};
use bvc_core::{FormatParser, ParseError, ParserRegistry};

fn key_text(key: &[u32; 44]) -> String {
    key.iter().map(|w| format!("0x{w:08x}")).collect::<Vec<_>>().join(", ")
}

/// Bytes that no key decrypts into a zlib stream (no zlib magic at offset 4 either).
fn undecryptable() -> Vec<u8> {
    (0u8..64).map(|i| i.wrapping_mul(37).wrapping_add(11)).collect()
}

#[test]
fn default_key_has_the_fz_parity() {
    assert!(key_parity_valid(&DEFAULT_FZ_KEY));
    let mut wrong = DEFAULT_FZ_KEY;
    wrong[7] ^= 1;
    assert!(!key_parity_valid(&wrong));
}

#[test]
fn key_text_accepts_44_hex_words_with_any_separator() {
    let text = key_text(&DEFAULT_FZ_KEY).replace(", ", "\n").replacen("0x", "", 3);
    assert_eq!(parse_key_text(&text), Ok(DEFAULT_FZ_KEY));
}

#[test]
fn key_text_rejects_wrong_word_count_and_non_hex() {
    assert!(parse_key_text("0x1 0x2 0x3").is_err());
    let mut words: Vec<String> = DEFAULT_FZ_KEY.iter().map(|w| format!("{w:x}")).collect();
    words[0] = "zz".into();
    assert!(parse_key_text(&words.join(" ")).is_err());
}

#[test]
fn key_text_rejects_a_key_with_wrong_parity() {
    let mut wrong = DEFAULT_FZ_KEY;
    wrong[0] ^= 1;
    assert!(parse_key_text(&key_text(&wrong)).is_err());
}

#[test]
fn undecryptable_fz_reports_key_required() {
    let err = ParserRegistry::default().parse_file("board.fz", &undecryptable()).unwrap_err();
    assert!(matches!(err, ParseError::KeyRequired { .. }), "{err:?}");
}

#[test]
fn user_key_parser_still_reports_key_required_when_nothing_decrypts() {
    let mut other = DEFAULT_FZ_KEY;
    other.swap(2, 3);
    let err = FzParser::with_key(Some(other)).parse(&undecryptable()).unwrap_err();
    assert!(matches!(err, ParseError::KeyRequired { .. }), "{err:?}");
}

fn asus_fixture() -> Option<Vec<u8>> {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tmp/ASUS_PH-RTX3060-12GB_CG190P_REV2.00.fz");
    std::fs::read(&path).map_err(|_| eprintln!("skipping: fixture {} not found", path.display())).ok()
}

/// The published key opens an encrypted ASUS board with no key configured.
#[test]
fn asus_fz_opens_with_the_default_key() {
    let Some(data) = asus_fixture() else { return };
    let board = ParserRegistry::default().parse_file("board.fz", &data).expect("open encrypted fz");
    assert_eq!((board.parts.len(), board.pins.len()), (2154, 9158));
}

/// A wrong user key does not hide the default key.
#[test]
fn wrong_user_key_falls_back_to_the_default_key() {
    let Some(data) = asus_fixture() else { return };
    let mut other = DEFAULT_FZ_KEY;
    other.swap(2, 3);
    let board = ParserRegistry::with_fz_key(Some(other)).parse_file("board.fz", &data).expect("open encrypted fz");
    assert_eq!(board.parts.len(), 2154);
}
