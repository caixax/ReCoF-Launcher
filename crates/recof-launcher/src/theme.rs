//! The look: a dark skin in the manner of the old Steam client.
//!
//! Square corners, bevelled faces lit from the top left, panels sunk
//! into the window, a fine texture over the metal and Tahoma for the
//! text. Nothing here comes from the retail game or from Steam: no
//! art, no colours sampled from them, no fonts taken out of them. The
//! faces, the bevels and the texture are drawn, and Tahoma is the copy
//! Windows already has, read at start up ([`crate::brand::install_font`]).

use std::sync::Arc;

use egui::{
    pos2, vec2, Color32, CornerRadius, FontFamily, FontId, Galley, Id, Mesh, Painter, Pos2, Rect,
    Response, Sense, Shape, Stroke, TextureHandle, TextureOptions, Ui, Vec2, Visuals,
};

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

/// The line around every face and panel.
pub const OUTLINE: Color32 = rgb(0x0b, 0x0b, 0x0b);

/// The window itself: the frame, the title bar and the status bar.
pub const WINDOW: Color32 = rgb(0x2e, 0x2f, 0x2e);

/// The panel a screen is drawn on.
pub const BACKGROUND: Color32 = rgb(0x29, 0x2a, 0x29);

/// Cards and the panel under the play button, a shade under the page.
pub const SURFACE: Color32 = rgb(0x20, 0x21, 0x20);

/// A button's face.
pub const SURFACE_RAISED: Color32 = rgb(0x33, 0x34, 0x33);

/// Sunken wells: the sidebar, the status box, a text field.
pub const WELL: Color32 = rgb(0x10, 0x11, 0x10);

/// The panels options and figures sit in.
pub const INSET: Color32 = rgb(0x17, 0x18, 0x16);

/// Hairlines and separators.
pub const BORDER: Color32 = rgb(0x0e, 0x0f, 0x0e);

/// The edge of a bevel in shadow.
pub const SHADOW: Color32 = rgb(0x08, 0x08, 0x08);

/// Body text.
pub const TEXT: Color32 = rgb(0xe6, 0xe2, 0xda);

/// Captions, help text, anything secondary.
pub const TEXT_DIM: Color32 = rgb(0xa3, 0xa1, 0x99);

/// The small capitals over a figure.
pub const LABEL: Color32 = rgb(0xb3, 0xb3, 0xab);

/// The text of the page that is showing, in the sidebar and the tabs.
pub const TEXT_SELECTED: Color32 = rgb(0xf1, 0xbc, 0xaa);

/// The accent: dried blood, for bars, selections and the cross in a
/// ticked box.
pub const ACCENT: Color32 = rgb(0x7c, 0x2a, 0x22);

/// The accent when a control is hovered.
pub const ACCENT_HOVER: Color32 = rgb(0x96, 0x33, 0x29);

/// The cross in a ticked box.
pub const CROSS: Color32 = rgb(0xd8, 0x62, 0x52);

/// Something went well.
pub const GOOD: Color32 = rgb(0x7f, 0xb0, 0x6c);

/// Something is worth reading but is not a failure.
pub const WARN: Color32 = rgb(0xc8, 0x9c, 0x3c);

/// Something failed.
pub const BAD: Color32 = rgb(0xc4, 0x4a, 0x3f);

/// A face lit from the top left: a gradient and the two edges.
#[derive(Debug, Clone, Copy)]
pub struct Face {
    pub top: Color32,
    pub bottom: Color32,
    pub light: Color32,
    pub dark: Color32,
}

/// A button at rest.
pub const BUTTON: Face = Face {
    top: rgb(0x3a, 0x3b, 0x3a),
    bottom: rgb(0x2c, 0x2d, 0x2c),
    light: rgb(0x5c, 0x5d, 0x5c),
    dark: rgb(0x14, 0x15, 0x14),
};

/// A button under the pointer.
pub const BUTTON_HOVER: Face = Face {
    top: rgb(0x46, 0x47, 0x46),
    bottom: rgb(0x34, 0x35, 0x34),
    light: rgb(0x6a, 0x6b, 0x6a),
    dark: rgb(0x14, 0x15, 0x14),
};

