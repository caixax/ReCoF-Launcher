//! The look: a dark skin after the old Steam client.
//!
//! Flat, solid colours in the olive greys that client was known for,
//! taken down to night; square corners; every face and panel edged with
//! one lit and one shaded line, the light from the top left; gold for
//! what is selected; Tahoma for the text. Nothing here comes from Steam
//! or from the retail game: the colours are written out below, and
//! Tahoma is the copy Windows already has, read at start up
//! ([`crate::brand::install_font`]).

use std::sync::Arc;

use egui::{
    pos2, vec2, Color32, CornerRadius, FontFamily, FontId, Galley, Painter, Rect, Response, Sense,
    Shape, Stroke, Ui, Vec2, Visuals,
};

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

/// The line around the window.
pub const OUTLINE: Color32 = rgb(0x0d, 0x0f, 0x0b);

/// The window: the frame, the title bar and the status bar.
pub const WINDOW: Color32 = rgb(0x2a, 0x30, 0x26);

/// The panel a page is drawn on.
pub const BACKGROUND: Color32 = rgb(0x22, 0x27, 0x1e);

/// Group boxes and the panel under the banner.
pub const SURFACE: Color32 = rgb(0x1e, 0x22, 0x19);

/// A button's face.
pub const SURFACE_RAISED: Color32 = rgb(0x34, 0x3b, 0x2e);

/// The sheet under a row of tabs, and the tab that is open.
pub const SHEET: Color32 = rgb(0x2a, 0x30, 0x26);

/// Sunken wells: the sidebar, a text field, a list.
pub const WELL: Color32 = rgb(0x17, 0x1a, 0x13);

/// The strip of figures on the main screen.
pub const INSET: Color32 = rgb(0x1a, 0x1e, 0x16);

/// Hairlines and separators.
pub const BORDER: Color32 = rgb(0x0f, 0x11, 0x0d);

/// The lit edge of a bevel.
pub const LIGHT: Color32 = rgb(0x5a, 0x63, 0x52);

/// The shaded edge of a bevel.
pub const SHADOW: Color32 = rgb(0x0a, 0x0c, 0x08);

/// Body text.
pub const TEXT: Color32 = rgb(0xd8, 0xde, 0xd3);

/// Captions, help text, anything secondary.
pub const TEXT_DIM: Color32 = rgb(0x9a, 0xa3, 0x8f);

/// The small capitals over a figure.
pub const LABEL: Color32 = rgb(0xa9, 0xb1, 0x9e);

/// What is selected: the page in the sidebar, the open tab.
pub const TEXT_SELECTED: Color32 = rgb(0xc4, 0xb5, 0x50);

/// The accent for bars and selections: the same gold, darker.
pub const ACCENT: Color32 = rgb(0x7a, 0x6f, 0x28);

/// The accent when a control is hovered.
pub const ACCENT_HOVER: Color32 = rgb(0x95, 0x88, 0x31);

/// Dried blood: the play button and the line under the wordmark.
pub const BLOOD: Color32 = rgb(0x8f, 0x23, 0x24);

/// Something went well.
pub const GOOD: Color32 = rgb(0x8d, 0xb2, 0x55);

/// Something is worth reading but is not a failure.
pub const WARN: Color32 = rgb(0xc8, 0x9c, 0x3c);

/// Something failed.
pub const BAD: Color32 = rgb(0xc4, 0x4a, 0x3f);

/// A face: its colour and the two edges of its bevel.
#[derive(Debug, Clone, Copy)]
pub struct Face {
    pub fill: Color32,
    pub light: Color32,
    pub dark: Color32,
}

/// A button at rest.
pub const BUTTON: Face = Face {
    fill: SURFACE_RAISED,
    light: LIGHT,
    dark: SHADOW,
};

/// A button under the pointer.
pub const BUTTON_HOVER: Face = Face {
    fill: rgb(0x3e, 0x46, 0x37),
    light: rgb(0x6a, 0x74, 0x61),
    dark: SHADOW,
};

/// A button held down, or the page that is open: the bevel turns in.
pub const BUTTON_DOWN: Face = Face {
    fill: rgb(0x1c, 0x20, 0x18),
    light: SHADOW,
    dark: rgb(0x4a, 0x52, 0x43),
};

/// A button that cannot be pressed.
pub const BUTTON_OFF: Face = Face {
    fill: rgb(0x2b, 0x31, 0x27),
    light: rgb(0x40, 0x47, 0x3a),
    dark: rgb(0x12, 0x14, 0x0f),
};

