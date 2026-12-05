//! Ctrl + Shift + K: a window with RustCord's own log, as it is written.
//!
//! The log still goes to stderr and the log file (see `diagnostics::Tee`);
//! this keeps the last few thousand lines in memory so they can be read while
//! the app is running, without leaving a terminal open.

use crate::app::RustCord;
use crate::style::medium;
use eframe::egui::{self, Color32, FontFamily, FontId, RichText, ScrollArea, TextEdit};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex, OnceLock};

/// How many lines the window keeps.
const MAX_LINES: usize = 4000;

struct Buffer {
    lines: VecDeque<Arc<str>>,
    /// The line being written (a log record may arrive in pieces).
    partial: String,
    version: u64,
}

fn buffer() -> &'static Mutex<Buffer> {
    static BUFFER: OnceLock<Mutex<Buffer>> = OnceLock::new();
    BUFFER.get_or_init(|| Mutex::new(Buffer { lines: VecDeque::new(), partial: String::new(), version: 0 }))
}

/// One write from the log's output (called by `diagnostics::Tee`).
pub fn record(bytes: &[u8]) {
    let text = String::from_utf8_lossy(bytes);
    let Ok(mut b) = buffer().lock() else { return };
    b.partial.push_str(&text);
    while let Some(i) = b.partial.find('\n') {
        let mut line = b.partial[..i].to_string();
        b.partial.drain(..=i);
        // env_logger's colours (when something on stderr is a terminal).
        line = strip_ansi(&line);
        // A few libraries log whole frames or DBus messages: keep a console
        // line readable and the buffer bounded.
        if line.chars().count() > 4000 {
            line = line.chars().take(4000).collect::<String>() + "…";
        }
        b.lines.push_back(Arc::from(line.trim_end_matches('\r')));
        if b.lines.len() > MAX_LINES {
            b.lines.pop_front();
        }
        b.version = b.version.wrapping_add(1);
    }
}

fn strip_ansi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut esc = false;
    for c in s.chars() {
        if esc {
            if c.is_ascii_alphabetic() {
                esc = false;
            }
        } else if c == '\u{1b}' {
            esc = true;
        } else {
            out.push(c);
        }
    }
    out
}

/// The newest lines; `seen` is the version the caller already has.
fn snapshot(seen: &mut u64) -> Option<(Vec<Arc<str>>, u64)> {
    let b = buffer().lock().ok()?;
    if b.version == *seen {
        return None;
    }
    *seen = b.version;
    Some((b.lines.iter().cloned().collect(), b.version))
}

pub fn clear() {
    if let Ok(mut b) = buffer().lock() {
        b.lines.clear();
        b.version = b.version.wrapping_add(1);
    }
}

/// The Console window's state.
pub struct Console {
    pub open: bool,
    filter: String,
    /// Scroll down as new lines arrive.
    follow: bool,
    /// What the window last drew, and the log version it came from.
    lines: Vec<Arc<str>>,
    version: u64,
}

impl Default for Console {
    fn default() -> Self {
        Self { open: false, filter: String::new(), follow: true, lines: Vec::new(), version: 0 }
    }
}

fn mono(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}

fn level_color(line: &str) -> Color32 {
    if line.contains(" ERROR ") {
        Color32::from_rgb(0xf2, 0x3f, 0x43)
    } else if line.contains(" WARN ") {
        Color32::from_rgb(0xf0, 0xb2, 0x32)
    } else if line.contains(" DEBUG ") || line.contains(" TRACE ") {
        Color32::from_rgb(0x94, 0x9c, 0xa8)
    } else {
        Color32::from_rgb(0xdb, 0xde, 0xe1)
    }
}

impl RustCord {
    /// The Console window, while open (Ctrl + Shift + K).
    pub fn console_ui(&mut self, ctx: &egui::Context) {
        if !self.console.open {
            return;
        }
        if let Some((lines, version)) = snapshot(&mut self.console.version) {
            self.console.lines = lines;
            self.console.version = version;
        }
        let t = self.theme.clone();
        let mut open = true;
        let mut clear = false;
        egui::Window::new(RichText::new("RustCord Günlüğü").font(medium(16.0)).color(t.header_primary))
            .id(egui::Id::new("console"))
            .order(egui::Order::Tooltip)
            .open(&mut open)
            .default_size([760.0, 420.0])
            .resizable(true)
            .collapsible(false)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui.button("Temizle").clicked() {
                        clear = true;
                    }
                    ui.checkbox(&mut self.console.follow, "Yeni satırları izle");
                    ui.add_space(8.0);
                    ui.add(TextEdit::singleline(&mut self.console.filter).hint_text("Filtrele…").desired_width(220.0));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let shown = self.console.lines.len();
                        ui.label(RichText::new(format!("{shown} satır")).font(mono(11.0)).color(t.text_muted));
                    });
                });
                ui.add_space(6.0);
                ui.separator();
                let filter = self.console.filter.to_lowercase();
                let lines: Vec<&Arc<str>> = if filter.is_empty() { self.console.lines.iter().collect() } else { self.console.lines.iter().filter(|l| l.to_lowercase().contains(&filter)).collect() };
                ScrollArea::both()
                    .auto_shrink([false, false])
                    .stick_to_bottom(self.console.follow)
                    .show_rows(ui, 15.0, lines.len(), |ui, range| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        for line in &lines[range] {
                            ui.add(egui::Label::new(RichText::new(line.as_ref()).font(mono(11.5)).color(level_color(line))).wrap_mode(egui::TextWrapMode::Extend));
                        }
                    });
            });
        if clear {
            clear_log();
            self.console.lines.clear();
            self.console.version = self.console.version.wrapping_add(1);
        }
        if !open {
            self.console.open = false;
        }
    }
}

fn clear_log() {
    clear();
}