/// A button held down, or the page that is showing: the bevel turns
/// inward.
pub const BUTTON_DOWN: Face = Face {
    top: rgb(0x12, 0x13, 0x12),
    bottom: rgb(0x16, 0x17, 0x16),
    light: rgb(0x08, 0x08, 0x08),
    dark: rgb(0x3a, 0x3b, 0x3a),
};

/// A button that cannot be pressed: flatter and darker.
pub const BUTTON_OFF: Face = Face {
    top: rgb(0x2a, 0x2b, 0x2a),
    bottom: rgb(0x25, 0x26, 0x25),
    light: rgb(0x3a, 0x3b, 0x3a),
    dark: rgb(0x14, 0x15, 0x14),
};

/// The play button and the other buttons a screen is built around.
pub const PRIMARY: Face = Face {
    top: rgb(0x4a, 0x2b, 0x27),
    bottom: rgb(0x3c, 0x22, 0x1e),
    light: rgb(0x66, 0x49, 0x45),
    dark: rgb(0x22, 0x08, 0x05),
};

pub const PRIMARY_HOVER: Face = Face {
    top: rgb(0x5a, 0x33, 0x2e),
    bottom: rgb(0x48, 0x28, 0x23),
    light: rgb(0x78, 0x55, 0x50),
    dark: rgb(0x22, 0x08, 0x05),
};

pub const PRIMARY_DOWN: Face = Face {
    top: rgb(0x2e, 0x18, 0x15),
    bottom: rgb(0x36, 0x1d, 0x1a),
    light: rgb(0x18, 0x05, 0x03),
    dark: rgb(0x5a, 0x3d, 0x39),
};

/// The title bar.
pub const TITLE: Face = Face {
    top: rgb(0x36, 0x37, 0x36),
    bottom: rgb(0x27, 0x28, 0x27),
    light: rgb(0x4c, 0x4d, 0x4c),
    dark: rgb(0x12, 0x13, 0x12),
};