/// The play button and the other buttons a screen is built around.
pub const PRIMARY: Face = Face {
    fill: rgb(0x6a, 0x1e, 0x19),
    light: rgb(0x9a, 0x40, 0x36),
    dark: rgb(0x25, 0x06, 0x04),
};

pub const PRIMARY_HOVER: Face = Face {
    fill: rgb(0x7d, 0x26, 0x1f),
    light: rgb(0xae, 0x4c, 0x41),
    dark: rgb(0x25, 0x06, 0x04),
};

pub const PRIMARY_DOWN: Face = Face {
    fill: rgb(0x56, 0x17, 0x13),
    light: rgb(0x25, 0x06, 0x04),
    dark: rgb(0x8a, 0x36, 0x2d),
};

/// The family Tahoma Bold is registered under, falling back to the
/// regular face where Windows has no Tahoma.
pub const BOLD: &str = "bold";

/// A font in the bold family.
pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(BOLD.into()))
}

/// A font in the regular family.
pub fn regular(size: f32) -> FontId {
    FontId::proportional(size)
}

/// Applies the theme to a context. Called once at start up.
pub fn apply(ctx: &egui::Context) {
    let mut visuals = Visuals::dark();

    visuals.panel_fill = BACKGROUND;
    visuals.window_fill = WINDOW;
    visuals.extreme_bg_color = WELL;
    visuals.faint_bg_color = INSET;
    visuals.code_bg_color = WELL;
    visuals.override_text_color = Some(TEXT);
    visuals.hyperlink_color = TEXT_SELECTED;
    visuals.weak_text_color = Some(TEXT_DIM);

    visuals.window_stroke = Stroke::new(1.0, LIGHT);
    visuals.window_corner_radius = CornerRadius::ZERO;
    visuals.menu_corner_radius = CornerRadius::ZERO;
    visuals.window_shadow = egui::Shadow {
        offset: [3, 3],
        blur: 0,
        spread: 0,
        color: Color32::from_black_alpha(150),
    };
    visuals.popup_shadow = egui::Shadow {
        offset: [2, 2],
        blur: 0,
        spread: 0,
        color: Color32::from_black_alpha(150),
    };
    visuals.handle_shape = egui::style::HandleShape::Rect { aspect_ratio: 0.55 };
    visuals.slider_trailing_fill = true;

    let square = CornerRadius::ZERO;
    let widgets = &mut visuals.widgets;
    widgets.noninteractive.bg_fill = SURFACE;
    widgets.noninteractive.weak_bg_fill = SURFACE;
    widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT_DIM);
    widgets.noninteractive.corner_radius = square;

    widgets.inactive.bg_fill = SURFACE_RAISED;
    widgets.inactive.weak_bg_fill = SURFACE_RAISED;
    widgets.inactive.bg_stroke = Stroke::new(1.0, SHADOW);
    widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT);
    widgets.inactive.corner_radius = square;
    widgets.inactive.expansion = 0.0;

    widgets.hovered.bg_fill = BUTTON_HOVER.fill;
    widgets.hovered.weak_bg_fill = BUTTON_HOVER.fill;
    widgets.hovered.bg_stroke = Stroke::new(1.0, LIGHT);
    widgets.hovered.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    widgets.hovered.corner_radius = square;
    widgets.hovered.expansion = 0.0;

    widgets.active.bg_fill = BUTTON_DOWN.fill;
    widgets.active.weak_bg_fill = BUTTON_DOWN.fill;
    widgets.active.bg_stroke = Stroke::new(1.0, SHADOW);
    widgets.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    widgets.active.corner_radius = square;
    widgets.active.expansion = 0.0;

    widgets.open.bg_fill = BUTTON_DOWN.fill;
    widgets.open.weak_bg_fill = BUTTON_DOWN.fill;
    widgets.open.bg_stroke = Stroke::new(1.0, SHADOW);
    widgets.open.fg_stroke = Stroke::new(1.0, TEXT);
    widgets.open.corner_radius = square;

    visuals.selection.bg_fill = ACCENT;
    visuals.selection.stroke = Stroke::new(1.0, TEXT_SELECTED);

    ctx.set_visuals(visuals);

    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = vec2(8.0, 8.0);
        style.spacing.button_padding = vec2(12.0, 5.0);
        style.spacing.window_margin = egui::Margin::same(14);
        style.spacing.menu_margin = egui::Margin::same(3);
        style.spacing.interact_size.y = 24.0;
        style.spacing.icon_width = 15.0;
        style.spacing.icon_width_inner = 9.0;

        use egui::TextStyle;
        style
            .text_styles
            .insert(TextStyle::Body, FontId::proportional(13.0));
        style
            .text_styles
            .insert(TextStyle::Button, FontId::proportional(13.0));
        style
            .text_styles
            .insert(TextStyle::Small, FontId::proportional(11.0));
        style.text_styles.insert(
            TextStyle::Heading,
            FontId::new(18.0, FontFamily::Name(BOLD.into())),
        );
        style
            .text_styles
            .insert(TextStyle::Monospace, FontId::monospace(12.0));
    });
}

