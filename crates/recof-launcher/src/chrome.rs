//! The window around the screens.
//!
//! The launcher draws its own frame, the way the old dark skins did: a
//! title bar that moves the window and holds the links and the minimise,
//! maximise and close buttons, edges that resize it, a sidebar with the
//! pages, the page in a panel sunk into the window, and a status bar
//! with the last message along the bottom. Windows' own frame is turned
//! off in `main.rs`.

use egui::viewport::ResizeDirection;
use egui::{
    pos2, vec2, Align, CursorIcon, Id, Layout, PointerButton, Rect, Sense, Stroke, Ui, UiBuilder,
    ViewportCommand,
};

use recof_core::consts;

use crate::app::{App, Screen};
use crate::icon::Icon;
use crate::theme;

/// The border the window is resized by.
const FRAME: f32 = 5.0;
const TITLE_HEIGHT: f32 = 40.0;
const STATUS_HEIGHT: f32 = 24.0;
/// Between the panels.
const GAP: f32 = 8.0;
const SIDEBAR: f32 = 200.0;
/// Inside the page's panel.
const MARGIN: f32 = 14.0;

/// Draws the whole window: the frame, the title bar, the sidebar, the
/// page and the status bar.
pub fn window(app: &mut App, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let full = ui.max_rect();
    let maximized = ctx.input(|input| input.viewport().maximized.unwrap_or(false));

    let painter = ui.painter().clone();
    painter.rect_filled(full, 0.0, theme::OUTLINE);
    let sheet = full.shrink(1.0);
    painter.add(theme::vgradient(
        sheet,
        egui::Color32::from_rgb(0x33, 0x34, 0x33),
        theme::WINDOW,
    ));
    painter.extend(theme::skin(&ctx, sheet, 0.65));
    painter.extend(theme::edges(
        sheet,
        egui::Color32::from_rgb(0x4e, 0x4f, 0x4e),
        egui::Color32::from_rgb(0x12, 0x12, 0x12),
    ));

    let inside = full.shrink(if maximized { 1.0 } else { FRAME + 1.0 });
    let title = Rect::from_min_max(
        inside.min,
        pos2(inside.right(), inside.top() + TITLE_HEIGHT),
    );
    let status = Rect::from_min_max(
        pos2(inside.left(), inside.bottom() - STATUS_HEIGHT),
        inside.max,
    );
    let body = Rect::from_min_max(
        pos2(inside.left() + GAP, title.bottom() + GAP),
        pos2(inside.right() - GAP, status.top()),
    );

    title_bar(app, ui, title, maximized);

    let page_rect = if has_sidebar(app.screen) {
        let side = Rect::from_min_max(body.min, pos2(body.left() + SIDEBAR, body.bottom()));
        sidebar(app, ui, side);
        Rect::from_min_max(pos2(side.right() + GAP, body.top()), body.max)
    } else {
        body
    };
    page(app, ui, page_rect);
    status_bar(app, ui, status);

    if !maximized {
        resize_edges(ui, full);
    }
}

/// The first run and the install have no pages to go to yet.
fn has_sidebar(screen: Screen) -> bool {
    matches!(
        screen,
        Screen::Home
            | Screen::LaunchOptions
            | Screen::Achievements
            | Screen::Settings
            | Screen::Maintenance
            | Screen::BugReport
    )
}

/// The page, in a panel sunk into the window.
fn page(app: &mut App, ui: &mut Ui, rect: Rect) {
    theme::paint(
        ui.painter(),
        theme::sunken(ui.ctx(), rect, theme::BACKGROUND),
    );
    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(rect.shrink(MARGIN))
            .layout(Layout::top_down(Align::Min)),
    );
    child.set_clip_rect(rect.shrink(2.0));
    app.draw(&mut child);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum WindowButton {
    Minimize,
    Maximize,
    Close,
}