/// The panel under the play button.
pub const PANEL: Face = Face {
    top: rgb(0x25, 0x26, 0x25),
    bottom: rgb(0x1e, 0x1f, 0x1e),
    light: rgb(0x40, 0x41, 0x40),
    dark: rgb(0x0c, 0x0c, 0x0c),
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

/// Where the texture is kept, and whether it is drawn.
const SKIN_TEXTURE: &str = "recof-skin-texture";
const SKIN_ON: &str = "recof-skin-on";

/// Side of the texture tile.
const SKIN_SIZE: usize = 256;

/// Applies the theme to a context. Called once at start up.
pub fn apply(ctx: &egui::Context) {
    let mut visuals = Visuals::dark();

    visuals.panel_fill = BACKGROUND;
    visuals.window_fill = SURFACE;
    visuals.extreme_bg_color = WELL;
    visuals.faint_bg_color = INSET;
    visuals.code_bg_color = WELL;
    visuals.override_text_color = Some(TEXT);
    visuals.hyperlink_color = TEXT_SELECTED;
    visuals.weak_text_color = Some(TEXT_DIM);

    visuals.window_stroke = Stroke::new(1.0, OUTLINE);
    visuals.window_corner_radius = CornerRadius::ZERO;
    visuals.menu_corner_radius = CornerRadius::ZERO;
    visuals.window_shadow = egui::Shadow {
        offset: [3, 4],
        blur: 10,
        spread: 0,
        color: Color32::from_black_alpha(140),
    };
    visuals.popup_shadow = egui::Shadow {
        offset: [2, 3],
        blur: 6,
        spread: 0,
        color: Color32::from_black_alpha(120),
    };

    let square = CornerRadius::ZERO;
    let widgets = &mut visuals.widgets;
    widgets.noninteractive.bg_fill = SURFACE;
    widgets.noninteractive.weak_bg_fill = SURFACE;
    widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT_DIM);
    widgets.noninteractive.corner_radius = square;

    widgets.inactive.bg_fill = WELL;
    widgets.inactive.weak_bg_fill = SURFACE_RAISED;
    widgets.inactive.bg_stroke = Stroke::new(1.0, OUTLINE);
    widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT);
    widgets.inactive.corner_radius = square;
    widgets.inactive.expansion = 0.0;

    widgets.hovered.bg_fill = rgb(0x1a, 0x1b, 0x1a);
    widgets.hovered.weak_bg_fill = rgb(0x40, 0x41, 0x40);
    widgets.hovered.bg_stroke = Stroke::new(1.0, rgb(0x5a, 0x5b, 0x5a));
    widgets.hovered.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    widgets.hovered.corner_radius = square;
    widgets.hovered.expansion = 0.0;

    widgets.active.bg_fill = WELL;
    widgets.active.weak_bg_fill = rgb(0x1c, 0x1d, 0x1c);
    widgets.active.bg_stroke = Stroke::new(1.0, OUTLINE);
    widgets.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    widgets.active.corner_radius = square;
    widgets.active.expansion = 0.0;

    widgets.open.bg_fill = WELL;
    widgets.open.weak_bg_fill = rgb(0x1c, 0x1d, 0x1c);
    widgets.open.bg_stroke = Stroke::new(1.0, OUTLINE);
    widgets.open.fg_stroke = Stroke::new(1.0, TEXT);
    widgets.open.corner_radius = square;

    visuals.selection.bg_fill = ACCENT;
    visuals.selection.stroke = Stroke::new(1.0, TEXT_SELECTED);

    ctx.set_visuals(visuals);

    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = vec2(8.0, 8.0);
        style.spacing.button_padding = vec2(14.0, 6.0);
        style.spacing.window_margin = egui::Margin::same(16);
        style.spacing.menu_margin = egui::Margin::same(4);
        style.spacing.interact_size.y = 26.0;
        style.spacing.icon_width = 16.0;
        style.spacing.icon_width_inner = 10.0;
        style.visuals.handle_shape = egui::style::HandleShape::Rect { aspect_ratio: 0.55 };
        style.visuals.slider_trailing_fill = true;

        use egui::TextStyle;
        style
            .text_styles
            .insert(TextStyle::Body, FontId::proportional(13.5));
        style
            .text_styles
            .insert(TextStyle::Button, FontId::proportional(13.5));
        style
            .text_styles
            .insert(TextStyle::Small, FontId::proportional(11.0));
        style
            .text_styles
            .insert(TextStyle::Heading, FontId::proportional(20.0));
        style
            .text_styles
            .insert(TextStyle::Monospace, FontId::monospace(12.0));
    });

    let texture = ctx.load_texture("skin", skin_image(), TextureOptions::LINEAR_REPEAT);
    ctx.data_mut(|data| {
        data.insert_temp(Id::unique(SKIN_TEXTURE), texture);
        data.insert_temp(Id::unique(SKIN_ON), true);
    });
}

/// Turns the texture over the metal on or off; the grain setting.
pub fn set_texture(ctx: &egui::Context, on: bool) {
    ctx.data_mut(|data| data.insert_temp(Id::unique(SKIN_ON), on));
}