/// A horizontal gradient; only the banner's shade uses one.
pub fn hgradient(rect: Rect, left: Color32, right: Color32) -> Shape {
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), left);
    mesh.colored_vertex(rect.right_top(), right);
    mesh.colored_vertex(rect.left_bottom(), left);
    mesh.colored_vertex(rect.right_bottom(), right);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 3, 2);
    Shape::mesh(mesh)
}

/// The four one point edges of a rectangle: `light` on the top and left,
/// `dark` on the bottom and right.
pub fn edges(rect: Rect, light: Color32, dark: Color32) -> [Shape; 4] {
    [
        Shape::rect_filled(
            Rect::from_min_max(rect.left_top(), pos2(rect.right(), rect.top() + 1.0)),
            0.0,
            light,
        ),
        Shape::rect_filled(
            Rect::from_min_max(rect.left_top(), pos2(rect.left() + 1.0, rect.bottom())),
            0.0,
            light,
        ),
        Shape::rect_filled(
            Rect::from_min_max(pos2(rect.left(), rect.bottom() - 1.0), rect.right_bottom()),
            0.0,
            dark,
        ),
        Shape::rect_filled(
            Rect::from_min_max(pos2(rect.right() - 1.0, rect.top()), rect.right_bottom()),
            0.0,
            dark,
        ),
    ]
}

/// A raised face: solid, lit at the top and left.
pub fn raised(rect: Rect, face: &Face) -> Vec<Shape> {
    let mut shapes = vec![Shape::rect_filled(rect, 0.0, face.fill)];
    shapes.extend(edges(rect, face.light, face.dark));
    shapes
}

/// A panel sunk into what is around it: shaded at the top and left, lit
/// at the bottom and right.
pub fn sunken(rect: Rect, fill: Color32) -> Vec<Shape> {
    let mut shapes = vec![Shape::rect_filled(rect, 0.0, fill)];
    shapes.extend(edges(rect, SHADOW, LIGHT.gamma_multiply(0.85)));
    shapes
}

/// A group box: an etched line around a panel, a dark line with a lit
/// one under it, the way the old dialogs framed a group.
pub fn etched(rect: Rect, fill: Color32) -> Vec<Shape> {
    let outer = Rect::from_min_max(rect.min, rect.max - vec2(1.0, 1.0));
    let inner = Rect::from_min_max(rect.min + vec2(1.0, 1.0), rect.max);
    let mut shapes = vec![Shape::rect_filled(rect, 0.0, fill)];
    shapes.extend(edges(
        inner,
        LIGHT.gamma_multiply(0.7),
        LIGHT.gamma_multiply(0.7),
    ));
    shapes.extend(edges(outer, SHADOW, SHADOW));
    shapes
}

/// Paints shapes now.
pub fn paint(painter: &Painter, shapes: Vec<Shape>) {
    painter.extend(shapes);
}

/// Which face a button shows for how it is being used.
pub fn face_for(response: &Response, primary: bool) -> &'static Face {
    let down = response.is_pointer_button_down_on();
    match (primary, response.enabled(), down, response.hovered()) {
        (_, false, _, _) => &BUTTON_OFF,
        (true, true, true, _) => &PRIMARY_DOWN,
        (true, true, false, true) => &PRIMARY_HOVER,
        (true, true, false, false) => &PRIMARY,
        (false, true, true, _) => &BUTTON_DOWN,
        (false, true, false, true) => &BUTTON_HOVER,
        (false, true, false, false) => &BUTTON,
    }
}

