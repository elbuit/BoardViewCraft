//! Foxconn `.fz` format parser.
//!
//! Handles:
//! 1. FZ-zlib container (decompresses and parses pipe-delimited payload)
//! 2. RC6 feedback-encrypted files (ASUS), decrypted with a 44x32-bit expanded key schedule
//!
//! Keys are tried in order: the user key, the `WRENCH_BOARD_FZ_KEY` environment key, and the
//! published default key. A key is right when the decrypted bytes start an FZ-zlib container.

use std::env;
use crate::board::Board;
use crate::parser::fz_zlib::FzZlibParser;
use crate::parser::{FormatParser, ParseError};

pub const FZ_KEY_ENV: &str = "WRENCH_BOARD_FZ_KEY";
const WINDOW: usize = 16;
const ROUNDS: usize = 20;

/// An expanded RC6 key schedule: 44 32-bit words.
pub type FzKey = [u32; 44];

/// Published ASUS FZ expanded RC6 key (numeric format data, not code).
/// Source: <https://github.com/cryptonek/illegal-numbers/blob/3c3ab6f38b6a4493730fb063ba12cb5c260b6a7e/FZkey.md>.
/// Also used by TRACE Boardviewer as its automatic FZ key. Licence status of the source is not established.
pub const DEFAULT_FZ_KEY: FzKey = [
    0x25D8D248, 0xE1502405, 0x56B5D486, 0x69213FE0,
    0xA22490EC, 0x01FDD9FA, 0x0681955F, 0x0FAC202D,
    0xDAC9EEB4, 0xF6024ABA, 0xCD8B4CC6, 0x9F307C8E,
    0x4AB8FAD7, 0x232F967D, 0x5E8666A3, 0xDE966D4B,
    0xC64BFB1C, 0xEA7FB092, 0x1A751A7E, 0x37E8F0BC,
    0x3359C8F3, 0x969AC22B, 0x610F5804, 0xD99D10E6,
    0xC58D54D6, 0x1F9AEA8B, 0x8E388C1A, 0xE4F7D2ED,
    0x3E5DA1F6, 0xEDFE818A, 0x7252B016, 0xB503A170,
    0xC4128FB6, 0x2C93CEEB, 0x53539A6E, 0xDACF7668,
    0x3AB78E52, 0x8EE9D815, 0x7043F799, 0xC6A05DCF,
    0x727F1DA2, 0x0DFD983B, 0x78C53872, 0x00945692,
];

/// Expected parity of each key word, as in OpenBoardView `FZFile::getKeyParity`:
/// 1 when the word has an even number of set bits. Catches mistyped keys before decrypting.
const FZ_KEY_PARITY: [u8; 44] = [
    0, 1, 1, 0, 1, 0, 1, 0, 0, 0, 1, 0, 0, 1, 1, 0, 1, 1, 0, 1, 0, 0,
    0, 1, 1, 1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 1, 1, 0, 1,
];

/// True when every word of `key` has the parity of the real FZ key.
pub fn key_parity_valid(key: &FzKey) -> bool {
    key.iter().zip(FZ_KEY_PARITY).all(|(w, expected)| u8::from(w.count_ones() % 2 == 0) == expected)
}

/// Parses a key typed by the user: 44 hexadecimal words (optional `0x`), separated by spaces,
/// commas, semicolons or new lines, with the FZ key parity. The error is a short English hint.
pub fn parse_key_text(text: &str) -> Result<FzKey, String> {
    let words: Vec<&str> = text.split(|c: char| c.is_whitespace() || c == ',' || c == ';').filter(|w| !w.is_empty()).collect();
    if words.len() != 44 {
        return Err(format!("Enter 44 hexadecimal 32-bit words ({} so far).", words.len()));
    }
    let mut key = [0u32; 44];
    for (slot, word) in key.iter_mut().zip(&words) {
        let digits = word.strip_prefix("0x").or_else(|| word.strip_prefix("0X")).unwrap_or(word);
        *slot = u32::from_str_radix(digits, 16)
            .ok()
            .filter(|_| (1..=8).contains(&digits.len()))
            .ok_or_else(|| format!("\"{word}\" is not a hexadecimal 32-bit word."))?;
    }
    if !key_parity_valid(&key) {
        return Err("This is not a valid FZ key: its parity check failed.".into());
    }
    Ok(key)
}

pub struct FzParser {
    user_key: Option<FzKey>,
}

impl FzParser {
    pub const fn new() -> Self {
        Self { user_key: None }
    }

    /// A parser that tries `user_key` before the environment and default keys.
    pub const fn with_key(user_key: Option<FzKey>) -> Self {
        Self { user_key }
    }