/// The texture tile: fine noise smeared along the rows, over a slow
/// mottle, so a face reads as worn metal rather than flat grey. Each
/// texel lightens or darkens, so the tile averages to nothing and a
/// face keeps its colour. Deterministic, like the grain.
fn skin_image() -> egui::ColorImage {
    let size = SKIN_SIZE;
    let fine: Vec<f32> = (0..size * size)
        .map(|index| {
            let (x, y) = ((index % size) as u32, (index / size) as u32);
            (hash(x, y) % 1000) as f32 / 500.0 - 1.0
        })
        .collect();

    // The mottle: a coarse grid of values, blended between its points.
    const CELL: usize = 32;
    let coarse = |x: usize, y: usize| {
        let (cx, cy) = ((x / CELL) % (size / CELL), (y / CELL) % (size / CELL));
        (hash(cx as u32 + 977, cy as u32 + 131) % 1000) as f32 / 500.0 - 1.0
    };
    let mottle = |x: usize, y: usize| {
        let (fx, fy) = (
            (x % CELL) as f32 / CELL as f32,
            (y % CELL) as f32 / CELL as f32,
        );
        let a = coarse(x, y);
        let b = coarse(x + CELL, y);
        let c = coarse(x, y + CELL);
        let d = coarse(x + CELL, y + CELL);
        let top = a + (b - a) * fx;
        let bottom = c + (d - c) * fx;
        top + (bottom - top) * fy
    };

    let mut pixels = Vec::with_capacity(size * size);
    for y in 0..size {
        for x in 0..size {
            // Four texels along the row: a little brushed.
            let mut sum = 0.0;
            for dx in 0..4 {
                sum += fine[y * size + (x + dx) % size];
            }
            let value = (sum / 4.0) * 1.3 + mottle(x, y) * 0.35;
            let alpha = (value.abs().min(1.0) * 40.0) as u8;
            pixels.push(if value > 0.0 {
                Color32::from_rgba_premultiplied(alpha, alpha, alpha, alpha)
            } else {
                Color32::from_rgba_premultiplied(0, 0, 0, alpha)
            });
        }
    }
    egui::ColorImage {
        size: [size, size],
        pixels,
        source_size: Vec2::splat(size as f32),
    }
}

/// Integer hash, so the texture is the same on every machine.
fn hash(x: u32, y: u32) -> u32 {
    let mut value = x
        .wrapping_mul(374_761_393)
        .wrapping_add(y.wrapping_mul(668_265_263));
    value = (value ^ (value >> 13)).wrapping_mul(1_274_126_177);
    value ^ (value >> 16)
}

/// The texture over a rectangle, anchored to the window so two panels
/// side by side read as one sheet.
pub fn skin(ctx: &egui::Context, rect: Rect, strength: f32) -> Option<Shape> {
    let on = ctx.data(|data| data.get_temp::<bool>(Id::unique(SKIN_ON)))?;
    if !on || strength <= 0.0 {
        return None;
    }
    let texture = ctx.data(|data| data.get_temp::<TextureHandle>(Id::unique(SKIN_TEXTURE)))?;
    let tile = SKIN_SIZE as f32;
    let uv = Rect::from_min_max(
        (rect.min.to_vec2() / tile).to_pos2(),
        (rect.max.to_vec2() / tile).to_pos2(),
    );
    Some(Shape::image(
        texture.id(),
        rect,
        uv,
        Color32::WHITE.gamma_multiply(strength.min(1.0)),
    ))
}

/// A vertical gradient.
pub fn vgradient(rect: Rect, top: Color32, bottom: Color32) -> Shape {
    let mut mesh = Mesh::default();
    mesh.colored_vertex(rect.left_top(), top);
    mesh.colored_vertex(rect.right_top(), top);
    mesh.colored_vertex(rect.left_bottom(), bottom);
    mesh.colored_vertex(rect.right_bottom(), bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 3, 2);
    Shape::mesh(mesh)
}

/// A horizontal gradient.
pub fn hgradient(rect: Rect, left: Color32, right: Color32) -> Shape {
    let mut mesh = Mesh::default();
    mesh.colored_vertex(rect.left_top(), left);
    mesh.colored_vertex(rect.right_top(), right);
    mesh.colored_vertex(rect.left_bottom(), left);
    mesh.colored_vertex(rect.right_bottom(), right);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 3, 2);
    Shape::mesh(mesh)
}