fn title_bar(app: &mut App, ui: &mut Ui, rect: Rect, maximized: bool) {
    let ctx = ui.ctx().clone();

    // Registered before the buttons, so they sit on top of it.
    let drag = ui.interact(rect, Id::unique("title-bar"), Sense::click_and_drag());
    if drag.double_clicked() {
        ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized));
    } else if drag.drag_started_by(PointerButton::Primary) {
        ctx.send_viewport_cmd(ViewportCommand::StartDrag);
    }

    let painter = ui.painter().clone();
    painter.add(theme::vgradient(
        rect,
        theme::TITLE.top,
        theme::TITLE.bottom,
    ));
    painter.extend(theme::skin(&ctx, rect, 0.7));
    painter.rect_filled(
        Rect::from_min_max(pos2(rect.left(), rect.bottom() - 1.0), rect.right_bottom()),
        0.0,
        theme::SHADOW,
    );

    let name = app.t("app-name").to_uppercase();
    let galley = theme::spaced(&painter, &name, theme::bold(13.0), theme::TEXT, 1.6);
    let at = pos2(rect.left() + 14.0, rect.center().y - galley.size().y / 2.0);
    painter.galley_with_override_text_color(at + vec2(1.0, 1.0), galley.clone(), theme::SHADOW);
    painter.galley_with_override_text_color(at, galley, theme::TEXT);

    let size = vec2(32.0, 26.0);
    let mut right = rect.right() - 8.0;
    for kind in [
        WindowButton::Close,
        WindowButton::Maximize,
        WindowButton::Minimize,
    ] {
        let button =
            Rect::from_min_size(pos2(right - size.x, rect.center().y - size.y / 2.0), size);
        right -= size.x + 4.0;
        let response = ui.interact(button, Id::unique(("window-button", kind)), Sense::click());
        theme::paint(
            &painter,
            theme::raised(&ctx, button, theme::face_for(&response, false)),
        );
        paint_window_glyph(&painter, button, kind, maximized, response.hovered());
        if response.clicked() {
            match kind {
                WindowButton::Minimize => ctx.send_viewport_cmd(ViewportCommand::Minimized(true)),
                WindowButton::Maximize => {
                    ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized))
                }
                WindowButton::Close => ctx.send_viewport_cmd(ViewportCommand::Close),
            }
        }
    }

    // ReCoF's pages, beside the window buttons; each one names itself on
    // hover.
    right -= 12.0;
    let links = [
        (Icon::GitHub, "home-link-github", consts::RECOF_GITHUB_URL),
        (Icon::Globe, "home-link-website", consts::WEBSITE_URL),
        (Icon::Discord, "home-link-discord", consts::DISCORD_URL),
    ];
    for (glyph, key, url) in links.into_iter().rev() {
        let button =
            Rect::from_min_size(pos2(right - 30.0, rect.center().y - 13.0), vec2(30.0, 26.0));
        right -= 32.0;
        let response = ui
            .interact(button, Id::unique(("title-link", key)), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text(app.t(key));
        if response.hovered() {
            theme::paint(
                &painter,
                theme::raised(&ctx, button, theme::face_for(&response, false)),
            );
        }
        let colour = if response.hovered() {
            theme::TEXT
        } else {
            theme::TEXT_DIM
        };
        glyph.paint(&painter, button.shrink2(vec2(8.0, 6.0)), colour);
        if response.clicked() {
            if let Err(error) = recof_platform::open_in_shell(url) {
                log::warn!("{url} could not be opened: {error}");
            }
        }
    }
}

