//! Drawing release notes.
//!
//! The reading is done by [`recof_core::changelog`]; this only turns the
//! blocks into widgets. Links open in the browser only when they are
//! `https`, so a note cannot make the launcher open anything else.

use egui::{Color32, RichText, Stroke};
use recof_core::changelog::{self, Alert, Block, Span};

use crate::app::App;
use crate::theme;

/// Size of body text in the notes.
const BODY_SIZE: f32 = 13.0;

/// Draws release notes.
pub fn show(app: &App, ui: &mut egui::Ui, body: &str) {
    for (index, block) in changelog::parse(body).iter().enumerate() {
        if index > 0 {
            ui.add_space(4.0);
        }
        draw_block(app, ui, block);
    }
}

fn draw_block(app: &App, ui: &mut egui::Ui, block: &Block) {
    match block {
        Block::Heading { level, spans } => {
            ui.add_space(4.0);
            let size = if *level <= 2 { 15.5 } else { 14.0 };
            ui.label(
                RichText::new(changelog::plain_text(spans))
                    .size(size)
                    .strong()
                    .color(theme::TEXT),
            );
        }
        Block::Paragraph(spans) => line(ui, spans),
        Block::Item {
            depth,
            number,
            spans,
        } => {
            ui.horizontal_top(|ui| {
                ui.add_space(4.0 + 16.0 * *depth as f32);
                let marker = match number {
                    Some(number) => format!("{number}."),
                    None => "\u{2022}".to_owned(),
                };
                ui.label(RichText::new(marker).size(BODY_SIZE).color(theme::TEXT_DIM));
                ui.vertical(|ui| line(ui, spans));
            });
        }
        Block::Quote { alert, paragraphs } => {
            let color = alert.map(alert_color).unwrap_or(theme::BORDER);
            egui::Frame::new()
                .fill(theme::SURFACE_RAISED)
                .stroke(Stroke::new(1.0, color))
                .corner_radius(egui::CornerRadius::same(3))
                .inner_margin(egui::Margin::same(8))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    if let Some(alert) = alert {
                        ui.label(
                            RichText::new(app.t(alert.message_id()))
                                .size(BODY_SIZE)
                                .strong()
                                .color(color),
                        );
                    }
                    for spans in paragraphs {
                        line(ui, spans);
                    }
                });
        }
        Block::Table { header, rows } => table(ui, header, rows),
        Block::Code(code) => {
            egui::Frame::new()
                .fill(theme::BACKGROUND)
                .inner_margin(egui::Margin::same(6))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new(code)
                            .monospace()
                            .size(12.0)
                            .color(theme::TEXT),
                    );
                });
        }
        Block::Rule => {
            ui.separator();
        }
    }
}

/// Gap between the columns of a table.
const COLUMN_GAP: f32 = 12.0;

/// A table laid out by hand rather than with `egui::Grid`, whose cells
/// take their width from the frame before: text that wraps in a cell then
/// squeezed its column and the rows ran into each other. Each column but
/// the last is as wide as its widest cell, up to a share of the room; the
/// last takes the rest. Every cell wraps inside its own width and a row is
/// as tall as its tallest cell.
fn table(ui: &mut egui::Ui, header: &[Vec<Span>], rows: &[Vec<Vec<Span>>]) {
    let columns = rows
        .iter()
        .map(Vec::len)
        .chain(std::iter::once(header.len()))
        .max()
        .unwrap_or(0);
    if columns == 0 {
        return;
    }

    let room = ui.available_width();
    let mut widths = vec![0.0_f32; columns];
    for (column, cell) in header.iter().enumerate() {
        widths[column] = widths[column].max(natural_width(ui, cell, true));
    }
    for row in rows {
        for (column, cell) in row.iter().enumerate() {
            widths[column] = widths[column].max(natural_width(ui, cell, false));
        }
    }
    let gaps = COLUMN_GAP * (columns - 1) as f32;
    if columns > 1 {
        let cap = (room * 0.45) / (columns - 1) as f32;
        for width in widths.iter_mut().take(columns - 1) {
            *width = width.min(cap).max(40.0);
        }
    }
    let leading: f32 = widths.iter().take(columns - 1).sum();
    widths[columns - 1] = (room - leading - gaps).max(80.0);

    let draw_row = |ui: &mut egui::Ui, cells: &[Vec<Span>], strong: bool| {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = COLUMN_GAP;
            for (column, width) in widths.iter().enumerate() {
                ui.allocate_ui_with_layout(
                    egui::vec2(*width, 0.0),
                    egui::Layout::top_down(egui::Align::LEFT),
                    |ui| {
                        ui.set_width(*width);
                        match cells.get(column) {
                            Some(cell) if strong => {
                                ui.label(
                                    RichText::new(changelog::plain_text(cell))
                                        .size(BODY_SIZE)
                                        .strong()
                                        .color(theme::TEXT),
                                );
                            }
                            Some(cell) => line(ui, cell),
                            None => {}
                        }
                    },
                );
            }
        });
    };

    draw_row(ui, header, true);
    for row in rows {
        ui.add_space(2.0);
        ui.separator();
        draw_row(ui, row, false);
    }
}

/// How wide a cell's text is on one line.
fn natural_width(ui: &egui::Ui, spans: &[Span], strong: bool) -> f32 {
    let mut width = 0.0;
    for span in spans {
        let (text, font) = match span {
            Span::Code(text) => (text.as_str(), egui::FontId::monospace(BODY_SIZE - 0.5)),
            Span::Text(text) | Span::Bold(text) => {
                (text.as_str(), egui::FontId::proportional(BODY_SIZE))
            }
            Span::Link { text, .. } => (text.as_str(), egui::FontId::proportional(BODY_SIZE)),
        };
        let galley = ui
            .painter()
            .layout_no_wrap(text.to_owned(), font, theme::TEXT);
        // Code spans have a little frame around them; bold runs wider.
        let extra = match span {
            Span::Code(_) => 6.0,
            _ if strong => text.len() as f32 * 0.4,
            _ => 0.0,
        };
        width += galley.size().x + extra;
    }
    width + 2.0
}

/// One line of inline text, wrapping as needed.
fn line(ui: &mut egui::Ui, spans: &[Span]) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for span in spans {
            match span {
                Span::Text(text) => {
                    ui.label(RichText::new(text).size(BODY_SIZE).color(theme::TEXT_DIM));
                }
                Span::Bold(text) => {
                    ui.label(
                        RichText::new(text)
                            .size(BODY_SIZE)
                            .strong()
                            .color(theme::TEXT),
                    );
                }
                Span::Code(text) => {
                    ui.label(RichText::new(text).size(BODY_SIZE - 0.5).code());
                }
                Span::Link { text, url } if url.starts_with("https://") => {
                    ui.hyperlink_to(RichText::new(text).size(BODY_SIZE), url);
                }
                Span::Link { text, .. } => {
                    ui.label(RichText::new(text).size(BODY_SIZE).color(theme::TEXT_DIM));
                }
            }
        }
    });
}

fn alert_color(alert: Alert) -> Color32 {
    match alert {
        Alert::Note | Alert::Tip => theme::GOOD,
        Alert::Important | Alert::Warning => theme::WARN,
        Alert::Caution => theme::BAD,
    }
}
