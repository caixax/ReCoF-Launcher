//! The window around the screens.
//!
//! The launcher draws its own frame, the way the old Windows dialogs of
//! the mod launchers did, in dark greys: a title bar shaded from dried
//! blood to the window's grey that moves the window, a banner with the
//! picture and the wordmark, a row of property sheet tabs for the pages,
//! the page on its sheet, and a line along the bottom with ReCoF's links,
//! the last message and the Close button. Windows' own frame is turned
//! off in `main.rs`.

use egui::viewport::ResizeDirection;
use egui::{
    pos2, vec2, Align, Color32, CursorIcon, Id, Layout, PointerButton, Rect, Sense, Stroke, Ui,
    UiBuilder, ViewportCommand,
};

use recof_core::consts;

use crate::app::{App, Screen};
use crate::theme;

/// The border the window is resized by.
const FRAME: f32 = 4.0;
const TITLE_HEIGHT: f32 = 24.0;
const BANNER_HEIGHT: f32 = 132.0;
const TAB_HEIGHT: f32 = 24.0;
const FOOT_HEIGHT: f32 = 34.0;
/// Around the sheet and the banner.
const GAP: f32 = 8.0;
/// Inside the page's sheet.
const MARGIN: f32 = 12.0;

/// The left of the title bar, shaded into the window's grey.
const TITLE_BLOOD: Color32 = Color32::from_rgb(0x4a, 0x11, 0x10);
const TITLE_TEXT: Color32 = Color32::from_rgb(0xe9, 0xe4, 0xe1);
/// The links along the bottom, in the blue of an old hyperlink taken
/// down to the dark.
const LINK: Color32 = Color32::from_rgb(0xa9, 0xb8, 0xcf);

/// Draws the whole window: the frame, the title bar, the banner and the
/// tabs, the page and the line along the bottom.
pub fn window(app: &mut App, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let full = ui.max_rect();
    let maximized = ctx.input(|input| input.viewport().maximized.unwrap_or(false));

    let painter = ui.painter().clone();
    painter.rect_filled(full, 0.0, theme::OUTLINE);
    let sheet = full.shrink(1.0);
    painter.rect_filled(sheet, 0.0, theme::WINDOW);
    painter.extend(theme::edges(sheet, theme::LIGHT, theme::SHADOW));

    let inside = full.shrink(if maximized { 1.0 } else { FRAME - 1.0 });
    let title = Rect::from_min_max(
        inside.min,
        pos2(inside.right(), inside.top() + TITLE_HEIGHT),
    );
    let foot = Rect::from_min_max(
        pos2(inside.left() + GAP, inside.bottom() - FOOT_HEIGHT),
        pos2(inside.right() - GAP, inside.bottom()),
    );
    title_bar(app, ui, title, maximized);

    if has_pages(app.screen) {
        let banner = Rect::from_min_max(
            pos2(inside.left(), title.bottom()),
            pos2(inside.right(), title.bottom() + BANNER_HEIGHT),
        );
        crate::screens::home::paint_banner(app, ui, banner);
        let tabs = Rect::from_min_max(
            pos2(inside.left() + GAP, banner.bottom() + GAP),
            pos2(inside.right() - GAP, banner.bottom() + GAP + TAB_HEIGHT),
        );
        let page_rect = Rect::from_min_max(
            pos2(tabs.left(), tabs.bottom()),
            pos2(tabs.right(), foot.top() - 2.0),
        );
        // The sheet first, so the open tab can be drawn into it.
        theme::paint(ui.painter(), raised_sheet(page_rect));
        page_tabs(app, ui, tabs, page_rect);
        page(app, ui, page_rect);
    } else {
        let body = Rect::from_min_max(
            pos2(inside.left() + GAP, title.bottom() + GAP),
            pos2(inside.right() - GAP, foot.top() - 2.0),
        );
        theme::paint(ui.painter(), raised_sheet(body));
        page(app, ui, body);
    }
    footer(app, ui, foot);

    if !maximized {
        resize_edges(ui, full);
    }
}

/// The first run and the install have no pages to go to yet.
fn has_pages(screen: Screen) -> bool {
    matches!(
        screen,
        Screen::Home
            | Screen::LaunchOptions
            | Screen::Achievements
            | Screen::Campaigns
            | Screen::Settings
            | Screen::Maintenance
            | Screen::BugReport
    )
}

/// The sheet a page sits on: raised out of the window, as a property
/// sheet is.
fn raised_sheet(rect: Rect) -> Vec<egui::Shape> {
    let mut shapes = vec![egui::Shape::rect_filled(rect, 0.0, theme::SHEET)];
    shapes.extend(theme::edges(rect, theme::LIGHT, theme::OUTLINE));
    shapes.extend(theme::edges(
        rect.shrink(1.0),
        theme::LIGHT.gamma_multiply(0.45),
        theme::SHADOW.gamma_multiply(0.8),
    ));
    shapes
}