fn paint_window_glyph(
    painter: &egui::Painter,
    rect: Rect,
    kind: WindowButton,
    maximized: bool,
    hovered: bool,
) {
    let colour = if hovered {
        egui::Color32::WHITE
    } else {
        theme::TEXT
    };
    let centre = rect.center();
    match kind {
        WindowButton::Minimize => {
            painter.rect_filled(
                Rect::from_center_size(centre + vec2(0.0, 5.0), vec2(11.0, 2.0)),
                0.0,
                colour,
            );
        }
        WindowButton::Maximize => {
            let stroke = Stroke::new(1.2, colour);
            if maximized {
                let back = Rect::from_center_size(centre + vec2(2.0, -2.0), vec2(9.0, 8.0));
                let front = Rect::from_center_size(centre + vec2(-1.5, 1.5), vec2(9.0, 8.0));
                painter.rect_stroke(back, 0.0, stroke, egui::StrokeKind::Middle);
                painter.rect_filled(front, 0.0, theme::BUTTON.bottom);
                painter.rect_stroke(front, 0.0, stroke, egui::StrokeKind::Middle);
            } else {
                let square = Rect::from_center_size(centre, vec2(12.0, 11.0));
                painter.rect_stroke(square, 0.0, stroke, egui::StrokeKind::Middle);
                painter.rect_filled(
                    Rect::from_min_size(square.min, vec2(square.width(), 2.0)),
                    0.0,
                    colour,
                );
            }
        }
        WindowButton::Close => {
            let colour = if hovered {
                egui::Color32::from_rgb(0xf0, 0x90, 0x80)
            } else {
                egui::Color32::from_rgb(0xc8, 0x85, 0x7a)
            };
            let stroke = Stroke::new(1.6, colour);
            let cross = Rect::from_center_size(centre, vec2(10.0, 10.0));
            painter.line_segment([cross.left_top(), cross.right_bottom()], stroke);
            painter.line_segment([cross.right_top(), cross.left_bottom()], stroke);
        }
    }
}

/// The pages down the left, with the two that do something rather than
/// go somewhere at the bottom.
fn sidebar(app: &mut App, ui: &mut Ui, rect: Rect) {
    theme::paint(ui.painter(), theme::sunken(ui.ctx(), rect, theme::WELL));
    let inner = rect.shrink(8.0);

    let bronze = egui::Color32::from_rgb(0xb3, 0x9a, 0x68);
    let steel = egui::Color32::from_rgb(0xa8, 0xa6, 0xa0);
    let screen_green = egui::Color32::from_rgb(0x8c, 0xa8, 0x90);
    let paper = egui::Color32::from_rgb(0xb8, 0xae, 0x94);

    let pages = [
        (Icon::Desktop, screen_green, "nav-home", Screen::Home),
        (Icon::Sliders, steel, "nav-options", Screen::LaunchOptions),
        (
            Icon::Medal,
            bronze,
            "nav-achievements",
            Screen::Achievements,
        ),
        (Icon::Wrench, steel, "nav-maintain", Screen::Maintenance),
        (Icon::Clipboard, paper, "nav-bug", Screen::BugReport),
    ];
    let mut top = inner.top();
    for (glyph, tint, key, screen) in pages {
        let label = app.t(key);
        let height = nav_height(ui, &label, inner.width());
        let button = Rect::from_min_size(pos2(inner.left(), top), vec2(inner.width(), height));
        top += height + 6.0;
        if nav_button(ui, button, glyph, tint, &label, app.screen == screen).clicked() {
            app.screen = screen;
            // The page shows what the files hold now, not what they held
            // when the launcher started.
            if screen == Screen::Achievements {
                crate::screens::achievements::reload(app);
            }
        }
    }

    let mut bottom = inner.bottom();
    let label = app.t("nav-settings");
    let height = nav_height(ui, &label, inner.width());
    let button = Rect::from_min_max(
        pos2(inner.left(), bottom - height),
        pos2(inner.right(), bottom),
    );
    bottom -= height + 6.0;
    if nav_button(
        ui,
        button,
        Icon::Gear,
        steel,
        &label,
        app.screen == Screen::Settings,
    )
    .clicked()
    {
        app.screen = Screen::Settings;
    }

    let label = app.t("nav-folder");
    let height = nav_height(ui, &label, inner.width());
    let button = Rect::from_min_max(
        pos2(inner.left(), bottom - height),
        pos2(inner.right(), bottom),
    );
    if nav_button(ui, button, Icon::Folder, bronze, &label, false).clicked() {
        if let Some(root) = app.settings.install_path.clone() {
            if let Err(error) = recof_platform::open_in_shell(&root.display().to_string()) {
                log::warn!("the install folder could not be opened: {error}");
            }
        }
    }
}