/// A soft glow: brightest in the middle, gone at the edges.
pub fn glow(rect: Rect, color: Color32) -> Shape {
    const XS: [f32; 5] = [0.0, 0.18, 0.5, 0.82, 1.0];
    const FX: [f32; 5] = [0.0, 0.7, 1.0, 0.7, 0.0];
    const YS: [f32; 3] = [0.0, 0.5, 1.0];
    const FY: [f32; 3] = [0.0, 1.0, 0.0];

    let mut mesh = Mesh::default();
    for (y, fy) in YS.iter().zip(FY) {
        for (x, fx) in XS.iter().zip(FX) {
            mesh.colored_vertex(
                pos2(
                    rect.left() + x * rect.width(),
                    rect.top() + y * rect.height(),
                ),
                color.gamma_multiply(fx * fy),
            );
        }
    }
    for row in 0..2u32 {
        for column in 0..4u32 {
            let a = row * 5 + column;
            mesh.add_triangle(a, a + 1, a + 5);
            mesh.add_triangle(a + 1, a + 6, a + 5);
        }
    }
    Shape::mesh(mesh)
}

/// The four one point edges of a bevel: lit on the top and left, in
/// shadow on the bottom and right.
pub fn edges(rect: Rect, light: Color32, dark: Color32) -> [Shape; 4] {
    let line = 1.0;
    [
        Shape::rect_filled(
            Rect::from_min_max(rect.left_top(), pos2(rect.right(), rect.top() + line)),
            0.0,
            light,
        ),
        Shape::rect_filled(
            Rect::from_min_max(rect.left_top(), pos2(rect.left() + line, rect.bottom())),
            0.0,
            light,
        ),
        Shape::rect_filled(
            Rect::from_min_max(pos2(rect.left(), rect.bottom() - line), rect.right_bottom()),
            0.0,
            dark,
        ),
        Shape::rect_filled(
            Rect::from_min_max(pos2(rect.right() - line, rect.top()), rect.right_bottom()),
            0.0,
            dark,
        ),
    ]
}

/// A raised face: the outline, the gradient, the texture and the bevel.
pub fn raised(ctx: &egui::Context, rect: Rect, face: &Face) -> Vec<Shape> {
    let inner = rect.shrink(1.0);
    let mut shapes = vec![
        Shape::rect_filled(rect, 0.0, OUTLINE),
        vgradient(inner, face.top, face.bottom),
    ];
    shapes.extend(skin(ctx, inner, 0.7));
    shapes.extend(edges(inner, face.light, face.dark));
    shapes
}

/// A panel sunk into what is around it: dark at the top and left edge,
/// lit at the bottom and right.
pub fn sunken(ctx: &egui::Context, rect: Rect, fill: Color32) -> Vec<Shape> {
    let mut shapes = vec![Shape::rect_filled(rect, 0.0, fill)];
    shapes.extend(skin(ctx, rect, 0.45));
    shapes.extend(edges(rect, SHADOW, rgb(0x44, 0x45, 0x44)));
    shapes.extend(edges(
        rect.shrink(1.0),
        Color32::from_black_alpha(110),
        Color32::TRANSPARENT,
    ));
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
    let shapes = raised(ui.ctx(), response.rect, face_for(&response, false));
    ui.painter().set(slot, Shape::Vec(shapes));
    response
}

/// A button that is greyed out when `enabled` is false.
pub fn button_enabled<'a>(ui: &mut Ui, enabled: bool, atoms: impl egui::IntoAtoms<'a>) -> Response {
    ui.add_enabled_ui(enabled, |ui| button(ui, atoms)).inner
}

/// The big button a screen is built around, in dried blood.
pub fn primary_button(ui: &mut Ui, text: &str) -> Response {
    let font = bold(14.0);
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, TEXT);
    let size = vec2((galley.size().x + 48.0).max(160.0), 38.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let painter = ui.painter();
    paint(painter, raised(ui.ctx(), rect, face_for(&response, true)));
    let colour = if response.enabled() { TEXT } else { TEXT_DIM };
    let offset = if response.is_pointer_button_down_on() {
        vec2(1.0, 1.0)
    } else {
        Vec2::ZERO
    };
    let at = rect.center() - galley.size() / 2.0 + offset;
    painter.galley_with_override_text_color(at + vec2(1.0, 1.0), galley.clone(), SHADOW);
    painter.galley_with_override_text_color(at, galley, colour);
    response
}