/// A button with a bevelled face. egui lays out the text; the face is
/// drawn under it once its size is known.
pub fn button<'a>(ui: &mut Ui, atoms: impl egui::IntoAtoms<'a>) -> Response {
    let slot = ui.painter().add(Shape::Noop);
    let response = ui.add(
        egui::Button::new(atoms)
            .fill(Color32::TRANSPARENT)
            .stroke(Stroke::NONE)
            .corner_radius(CornerRadius::ZERO),
    );
    let shapes = raised(response.rect, face_for(&response, false));
    ui.painter().set(slot, Shape::Vec(shapes));
    response
}

/// A button that is greyed out when `enabled` is false.
pub fn button_enabled<'a>(ui: &mut Ui, enabled: bool, atoms: impl egui::IntoAtoms<'a>) -> Response {
    ui.add_enabled_ui(enabled, |ui| button(ui, atoms)).inner
}

/// The button a screen is built around, in dried blood.
pub fn primary_button(ui: &mut Ui, text: &str) -> Response {
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), bold(13.0), TEXT);
    let size = vec2((galley.size().x + 40.0).max(140.0), 32.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let painter = ui.painter();
    paint(painter, raised(rect, face_for(&response, true)));
    let colour = if response.enabled() { TEXT } else { TEXT_DIM };
    let nudge = if response.is_pointer_button_down_on() {
        vec2(1.0, 1.0)
    } else {
        Vec2::ZERO
    };
    painter.galley(rect.center() - galley.size() / 2.0 + nudge, galley, colour);
    response
}

/// A box with a tick when it is on, and its label.
pub fn checkbox(ui: &mut Ui, on: &mut bool, text: impl Into<egui::WidgetText>) -> Response {
    const SIDE: f32 = 15.0;
    const GAP: f32 = 7.0;

    let text: egui::WidgetText = text.into();
    let wrap = (ui.available_width() - SIDE - GAP).max(40.0);
    let galley = text.into_galley(
        ui,
        Some(egui::TextWrapMode::Wrap),
        wrap,
        egui::TextStyle::Body,
    );
    let empty = galley.is_empty();
    let width = if empty {
        SIDE
    } else {
        SIDE + GAP + galley.size().x
    };
    let size = vec2(width, galley.size().y.max(SIDE));
    let (rect, mut response) = ui.allocate_exact_size(size, Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }

    let painter = ui.painter();
    let well = Rect::from_min_size(
        pos2(rect.left(), (rect.center().y - SIDE / 2.0).round()),
        Vec2::splat(SIDE),
    );
    tick_box(painter, well, *on, response.hovered(), response.enabled());
    if !empty {
        let colour = if response.enabled() { TEXT } else { TEXT_DIM };
        painter.galley(
            pos2(well.right() + GAP, rect.center().y - galley.size().y / 2.0),
            galley,
            colour,
        );
    }
    response
}

