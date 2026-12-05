//! Format parsing interface and registry.

pub mod allegro;
pub mod altium;
pub mod asc;
pub mod bdv;
pub mod brd;
pub mod brd2;
pub mod bv2;
pub mod cad;
pub mod cpd;
pub mod dialects;
pub mod eagle;
pub mod easyeda;
pub mod extended_formats;
pub mod fz;
pub mod fz_zlib;
pub mod gencad;
pub mod gencad_geometry;
pub mod ipc2581;
pub mod ipc356;
pub mod kicad;
pub mod odbpp;
pub mod registry;
pub mod rejection;
pub mod specctra;
pub mod test_link;
pub mod tvw;
pub mod xzz;
pub mod zip_container;

use crate::board::Board;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ParseError {
    #[error("I/O error: {0}")]
    Io(String),
    #[error("Invalid or unrecognized format: {0}")]
    UnrecognizedFormat(String),
    #[error("Parse syntax error at line {line}: {message}")]
    SyntaxError { line: usize, message: String },
    #[error("Unexpected error: {0}")]
    Other(String),
    /// The file is encrypted and none of the available keys decrypts it.
    #[error("{format} file is encrypted and no available key decrypts it: enter its key")]
    KeyRequired { format: &'static str },
}

/// Trait implemented by boardview file format decoders.
pub trait FormatParser: Send + Sync {
    /// Format name, e.g. "CAD", "BRD", "FZ".
    fn name(&self) -> &'static str;

    /// File extensions supported (without dot), e.g. ["cad"].
    fn extensions(&self) -> &'static [&'static str];

    /// Quick format signature check on raw bytes.
    fn verify_format(&self, data: &[u8]) -> bool;

    /// Parses the file bytes into a `Board`.
    fn parse(&self, data: &[u8]) -> Result<Board, ParseError>;
}