/// A box with a red cross when it is on, and its label.
pub fn checkbox(ui: &mut Ui, on: &mut bool, text: impl Into<egui::WidgetText>) -> Response {
    const SIDE: f32 = 18.0;
    const GAP: f32 = 8.0;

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
        pos2(rect.left(), rect.center().y - SIDE / 2.0),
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
    let (rect, mut response) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::click());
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

/// A well with a lit lower edge, so an empty box still shows on a dark
/// panel, and the cross when it is on.
fn tick_box(painter: &Painter, rect: Rect, on: bool, hovered: bool, enabled: bool) {
    painter.rect_filled(rect, 0.0, OUTLINE);
    let inner = rect.shrink(1.0);
    let fill = if hovered {
        rgb(0x22, 0x23, 0x22)
    } else {
        rgb(0x16, 0x17, 0x16)
    };
    painter.rect_filled(inner, 0.0, fill);
    painter.extend(edges(rect, rgb(0x05, 0x05, 0x05), rgb(0x5c, 0x5d, 0x5c)));
    painter.extend(edges(
        inner,
        Color32::from_black_alpha(160),
        rgb(0x2a, 0x2b, 0x2a),
    ));
    if on {
        let inner = rect.shrink(4.5);
        let colour = if enabled { CROSS } else { TEXT_DIM };
        let stroke = Stroke::new(2.0, colour);
        painter.line_segment([inner.left_top(), inner.right_bottom()], stroke);
        painter.line_segment([inner.right_top(), inner.left_bottom()], stroke);
    }
}

/// A row of tabs; returns the one clicked.
pub fn tabs(ui: &mut Ui, labels: &[String], selected: usize) -> Option<usize> {
    let mut clicked = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
        for (index, label) in labels.iter().enumerate() {
            let chosen = index == selected;
            let galley = ui
                .painter()
                .layout_no_wrap(label.clone(), regular(13.5), TEXT);
            let size = vec2(galley.size().x + 28.0, 30.0);
            let (rect, response) = ui.allocate_exact_size(size, Sense::click());
            let face = if chosen {
                &BUTTON_DOWN
            } else {
                face_for(&response, false)
            };
            let painter = ui.painter();
            paint(painter, raised(ui.ctx(), rect, face));
            let colour = if chosen { TEXT_SELECTED } else { TEXT };
            painter.galley_with_override_text_color(
                rect.center() - galley.size() / 2.0,
                galley,
                colour,
            );
            if response.clicked() {
                clicked = Some(index);
            }
        }
    });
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
    job.wrap.max_rows = 1;
    painter.layout_job(job)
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
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font, color);
    job.wrap = egui::text::TextWrapping {
        max_width: width.max(10.0),
        max_rows: 1,
        break_anywhere: true,
        overflow_character: Some('\u{2026}'),
    };
    painter.layout_job(job)
}

/// A page's title, large and lit from behind, with a line under it.
pub fn page_title(ui: &mut Ui, title: &str, subtitle: Option<&str>) {
    let painter = ui.painter().clone();
    let galley = painter.layout_no_wrap(title.to_owned(), regular(34.0), TEXT);
    let sub = subtitle.filter(|text| !text.is_empty()).map(|text| {
        painter.layout(
            text.to_owned(),
            regular(13.0),
            TEXT_DIM,
            ui.available_width(),
        )
    });
    let height = galley.size().y + sub.as_ref().map_or(0.0, |sub| sub.size().y + 2.0) + 8.0;
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());

    let at = rect.left_top() + vec2(2.0, 0.0);
    lit_text(&painter, at, galley.clone());

    if let Some(sub) = sub {
        painter.galley(
            pos2(rect.left() + 2.0, at.y + galley.size().y + 2.0),
            sub,
            TEXT_DIM,
        );
    }
    ui.add_space(6.0);
}