/// The page on its sheet.
fn page(app: &mut App, ui: &mut Ui, rect: Rect) {
    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(rect.shrink(MARGIN))
            .layout(Layout::top_down(Align::Min)),
    );
    child.set_clip_rect(rect.shrink(1.0));
    app.draw(&mut child);
}

/// The pages as tabs along the top of the sheet. Report a problem is a
/// button on the main page and opens no tab of its own.
fn page_tabs(app: &mut App, ui: &mut Ui, rect: Rect, sheet: Rect) {
    let pages = [
        ("nav-home", Screen::Home),
        ("nav-options", Screen::LaunchOptions),
        ("nav-achievements", Screen::Achievements),
        ("nav-campaigns", Screen::Campaigns),
        ("nav-maintain", Screen::Maintenance),
        ("nav-settings", Screen::Settings),
    ];
    let painter = ui.painter().clone();
    let mut left = rect.left();
    for (key, screen) in pages {
        let label = app.t(key);
        let galley = painter.layout_no_wrap(label, theme::regular(13.0), theme::TEXT);
        let open = app.screen == screen;
        let width = (galley.size().x + 24.0).round();
        let tab = if open {
            Rect::from_min_max(
                pos2(left - 2.0, rect.top()),
                pos2(left + width + 2.0, sheet.top() + 1.0),
            )
        } else {
            Rect::from_min_max(
                pos2(left, rect.top() + 3.0),
                pos2(left + width, sheet.top()),
            )
        };
        let response = ui.interact(tab, Id::unique(("page-tab", key)), Sense::click());
        if open {
            painter.rect_filled(tab, 0.0, theme::SHEET);
            painter.rect_filled(
                Rect::from_min_max(tab.left_top(), pos2(tab.right(), tab.top() + 1.0)),
                0.0,
                theme::LIGHT,
            );
            painter.rect_filled(
                Rect::from_min_max(tab.left_top(), pos2(tab.left() + 1.0, tab.bottom())),
                0.0,
                theme::LIGHT,
            );
            painter.rect_filled(
                Rect::from_min_max(pos2(tab.right() - 1.0, tab.top()), tab.right_bottom()),
                0.0,
                theme::OUTLINE,
            );
        } else {
            let fill = if response.hovered() {
                Color32::from_rgb(0x33, 0x33, 0x34)
            } else {
                Color32::from_rgb(0x25, 0x25, 0x26)
            };
            painter.rect_filled(tab, 0.0, fill);
            painter.extend(theme::edges(
                Rect::from_min_max(tab.min, tab.max + vec2(0.0, 2.0)),
                theme::LIGHT.gamma_multiply(0.75),
                theme::OUTLINE,
            ));
        }
        let colour = if open { theme::TEXT } else { theme::TEXT_DIM };
        painter.galley(
            pos2(
                tab.center().x - galley.size().x / 2.0,
                (tab.center().y - galley.size().y / 2.0).round(),
            ),
            galley,
            colour,
        );
        if response.clicked() && !open {
            app.screen = screen;
            // The page shows what the files hold now, not what they held
            // when the launcher started.
            if screen == Screen::Achievements {
                crate::screens::achievements::reload(app);
            }
            if screen == Screen::Campaigns {
                crate::screens::campaigns::reload(app);
            }
        }
        left += width;
    }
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
    painter.add(theme::hgradient(
        rect,
        TITLE_BLOOD,
        Color32::from_rgb(0x1d, 0x1d, 0x1e),
    ));
    let name = app.t("app-name");
    let galley = painter.layout_no_wrap(name, theme::bold(12.0), TITLE_TEXT);
    painter.galley(
        pos2(
            rect.left() + 7.0,
            (rect.center().y - galley.size().y / 2.0).round(),
        ),
        galley,
        TITLE_TEXT,
    );

    let size = vec2(18.0, 16.0);
    let mut right = rect.right() - 4.0;
    for kind in [
        WindowButton::Close,
        WindowButton::Maximize,
        WindowButton::Minimize,
    ] {
        let button = Rect::from_min_size(
            pos2(right - size.x, (rect.center().y - size.y / 2.0).round()),
            size,
        );
        right -= size.x
            + if kind == WindowButton::Close {
                4.0
            } else {
                0.0
            };
        let response = ui.interact(button, Id::unique(("window-button", kind)), Sense::click());
        theme::paint(
            &painter,
            theme::raised(button, theme::face_for(&response, false)),
        );
        paint_window_glyph(&painter, button, kind, maximized);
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
}

/// Along the bottom: ReCoF's links, the last message, and Close.
fn footer(app: &mut App, ui: &mut Ui, rect: Rect) {
    let painter = ui.painter().clone();
    let links = [
        ("GitHub", "home-link-github", consts::RECOF_GITHUB_URL),
        ("recof.dev", "home-link-website", consts::WEBSITE_URL),
        ("Discord", "home-link-discord", consts::DISCORD_URL),
    ];
    let mut left = rect.left() + 2.0;
    for (text, key, url) in links {
        let galley = painter.layout_no_wrap(text.to_owned(), theme::regular(12.5), LINK);
        let at = pos2(left, (rect.center().y - galley.size().y / 2.0).round());
        let area = Rect::from_min_size(at, galley.size());
        let response = ui
            .interact(area, Id::unique(("foot-link", key)), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text(app.t(key));
        let colour = if response.hovered() {
            theme::TEXT
        } else {
            LINK
        };
        painter.rect_filled(
            Rect::from_min_max(
                pos2(area.left(), area.bottom() - 1.0),
                pos2(area.right(), area.bottom()),
            ),
            0.0,
            colour,
        );
        painter.galley(at, galley.clone(), colour);
        if response.clicked() {
            if let Err(error) = recof_platform::open_in_shell(url) {
                log::warn!("{url} could not be opened: {error}");
            }
        }
        left += galley.size().x + 14.0;
    }

    // Close, on the right, as the dialogs had it.
    let close = Rect::from_min_max(
        pos2(rect.right() - 88.0, rect.center().y - 12.0),
        pos2(rect.right(), rect.center().y + 12.0),
    );
    let mut close_ui = ui.new_child(
        UiBuilder::new()
            .max_rect(close)
            .layout(Layout::right_to_left(Align::Center)),
    );
    close_ui.spacing_mut().button_padding = vec2(10.0, 3.0);
    let label = app.t("button-close");
    if close_ui
        .add_sized(close.size(), |ui: &mut Ui| theme::button(ui, label))
        .clicked()
    {
        ui.ctx().send_viewport_cmd(ViewportCommand::Close);
    }

    let line = Rect::from_min_max(
        pos2(left + 10.0, rect.top()),
        pos2(close.left() - 12.0, rect.bottom()),
    );
    message(app, ui, line);
}

/// The last message, with a cross to clear it, or where the update check
/// stands.
fn message(app: &mut App, ui: &mut Ui, line: Rect) {
    let painter = ui.painter().clone();
    let room = line.width() - 24.0;
    let Some(notice) = app.notice.clone() else {
        let text = idle_line(app);
        let galley = theme::one_line(&painter, &text, theme::regular(12.0), theme::TEXT_DIM, room);
        painter.galley(
            pos2(
                line.right() - galley.size().x,
                (line.center().y - galley.size().y / 2.0).round(),
            ),
            galley,
            theme::TEXT_DIM,
        );
        return;
    };

    let colour = theme::status_color(notice.level);
    let galley = theme::one_line(&painter, &notice.text, theme::regular(12.0), colour, room);
    let text = Rect::from_min_size(
        pos2(
            line.right() - galley.size().x,
            (line.center().y - galley.size().y / 2.0).round(),
        ),
        galley.size(),
    );
    painter.galley(text.min, galley, colour);
    ui.interact(text, Id::unique("status-text"), Sense::hover())
        .on_hover_text(notice.text);

    let close = Rect::from_center_size(
        pos2(text.left() - 12.0, line.center().y).round(),
        vec2(14.0, 14.0),
    );
    let response = ui
        .interact(close, Id::unique("status-close"), Sense::click())
        .on_hover_text(app.t("button-close"));
    let mark = if response.hovered() {
        theme::TEXT
    } else {
        theme::TEXT_DIM
    };
    let cross = close.shrink(3.5);
    let stroke = Stroke::new(1.4, mark);
    painter.line_segment([cross.left_top(), cross.right_bottom()], stroke);
    painter.line_segment([cross.right_top(), cross.left_bottom()], stroke);
    if response.clicked() {
        app.notice = None;
    }
}

/// The glyphs of the window buttons, drawn on whole pixels.
fn paint_window_glyph(painter: &egui::Painter, rect: Rect, kind: WindowButton, maximized: bool) {
    let colour = theme::TEXT;
    let centre = rect.center().round();
    match kind {
        WindowButton::Minimize => {
            painter.rect_filled(
                Rect::from_min_size(centre + vec2(-4.0, 3.0), vec2(8.0, 2.0)),
                0.0,
                colour,
            );
        }
        WindowButton::Maximize => {
            let box_at = |offset: egui::Vec2| {
                let square = Rect::from_min_size(centre + offset, vec2(8.0, 7.0));
                painter.rect_filled(
                    Rect::from_min_size(square.min, vec2(square.width(), 2.0)),
                    0.0,
                    colour,
                );
                painter.extend(theme::edges(square, colour, colour));
            };
            if maximized {
                box_at(vec2(-2.0, -5.0));
                painter.rect_filled(
                    Rect::from_min_size(centre + vec2(-5.0, -2.0), vec2(8.0, 7.0)),
                    0.0,
                    theme::BUTTON.fill,
                );
                box_at(vec2(-5.0, -2.0));
            } else {
                box_at(vec2(-4.0, -4.0));
            }
        }
        WindowButton::Close => {
            let stroke = Stroke::new(1.5, colour);
            let cross = Rect::from_center_size(centre, vec2(8.0, 8.0));
            painter.line_segment([cross.left_top(), cross.right_bottom()], stroke);
            painter.line_segment([cross.right_top(), cross.left_bottom()], stroke);
        }
    }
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