    #[inline(always)]
    fn rol32(v: u32, s: u32) -> u32 {
        let s = s & 31;
        if s == 0 {
            v
        } else {
            (v << s) | (v >> (32 - s))
        }
    }

    /// Decrypts Foxconn sliding window XOR cipher using 44 uint32 words key
    pub fn decrypt_fz_xor(cipher: &[u8], k: &[u32; 44]) -> Vec<u8> {
        let mut window = [0u8; WINDOW];
        let (mut n5, mut n4, mut n3, mut n2): (u32, u32, u32, u32) = (0, 0, 0, 0);
        let mut out = vec![0u8; cipher.len()];

        for (i, &b) in cipher.iter().enumerate() {
            n4 = n4.wrapping_add(k[0]);
            n2 = n2.wrapping_add(k[1]);
            for r in 1..=ROUNDS {
                let t4 = n4.wrapping_mul((n4 << 1).wrapping_add(1));
                let mix4 = Self::rol32(t4, 5);
                let t2 = n2.wrapping_mul((n2 << 1).wrapping_add(1));
                let mix2 = Self::rol32(t2, 5);
                let new_n5 = Self::rol32(n5 ^ mix4, mix2 & 0xff).wrapping_add(k[r * 2]);
                let new_n3 = Self::rol32(n3 ^ mix2, mix4 & 0xff).wrapping_add(k[r * 2 + 1]);
                let saved_n5 = new_n5;
                n5 = n4;
                n4 = new_n3;
                n3 = n2;
                n2 = saved_n5;
            }
            n5 = n5.wrapping_add(k[42]);
            out[i] = b ^ (n5 & 0xff) as u8;

            window.copy_within(1..WINDOW, 0);
            window[WINDOW - 1] = b;
            n5 = u32::from_le_bytes([window[0], window[1], window[2], window[3]]);
            n4 = u32::from_le_bytes([window[4], window[5], window[6], window[7]]);
            n3 = u32::from_le_bytes([window[8], window[9], window[10], window[11]]);
            n2 = u32::from_le_bytes([window[12], window[13], window[14], window[15]]);
        }
        out
    }

    pub fn load_key() -> Option<[u32; 44]> {
        if let Ok(raw) = env::var(FZ_KEY_ENV) {
            let s = raw.trim();
            if s.contains(' ') || s.contains(',') {
                let tokens: Vec<&str> = s.split(|c| c == ' ' || c == ',').filter(|t| !t.is_empty()).collect();
                if tokens.len() == 44 {
                    let mut words = [0u32; 44];
                    for (i, tok) in tokens.iter().enumerate() {
                        if let Ok(val) = tok.parse::<u32>() {
                            words[i] = val;
                        } else if let Ok(val) = u32::from_str_radix(tok.trim_start_matches("0x"), 16) {
                            words[i] = val;
                        } else {
                            return None;
                        }
                    }
                    return Some(words);
                }
            } else if s.len() == 176 * 2 {
                // Hex-encoded 176 bytes
                if let Ok(bytes) = (0..s.len())
                    .step_by(2)
                    .map(|i| u8::from_str_radix(&s[i..i + 2], 16))
                    .collect::<Result<Vec<u8>, _>>()
                {
                    if bytes.len() == 176 {
                        let mut words = [0u32; 44];
                        for i in 0..44 {
                            words[i] = u32::from_le_bytes([
                                bytes[i * 4],
                                bytes[i * 4 + 1],
                                bytes[i * 4 + 2],
                                bytes[i * 4 + 3],
                            ]);
                        }
                        return Some(words);
                    }
                }
            }
        }
        None
    }
}

impl Default for FzParser {
    fn default() -> Self {
        Self::new()
    }
}

impl FormatParser for FzParser {
    fn name(&self) -> &'static str {
        "FZ"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["fz"]
    }

    fn verify_format(&self, data: &[u8]) -> bool {
        if FzZlibParser::looks_like_fz_zlib(data) {
            return true;
        }
        // XOR scrambled FZ lacks zlib magic at offset 4 but is > 8 bytes
        data.len() >= 8
    }

    fn parse(&self, data: &[u8]) -> Result<Board, ParseError> {
        // If FZ-zlib, direct parse
        if FzZlibParser::looks_like_fz_zlib(data) {
            return FzZlibParser::new().parse(data);
        }

        let keys = self.user_key.into_iter().chain(Self::load_key()).chain([DEFAULT_FZ_KEY]);
        for key in keys {
            let decrypted = Self::decrypt_fz_xor(data, &key);
            if FzZlibParser::looks_like_fz_zlib(&decrypted) {
                return FzZlibParser::new().parse(&decrypted);
            }
        }

        Err(ParseError::KeyRequired { format: "FZ" })
    }
}