/// Where the label starts in a sidebar button.
const NAV_TEXT: f32 = 50.0;

fn nav_font() -> egui::FontId {
    theme::regular(14.5)
}

/// A label that does not fit goes onto a second line, and the button
/// grows with it rather than cutting it.
fn nav_height(ui: &Ui, label: &str, width: f32) -> f32 {
    let galley = ui.painter().layout(
        label.to_owned(),
        nav_font(),
        theme::TEXT,
        width - NAV_TEXT - 10.0,
    );
    (galley.size().y + 20.0).max(44.0)
}

fn nav_button(
    ui: &mut Ui,
    rect: Rect,
    glyph: Icon,
    tint: egui::Color32,
    label: &str,
    selected: bool,
) -> egui::Response {
    let response = ui.interact(rect, Id::unique(("nav", label)), Sense::click());
    let ctx = ui.ctx().clone();
    let painter = ui.painter();
    let face = if selected {
        &theme::BUTTON_DOWN
    } else {
        theme::face_for(&response, false)
    };
    theme::paint(painter, theme::raised(&ctx, rect, face));

    let pressed = selected || response.is_pointer_button_down_on();
    let nudge = if pressed {
        vec2(1.0, 1.0)
    } else {
        vec2(0.0, 0.0)
    };

    let icon = Rect::from_center_size(
        pos2(rect.left() + 26.0, rect.center().y) + nudge,
        vec2(22.0, 22.0),
    );
    glyph.paint(
        painter,
        icon.translate(vec2(1.0, 1.0)),
        egui::Color32::from_black_alpha(200),
    );
    let tint = if selected || response.hovered() {
        tint
    } else {
        tint.gamma_multiply(0.85)
    };
    glyph.paint(painter, icon, tint);

    let colour = if selected {
        theme::TEXT_SELECTED
    } else {
        theme::TEXT
    };
    let galley = painter.layout(
        label.to_owned(),
        nav_font(),
        colour,
        rect.width() - NAV_TEXT - 10.0,
    );
    let at = pos2(
        rect.left() + NAV_TEXT,
        rect.center().y - galley.size().y / 2.0,
    ) + nudge;
    painter.galley_with_override_text_color(at + vec2(1.0, 1.0), galley.clone(), theme::SHADOW);
    painter.galley(at, galley, colour);
    response
}

/// The last message on the left, with a cross to clear it, and the
/// launcher's version on the right.
fn status_bar(app: &mut App, ui: &mut Ui, rect: Rect) {
    let painter = ui.painter().clone();
    let version = format!("{} {}", app.t("app-name"), consts::LAUNCHER_VERSION);
    let version = painter.layout_no_wrap(version, theme::regular(12.0), theme::TEXT_DIM);
    painter.galley(
        pos2(
            rect.right() - 12.0 - version.size().x,
            rect.center().y - version.size().y / 2.0,
        ),
        version.clone(),
        theme::TEXT_DIM,
    );
    let room = rect.width() - version.size().x - 70.0;

    let Some(notice) = app.notice.clone() else {
        let line = idle_line(app);
        let galley = theme::one_line(&painter, &line, theme::regular(12.0), theme::TEXT_DIM, room);
        painter.galley(
            pos2(rect.left() + 12.0, rect.center().y - galley.size().y / 2.0),
            galley,
            theme::TEXT_DIM,
        );
        return;
    };

    let close = Rect::from_center_size(pos2(rect.left() + 18.0, rect.center().y), vec2(16.0, 16.0));
    let response = ui
        .interact(close, Id::unique("status-close"), Sense::click())
        .on_hover_text(app.t("button-close"));
    let colour = if response.hovered() {
        theme::TEXT
    } else {
        theme::TEXT_DIM
    };
    let cross = close.shrink(4.5);
    let stroke = Stroke::new(1.4, colour);
    painter.line_segment([cross.left_top(), cross.right_bottom()], stroke);
    painter.line_segment([cross.right_top(), cross.left_bottom()], stroke);
    if response.clicked() {
        app.notice = None;
    }

    let colour = theme::status_color(notice.level);
    let galley = theme::one_line(&painter, &notice.text, theme::regular(12.5), colour, room);
    let text = Rect::from_min_size(
        pos2(close.right() + 8.0, rect.center().y - galley.size().y / 2.0),
        galley.size(),
    );
    painter.galley(text.min, galley, colour);
    // The whole message on hover, for when the line cuts it.
    ui.interact(text, Id::unique("status-text"), Sense::hover())
        .on_hover_text(notice.text);
}

