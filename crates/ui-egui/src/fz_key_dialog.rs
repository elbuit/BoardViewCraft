//! Dialog asking for the RC6 key of an encrypted `.fz` board that the built-in keys do not open.

use std::path::PathBuf;

use bvc_core::parser::fz::{parse_key_text, FzKey};
use eframe::egui::{self, RichText, TextEdit, Window};

use crate::i18n::{self, Language};
use crate::theme::Tokens;

/// The board file waiting for a key, so it can be reopened once the key is entered.
#[derive(Debug, Clone)]
pub struct PendingKeyedFile {
    pub filename: String,
    pub data: Vec<u8>,
    /// Set when the file was opened from disk: reopening it then also updates recent files.
    pub path: Option<PathBuf>,
}

/// Why the dialog shows an error under the key field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyError {
    /// The text is not 44 hexadecimal words with the FZ key parity.
    Invalid,
    /// The key is well formed but does not decrypt this file.
    WrongKey,
}

#[derive(Debug, Default)]
pub struct FzKeyDialog {
    pub pending: Option<PendingKeyedFile>,
    pub text: String,
    pub error: Option<KeyError>,
}

impl FzKeyDialog {
    pub fn is_open(&self) -> bool {
        self.pending.is_some()
    }

    /// Opens the dialog for `file`. `error` is `WrongKey` when a key the user just entered failed.
    pub fn open(&mut self, file: PendingKeyedFile, error: Option<KeyError>) {
        self.pending = Some(file);
        self.error = error;
    }

    pub fn close(&mut self) {
        self.pending = None;
        self.error = None;
    }

    /// Validates the typed key. On success returns it and takes the pending file out of the dialog.
    pub fn submit(&mut self) -> Option<(FzKey, PendingKeyedFile)> {
        match parse_key_text(&self.text) {
            Ok(key) => {
                let file = self.pending.take()?;
                self.error = None;
                Some((key, file))
            }
            Err(_) => {
                self.error = Some(KeyError::Invalid);
                None
            }
        }
    }

    /// Draws the dialog. Returns the key and file to reopen when the user submits a valid key.
    pub fn show(&mut self, ctx: &egui::Context, tokens: &Tokens, lang: Language) -> Option<(FzKey, PendingKeyedFile)> {
        let file_name = self.pending.as_ref()?.filename.clone();
        let mut submit = false;
        let mut cancel = ctx.input(|i| i.key_pressed(egui::Key::Escape));

        Window::new(RichText::new(format!("🔑 {}", i18n::tr(lang, "fz_key.title"))).strong().color(tokens.accent()))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_max_width(460.0);
                ui.label(RichText::new(&file_name).italics().color(tokens.accent()));
                ui.add_space(4.0);
                ui.label(i18n::tr(lang, "fz_key.prompt"));
                ui.add_space(6.0);
                ui.add(
                    TextEdit::multiline(&mut self.text)
                        .font(egui::TextStyle::Monospace)
                        .desired_rows(6)
                        .desired_width(440.0)
                        .hint_text("0x12345678, 0x9abcdef0, …"),
                );
                if let Some(error) = self.error {
                    let key = match error {
                        KeyError::Invalid => "fz_key.invalid",
                        KeyError::WrongKey => "fz_key.wrong_key",
                    };
                    ui.label(RichText::new(i18n::tr(lang, key)).color(ui.visuals().error_fg_color));
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button(i18n::tr(lang, "fz_key.cancel")).clicked() {
                        cancel = true;
                    }
                    if ui.button(RichText::new(i18n::tr(lang, "fz_key.open")).strong()).clicked() {
                        submit = true;
                    }
                });
            });

        if submit {
            return self.submit();
        }
        if cancel {
            self.close();
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bvc_core::parser::fz::DEFAULT_FZ_KEY;

    fn file() -> PendingKeyedFile {
        PendingKeyedFile { filename: "board.fz".into(), data: vec![1, 2, 3], path: None }
    }

    #[test]
    fn invalid_text_keeps_the_dialog_open_with_an_error() {
        let mut dialog = FzKeyDialog::default();
        dialog.open(file(), None);
        dialog.text = "0x1 0x2".into();
        assert!(dialog.submit().is_none());
        assert!(dialog.is_open());
        assert_eq!(dialog.error, Some(KeyError::Invalid));
    }

    #[test]
    fn valid_key_returns_key_and_file_and_closes() {
        let mut dialog = FzKeyDialog::default();
        dialog.open(file(), Some(KeyError::WrongKey));
        dialog.text = DEFAULT_FZ_KEY.iter().map(|w| format!("{w:08X}")).collect::<Vec<_>>().join(" ");
        let (key, pending) = dialog.submit().expect("valid key");
        assert_eq!(key, DEFAULT_FZ_KEY);
        assert_eq!(pending.filename, "board.fz");
        assert!(!dialog.is_open());
        assert_eq!(dialog.error, None);
    }
}