/// Only the box, for a row that has its label elsewhere.
pub fn tick(ui: &mut Ui, on: &mut bool) -> Response {
    let (rect, mut response) = ui.allocate_exact_size(Vec2::splat(15.0), Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    tick_box(
        ui.painter(),
        rect,
        *on,
        response.hovered(),
        response.enabled(),
    );
    response
}

fn tick_box(painter: &Painter, rect: Rect, on: bool, hovered: bool, enabled: bool) {
    let fill = if hovered { rgb(0x24, 0x29, 0x20) } else { WELL };
    paint(painter, sunken(rect, fill));
    if on {
        let colour = if enabled { TEXT } else { TEXT_DIM };
        let inner = rect.shrink(3.5);
        painter.add(Shape::line(
            vec![
                pos2(inner.left(), inner.center().y),
                pos2(inner.left() + inner.width() * 0.38, inner.bottom()),
                pos2(inner.right(), inner.top()),
            ],
            Stroke::new(2.0, colour),
        ));
    }
}

/// A row of tabs over a sheet, the way the old property pages were
/// drawn: the open tab is the colour of the sheet and runs into it.
/// Returns the tab clicked, if any.
pub fn tabbed(
    ui: &mut Ui,
    labels: &[String],
    selected: usize,
    fill_height: bool,
    add: impl FnOnce(&mut Ui),
) -> Option<usize> {
    let mut clicked = None;
    let mut open = None;
    let mut bottom = f32::MIN;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(2.0, 2.0);
        for (index, label) in labels.iter().enumerate() {
            let chosen = index == selected;
            let galley = ui
                .painter()
                .layout_no_wrap(label.clone(), regular(13.0), TEXT);
            let size = vec2(galley.size().x + 24.0, 26.0);
            let (rect, response) = ui.allocate_exact_size(size, Sense::click());
            bottom = bottom.max(rect.bottom());
            let painter = ui.painter();
            if chosen {
                open = Some(rect);
                // Open: the sheet's colour, lit on the top and left and
                // shaded on the right, with no line along the bottom.
                painter.rect_filled(rect, 0.0, SHEET);
                painter.extend(edges(
                    Rect::from_min_max(rect.min, rect.max + vec2(0.0, 2.0)),
                    LIGHT,
                    SHADOW,
                ));
            } else {
                let tab = Rect::from_min_max(rect.min + vec2(0.0, 3.0), rect.max);
                let fill = if response.hovered() {
                    rgb(0x26, 0x2b, 0x21)
                } else {
                    rgb(0x1d, 0x21, 0x19)
                };
                painter.rect_filled(tab, 0.0, fill);
                painter.extend(edges(
                    Rect::from_min_max(tab.min, tab.max + vec2(0.0, 2.0)),
                    LIGHT.gamma_multiply(0.7),
                    SHADOW,
                ));
            }
            let colour = if chosen { TEXT_SELECTED } else { TEXT_DIM };
            let lift = if chosen { 0.0 } else { 1.5 };
            painter.galley(
                rect.center() - galley.size() / 2.0 + vec2(0.0, lift),
                galley,
                colour,
            );
            if response.clicked() {
                clicked = Some(index);
            }
        }
    });

    // The sheet starts right under the tabs.
    ui.add_space(-ui.spacing().item_spacing.y);
    let slot = ui.painter().add(Shape::Noop);
    let inner = egui::Frame::new()
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            if fill_height {
                ui.set_min_height(ui.available_height());
            }
            add(ui);
        });
    let sheet = inner.response.rect;
    let mut shapes = vec![Shape::rect_filled(sheet, 0.0, SHEET)];
    shapes.extend(edges(sheet, LIGHT, SHADOW));
    // The open tab runs into the sheet, when it is on the last row.
    if let Some(tab) = open.filter(|tab| (tab.bottom() - bottom).abs() < 1.0) {
        shapes.push(Shape::rect_filled(
            Rect::from_min_max(
                pos2(tab.left() + 1.0, sheet.top()),
                pos2(tab.right() - 1.0, sheet.top() + 1.0),
            ),
            0.0,
            SHEET,
        ));
    }
    ui.painter().set(slot, Shape::Vec(shapes));
    clicked
}

/// Text laid out on one line with room between the letters.
pub fn spaced(
    painter: &Painter,
    text: &str,
    font: FontId,
    color: Color32,
    spacing: f32,
) -> Arc<Galley> {
    spaced_cut(painter, text, font, color, spacing, f32::INFINITY)
}

/// Letter spaced text cut to one line of at most `width`.
pub fn spaced_cut(
    painter: &Painter,
    text: &str,
    font: FontId,
    color: Color32,
    spacing: f32,
    width: f32,
) -> Arc<Galley> {
    let mut job = egui::text::LayoutJob::default();
    job.append(
        text,
        0.0,
        egui::TextFormat {
            font_id: font,
            color,
            extra_letter_spacing: spacing,
            ..Default::default()
        },
    );
    job.wrap = egui::text::TextWrapping {
        max_width: width.max(10.0),
        max_rows: 1,
        break_anywhere: true,
        overflow_character: Some('\u{2026}'),
    };
    painter.layout_job(job)
}

/// Text cut to one line of at most `width`, with an ellipsis.
pub fn one_line(
    painter: &Painter,
    text: &str,
    font: FontId,
    color: Color32,
    width: f32,
) -> Arc<Galley> {
    spaced_cut(painter, text, font, color, 0.0, width)
}

/// A page's title, with what it is for under it and a groove under both.
pub fn page_title(ui: &mut Ui, title: &str, subtitle: Option<&str>) {
    ui.label(egui::RichText::new(title).font(bold(20.0)).color(TEXT));
    if let Some(subtitle) = subtitle.filter(|text| !text.is_empty()) {
        ui.add_space(-6.0);
        ui.label(egui::RichText::new(subtitle).size(12.5).color(TEXT_DIM));
    }
    rule(ui);
}

/// A heading, for the screens before anything is installed.
pub fn heading(ui: &mut Ui, text: &str) {
    page_title(ui, text, None);
}

/// Secondary text under a label or a heading.
pub fn help(ui: &mut Ui, text: &str) {
    ui.label(egui::RichText::new(text).size(12.5).color(TEXT_DIM));
}