/// The status bar with no message: where the update check stands.
fn idle_line(app: &App) -> String {
    if app.updates.offline {
        app.t("home-offline")
    } else if app.update_checking {
        app.t("home-checking")
    } else if app.update_check_requested && app.updates.recof.is_none() {
        app.t("home-up-to-date")
    } else {
        String::new()
    }
}

/// The edges and corners that resize the window, over everything else.
fn resize_edges(ui: &mut Ui, full: Rect) {
    let edge = FRAME + 1.0;
    let corner = 10.0;
    let (left, right, top, bottom) = (full.left(), full.right(), full.top(), full.bottom());
    let zones = [
        (
            ResizeDirection::North,
            Rect::from_min_max(pos2(left + corner, top), pos2(right - corner, top + edge)),
            CursorIcon::ResizeVertical,
        ),
        (
            ResizeDirection::South,
            Rect::from_min_max(
                pos2(left + corner, bottom - edge),
                pos2(right - corner, bottom),
            ),
            CursorIcon::ResizeVertical,
        ),
        (
            ResizeDirection::West,
            Rect::from_min_max(pos2(left, top + corner), pos2(left + edge, bottom - corner)),
            CursorIcon::ResizeHorizontal,
        ),
        (
            ResizeDirection::East,
            Rect::from_min_max(
                pos2(right - edge, top + corner),
                pos2(right, bottom - corner),
            ),
            CursorIcon::ResizeHorizontal,
        ),
        (
            ResizeDirection::NorthWest,
            Rect::from_min_max(pos2(left, top), pos2(left + corner, top + corner)),
            CursorIcon::ResizeNwSe,
        ),
        (
            ResizeDirection::SouthEast,
            Rect::from_min_max(pos2(right - corner, bottom - corner), pos2(right, bottom)),
            CursorIcon::ResizeNwSe,
        ),
        (
            ResizeDirection::NorthEast,
            Rect::from_min_max(pos2(right - corner, top), pos2(right, top + corner)),
            CursorIcon::ResizeNeSw,
        ),
        (
            ResizeDirection::SouthWest,
            Rect::from_min_max(pos2(left, bottom - corner), pos2(left + corner, bottom)),
            CursorIcon::ResizeNeSw,
        ),
    ];
    for (index, (direction, zone, cursor)) in zones.into_iter().enumerate() {
        // The corners reach into the window a little, but not over the
        // title bar's buttons or the page.
        let zone = if index >= 4 {
            zone.intersect(full)
        } else {
            zone
        };
        let response = ui.interact(zone, Id::unique(("resize", index)), Sense::drag());
        if response.hovered() || response.dragged() {
            ui.ctx().set_cursor_icon(cursor);
        }
        if response.drag_started_by(PointerButton::Primary) {
            ui.ctx()
                .send_viewport_cmd(ViewportCommand::BeginResize(direction));
        }
    }
}