/// Text with a glow behind it, the way the titles are drawn.
pub fn lit_text(painter: &Painter, at: Pos2, galley: Arc<Galley>) {
    let size = galley.size();
    painter.add(glow(
        Rect::from_min_size(
            at + vec2(-size.y * 0.6, size.y * 0.12),
            vec2(size.x + size.y * 1.6, size.y * 0.8),
        ),
        Color32::from_white_alpha(20),
    ));
    for (dx, dy) in [
        (-1.5, 0.0),
        (1.5, 0.0),
        (0.0, -1.5),
        (0.0, 1.5),
        (-1.0, -1.0),
        (1.0, 1.0),
        (-1.0, 1.0),
        (1.0, -1.0),
    ] {
        painter.galley_with_override_text_color(
            at + vec2(dx, dy),
            galley.clone(),
            Color32::from_white_alpha(16),
        );
    }
    painter.galley_with_override_text_color(
        at + vec2(1.0, 2.0),
        galley.clone(),
        Color32::from_black_alpha(170),
    );
    painter.galley_with_override_text_color(at, galley, TEXT);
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
    ui.label(egui::RichText::new(text).size(13.5).color(TEXT));
}

/// A groove across the page: a dark line over a lit one.
pub fn rule(ui: &mut Ui) {
    ui.add_space(6.0);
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
        rgb(0x3c, 0x3d, 0x3c),
    );
    ui.add_space(6.0);
}

/// A card: a panel sunk into the page, as wide as the page, for
/// grouping related things.
pub fn card<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    well(ui, false, add)
}

/// A sunken panel. With `fill_height` it reaches the bottom of the page.
pub fn well<R>(ui: &mut Ui, fill_height: bool, add: impl FnOnce(&mut Ui) -> R) -> R {
    let slot = ui.painter().add(Shape::Noop);
    let inner = egui::Frame::new()
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            if fill_height {
                ui.set_min_height(ui.available_height());
            }
            add(ui)
        });
    let shapes = sunken(ui.ctx(), inner.response.rect, INSET);
    ui.painter().set(slot, Shape::Vec(shapes));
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

    /// Text on the background has to be readable. The threshold is the
    /// WCAG AA ratio for body text.
    #[test]
    fn body_text_has_enough_contrast() {
        for background in [BACKGROUND, SURFACE, INSET, WELL, WINDOW] {
            assert!(
                contrast(TEXT, background) >= 4.5,
                "body text on {background:?} is {:.2}:1",
                contrast(TEXT, background)
            );
        }
    }

    /// Help text is smaller but still has to be legible. The AA threshold
    /// for large text is 3:1 and dim text sits between the two.
    #[test]
    fn dim_text_is_still_legible() {
        for background in [BACKGROUND, SURFACE, INSET, WELL, WINDOW] {
            assert!(
                contrast(TEXT_DIM, background) >= 4.5,
                "dim text on {background:?} is {:.2}:1",
                contrast(TEXT_DIM, background)
            );
        }
    }

    #[test]
    fn text_on_the_buttons_is_readable() {
        for face in [BUTTON, BUTTON_HOVER, BUTTON_DOWN, PRIMARY, PRIMARY_HOVER] {
            assert!(
                contrast(TEXT, face.top) >= 4.5,
                "button text is {:.2}:1",
                contrast(TEXT, face.top)
            );
        }
        assert!(contrast(TEXT_SELECTED, BUTTON_DOWN.top) >= 4.5);
        assert!(contrast(TEXT_DIM, BUTTON_OFF.top) >= 3.0);
    }

    #[test]
    fn white_on_the_accent_is_readable_for_bars() {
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

    #[test]
    fn the_texture_averages_to_nothing() {
        // A face keeps its colour under the texture: as much lightens as
        // darkens.
        let image = skin_image();
        let mut light = 0i64;
        let mut dark = 0i64;
        for pixel in &image.pixels {
            if pixel.r() > 0 {
                light += pixel.a() as i64;
            } else {
                dark += pixel.a() as i64;
            }
        }
        let total = (light + dark).max(1);
        let skew = (light - dark).abs() as f64 / total as f64;
        assert!(skew < 0.15, "light {light} dark {dark}");
        assert_eq!(hash(3, 7), hash(3, 7), "the texture must not move");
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