/// A line of body text that wraps.
pub fn body(ui: &mut Ui, text: &str) {
    ui.label(egui::RichText::new(text).size(13.0).color(TEXT));
}

/// A groove across the page: a dark line over a lit one.
pub fn rule(ui: &mut Ui) {
    ui.add_space(2.0);
    let available = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(available, 2.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(
        Rect::from_min_size(rect.min, vec2(rect.width(), 1.0)),
        0.0,
        SHADOW,
    );
    painter.rect_filled(
        Rect::from_min_size(rect.min + vec2(0.0, 1.0), vec2(rect.width(), 1.0)),
        0.0,
        LIGHT.gamma_multiply(0.6),
    );
    ui.add_space(4.0);
}

/// A group box as wide as the page, for related things.
pub fn card<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let slot = ui.painter().add(Shape::Noop);
    let inner = egui::Frame::new()
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            add(ui)
        });
    ui.painter()
        .set(slot, Shape::Vec(etched(inner.response.rect, SURFACE)));
    inner.inner
}

/// Colour for a status line, by how bad it is.
pub fn status_color(level: Level) -> Color32 {
    match level {
        Level::Good => GOOD,
        Level::Info => TEXT_DIM,
        Level::Warn => WARN,
        Level::Bad => BAD,
    }
}

/// How loud a status line should be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Good,
    Info,
    Warn,
    Bad,
}

#[cfg(test)]
mod tests {
    use super::*;

    const GROUNDS: [Color32; 6] = [BACKGROUND, SURFACE, SHEET, INSET, WELL, WINDOW];

    /// Text on every ground has to be readable. The threshold is the WCAG
    /// AA ratio for body text.
    #[test]
    fn body_text_has_enough_contrast() {
        for ground in GROUNDS {
            assert!(
                contrast(TEXT, ground) >= 4.5,
                "body text on {ground:?} is {:.2}:1",
                contrast(TEXT, ground)
            );
        }
    }

    /// Help text is smaller but still has to be legible.
    #[test]
    fn dim_text_is_still_legible() {
        for ground in GROUNDS {
            assert!(
                contrast(TEXT_DIM, ground) >= 4.5,
                "dim text on {ground:?} is {:.2}:1",
                contrast(TEXT_DIM, ground)
            );
        }
    }

    #[test]
    fn text_on_the_buttons_is_readable() {
        for face in [
            BUTTON,
            BUTTON_HOVER,
            BUTTON_DOWN,
            PRIMARY,
            PRIMARY_HOVER,
            PRIMARY_DOWN,
        ] {
            assert!(
                contrast(TEXT, face.fill) >= 4.5,
                "button text is {:.2}:1",
                contrast(TEXT, face.fill)
            );
        }
        assert!(contrast(TEXT_SELECTED, BUTTON_DOWN.fill) >= 4.5);
        assert!(contrast(TEXT_SELECTED, SHEET) >= 4.5);
        assert!(contrast(TEXT_DIM, BUTTON_OFF.fill) >= 3.0);
    }

    #[test]
    fn white_on_the_accent_is_readable_for_selections() {
        assert!(
            contrast(Color32::WHITE, ACCENT) >= 4.5,
            "text on the accent is {:.2}:1",
            contrast(Color32::WHITE, ACCENT)
        );
    }

    #[test]
    fn the_status_colours_are_distinguishable_from_the_background() {
        for colour in [GOOD, WARN, BAD] {
            assert!(
                contrast(colour, SURFACE) >= 3.0,
                "{colour:?} on a card is {:.2}:1",
                contrast(colour, SURFACE)
            );
        }
    }

    #[test]
    fn every_level_maps_to_a_colour() {
        for level in [Level::Good, Level::Info, Level::Warn, Level::Bad] {
            let _ = status_color(level);
        }
    }

    /// WCAG relative luminance.
    fn luminance(colour: Color32) -> f32 {
        fn channel(value: u8) -> f32 {
            let value = value as f32 / 255.0;
            if value <= 0.03928 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        }
        0.2126 * channel(colour.r()) + 0.7152 * channel(colour.g()) + 0.0722 * channel(colour.b())
    }

    fn contrast(foreground: Color32, background: Color32) -> f32 {
        let (a, b) = (luminance(foreground), luminance(background));
        let (lighter, darker) = if a > b { (a, b) } else { (b, a) };
        (lighter + 0.05) / (darker + 0.05)
    }
}
