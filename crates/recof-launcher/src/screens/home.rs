//! The screen the launcher opens on once something is installed, and
//! the launch options.
//!
//! The main screen is laid out the way the old settings dialogs were: on
//! the left a group with what is installed and where updates stand, and
//! under it a group with what changed in the newest release; on the right
//! a column of buttons, the play button first. The banner and the tabs
//! are drawn by the window (chrome.rs).

use egui::{pos2, vec2, Align, Color32, Layout, Rect, Sense, UiBuilder};

use recof_core::launch::{self, CvarFile, CvarKind, LaunchProblem};
use recof_core::manifest::Channel;
use recof_platform::DisplayMode;

use crate::app::{App, Confirm, ConfirmAction, Notice, Screen};
use crate::theme;

/// The column of buttons on the right.
const SIDE: f32 = 200.0;
/// Between the groups, and between them and the column.
const GAP: f32 = 12.0;
/// A row of the first group.
const ROW: f32 = 24.0;
/// Where the values start in the first group.
const KEY: f32 = 132.0;

pub fn home(app: &mut App, ui: &mut egui::Ui) {
    let full = ui.available_rect_before_wrap();
    ui.advance_cursor_after_rect(full);

    // Nothing installed yet: there is no version to show and nothing has
    // been played; the only useful thing to offer is the way in.
    if app.installed.is_none() {
        nothing_installed(app, ui, full);
        return;
    }

    let side = Rect::from_min_max(pos2(full.right() - SIDE, full.top() + 8.0), full.max);
    let left = Rect::from_min_max(full.min, pos2(side.left() - GAP - 6.0, full.bottom()));
    let rows = 5.0
        + if crate::screens::achievements::summary(app).is_some() {
            1.0
        } else {
            0.0
        };
    let facts_box = Rect::from_min_size(left.min, vec2(left.width(), 26.0 + rows * ROW + 8.0));
    let notes_box = Rect::from_min_max(pos2(left.left(), facts_box.bottom() + GAP), left.max);

    group_box(ui, facts_box, &app.t("home-group-recof"));
    facts(app, ui, facts_box);
    let (title, notes) = newest_notes(app);
    group_box(ui, notes_box, &title);
    notes_panel(app, ui, notes_box, notes);
    side_column(app, ui, side);
}

fn nothing_installed(app: &mut App, ui: &mut egui::Ui, rect: Rect) {
    let strip = Rect::from_min_size(rect.min, vec2(rect.width(), 64.0));
    group_box(ui, strip, &app.t("home-group-recof"));
    let mut row = ui.new_child(
        UiBuilder::new()
            .max_rect(strip.shrink2(vec2(14.0, 8.0)).translate(vec2(0.0, 6.0)))
            .layout(Layout::left_to_right(Align::Center)),
    );
    row.label(
        egui::RichText::new(app.t("home-no-install"))
            .size(13.0)
            .color(theme::WARN),
    );
    row.with_layout(Layout::right_to_left(Align::Center), |ui| {
        if theme::primary_button(ui, &app.t("home-install-now")).clicked() {
            app.screen = Screen::Detect;
        }
    });
}

/// The strip across the top of the window: the picture, shaded under the
/// wordmark, the wordmark, and the launcher's version in the corner.
pub fn paint_banner(app: &App, ui: &egui::Ui, rect: Rect) {
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, Color32::BLACK);

    match app.hero() {
        Some(hero) => {
            let uv = crate::brand::cover_right(hero.size_vec2(), rect.size());
            painter.image(hero.id(), rect, uv, Color32::WHITE);
            let dim = app.settings.look.dim().clamp(0.0, 1.0) * 0.4;
            painter.rect_filled(rect, 0.0, Color32::from_black_alpha((dim * 255.0) as u8));
        }
        None => crate::brand::paint_background(ui, rect, None, 0.0, None),
    }
    painter.add(theme::hgradient(
        Rect::from_min_max(
            rect.min,
            pos2(rect.left() + rect.width() * 0.55, rect.bottom()),
        ),
        Color32::from_black_alpha(200),
        Color32::TRANSPARENT,
    ));
    if let Some(grain) = app.grain() {
        grain.paint(ui, rect, 0.6);
    }

    let left = rect.left() + 28.0;
    match app.wordmark() {
        Some(logo) => {
            let size = logo.size_vec2();
            let scale = (rect.width() * 0.5 / size.x)
                .min(rect.height() * 0.5 / size.y)
                .min(1.0);
            let shown = size * scale;
            let at =
                Rect::from_min_size(pos2(left, (rect.center().y - shown.y / 2.0).round()), shown);
            painter.image(
                logo.id(),
                at,
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        }
        None => {
            let width = rect.width() * 0.5;
            let height = crate::brand::wordmark_height(width);
            crate::brand::wordmark_at(
                &painter,
                pos2(left, (rect.center().y - height / 2.0).round()),
                width,
            );
        }
    }

    let version = format!(
        "{} {}",
        app.t("app-name"),
        recof_core::consts::LAUNCHER_VERSION
    );
    let galley = painter.layout_no_wrap(version, theme::regular(11.5), Color32::from_gray(200));
    painter.galley(
        rect.right_bottom() - galley.size() - vec2(12.0, 8.0),
        galley,
        Color32::from_gray(200),
    );
    painter.rect_filled(
        Rect::from_min_max(pos2(rect.left(), rect.bottom() - 1.0), rect.right_bottom()),
        0.0,
        theme::OUTLINE,
    );
}

/// A group box: an etched line around the group, broken at the top by
/// its title.
fn group_box(ui: &egui::Ui, rect: Rect, title: &str) {
    let painter = ui.painter();
    let line = Rect::from_min_max(pos2(rect.left(), rect.top() + 8.0), rect.max);
    let outer = Rect::from_min_max(line.min, line.max - vec2(1.0, 1.0));
    let inner = Rect::from_min_max(line.min + vec2(1.0, 1.0), line.max);
    painter.extend(theme::edges(
        inner,
        theme::LIGHT.gamma_multiply(0.6),
        theme::LIGHT.gamma_multiply(0.6),
    ));
    painter.extend(theme::edges(outer, theme::OUTLINE, theme::OUTLINE));
    let galley = theme::one_line(
        painter,
        title,
        theme::regular(12.5),
        theme::TEXT,
        rect.width() - 40.0,
    );
    let at = pos2(rect.left() + 10.0, rect.top());
    painter.rect_filled(
        Rect::from_min_size(at - vec2(4.0, 0.0), galley.size() + vec2(8.0, 0.0)),
        0.0,
        theme::SHEET,
    );
    painter.galley(at, galley, theme::TEXT);
}

/// One row of the first group: a key and whatever the value is.
fn fact_row(ui: &mut egui::Ui, top: f32, area: Rect, key: &str, add: impl FnOnce(&mut egui::Ui)) {
    let row = Rect::from_min_size(pos2(area.left(), top), vec2(area.width(), ROW));
    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(row)
            .layout(Layout::left_to_right(Align::Center)),
    );
    let galley = theme::one_line(
        child.painter(),
        key,
        theme::regular(13.0),
        theme::TEXT_DIM,
        KEY - 8.0,
    );
    child.painter().galley(
        pos2(row.left(), (row.center().y - galley.size().y / 2.0).round()),
        galley,
        theme::TEXT_DIM,
    );
    child.add_space(KEY);
    add(&mut child);
}

fn value(ui: &mut egui::Ui, text: &str, colour: Color32) {
    ui.label(egui::RichText::new(text).size(13.0).color(colour));
}

/// What is installed, the channel, where updates stand, and the figures.
fn facts(app: &mut App, ui: &mut egui::Ui, rect: Rect) {
    let area = Rect::from_min_max(rect.min + vec2(14.0, 26.0), rect.max - vec2(14.0, 8.0));
    let mut top = area.top();

    let version = app
        .installed
        .as_ref()
        .map(|state| state.version.to_string())
        .unwrap_or_default();
    fact_row(ui, top, area, &app.t("home-stat-version"), |ui| {
        value(ui, &version, theme::TEXT)
    });
    top += ROW;

    let stable = app.t("channel-stable");
    let beta = app.t("channel-beta");
    let mut channel = app.settings.channel;
    fact_row(ui, top, area, &app.t("home-channel"), |ui| {
        let shown = if channel == Channel::Beta {
            &beta
        } else {
            &stable
        };
        egui::ComboBox::from_id_salt("home-channel")
            .width(150.0)
            .selected_text(shown.clone())
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut channel, Channel::Stable, stable.clone());
                ui.selectable_value(&mut channel, Channel::Beta, beta.clone());
            });
    });
    if channel != app.settings.channel {
        app.settings.channel = channel;
        app.save_settings();
        // The other channel's answer says nothing about this one, so the
        // check runs again rather than keeping a stale result.
        app.updates = Default::default();
        app.update_check_requested = false;
        crate::screens::updates::check_once(app);
    }
    top += ROW + 2.0;

    let updates_key = app.t("home-updates");
    fact_row(ui, top, area, &updates_key, |ui| update_state(app, ui));
    top += ROW;

    let played = last_played_text(app);
    fact_row(ui, top, area, &app.t("home-stat-last-played"), |ui| {
        value(ui, &played, theme::TEXT)
    });
    top += ROW;
    let playtime = playtime_text(app);
    fact_row(ui, top, area, &app.t("home-stat-playtime"), |ui| {
        value(ui, &playtime, theme::TEXT)
    });
    top += ROW;
    if let Some((unlocked, total)) = crate::screens::achievements::summary(app) {
        let figure = format!("{unlocked} / {total}");
        fact_row(ui, top, area, &app.t("home-stat-achievements"), |ui| {
            value(ui, &figure, theme::TEXT)
        });
    }
}

/// Where updates stand, with what can be done about it.
fn update_state(app: &mut App, ui: &mut egui::Ui) {
    if app.updates.offline {
        value(ui, &app.t("home-offline"), theme::TEXT_DIM);
    } else if app.update_checking {
        value(ui, &app.t("home-checking"), theme::TEXT_DIM);
    } else if let Some((available, needs_newer)) = crate::screens::updates::recof_update(app) {
        let line = app.t_args(
            "home-update-available",
            &[("version", available.version.to_string())],
        );
        let shown = ui.label(egui::RichText::new(line).size(13.0).color(theme::WARN));
        if needs_newer {
            let needed = app
                .installed
                .as_ref()
                .map(|state| state.manifest.min_launcher.to_string())
                .unwrap_or_default();
            shown.on_hover_text(app.t_args("update-launcher-first", &[("needed", needed)]));
        }
    } else if app.update_check_requested {
        value(ui, &app.t("home-up-to-date"), theme::GOOD);
    }

    ui.add_space(8.0);
    // A launcher update the user skipped, or a restart put off, stays one
    // click away here.
    if let Some(available) = app
        .updates
        .launcher
        .as_ref()
        .filter(|_| !app.launcher_popup)
    {
        let label = app.t_args(
            "home-launcher-update-short",
            &[("version", available.version.to_string())],
        );
        if theme::button(ui, label).clicked() {
            app.launcher_popup = true;
        }
    }
    if app.self_update_ready.is_some()
        && !app.restart_popup
        && theme::button(ui, app.t("update-restart-now")).clicked()
    {
        app.restart_popup = true;
    }
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        let check = app.t("updates-check-now");
        if theme::button_enabled(ui, !app.update_checking, check).clicked() {
            crate::screens::updates::check_now(app);
        }
    });
}

/// The release whose notes the second group shows: the update on offer,
/// or else the newest release on the channel.
fn newest_notes(app: &App) -> (String, Option<String>) {
    let shown = app
        .updates
        .recof
        .as_ref()
        .or(app.updates.recof_latest.as_ref());
    match shown {
        Some(available) => (
            app.t_args(
                "home-changes-title",
                &[("version", available.version.to_string())],
            ),
            // Only the sections that say what changed, and of those the
            // steps from what is installed (changelog.rs).
            Some(recof_core::changelog::what_changed(
                &available.changelog,
                app.installed.as_ref().map(|state| &state.version),
            )),
        ),
        None => {
            let version = app
                .installed
                .as_ref()
                .map(|state| state.version.to_string())
                .unwrap_or_default();
            (
                app.t_args("home-changes-title", &[("version", version)]),
                None,
            )
        }
    }
}

/// The notes, in a sunken box that scrolls.
fn notes_panel(app: &App, ui: &mut egui::Ui, rect: Rect, notes: Option<String>) {
    let well = Rect::from_min_max(rect.min + vec2(12.0, 26.0), rect.max - vec2(12.0, 12.0));
    theme::paint(ui.painter(), theme::sunken(well, theme::INSET));
    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(well.shrink2(vec2(10.0, 8.0)))
            .layout(Layout::top_down(Align::Min)),
    );
    child.set_clip_rect(well.shrink(1.0));
    match notes.filter(|body| !body.trim().is_empty()) {
        Some(body) => {
            egui::ScrollArea::vertical()
                .id_salt("home-notes")
                .auto_shrink([false, false])
                .show(&mut child, |ui| {
                    ui.set_width(ui.available_width());
                    crate::markdown::show(app, ui, &body);
                });
        }
        None => theme::help(&mut child, &app.t("home-changes-none")),
    }
}

/// The buttons down the right: the play button (or the update, when one
/// is out), the other ways to start, then the things that are not about
/// playing, and the progress of what is running.
fn side_column(app: &mut App, ui: &mut egui::Ui, rect: Rect) {
    let mut column = ui.new_child(
        UiBuilder::new()
            .max_rect(rect)
            .layout(Layout::top_down(Align::Min)),
    );
    let ui = &mut column;
    ui.spacing_mut().item_spacing = vec2(0.0, 8.0);
    let width = rect.width();

    let update = crate::screens::updates::recof_update(app)
        .filter(|(_, needs_newer)| !needs_newer)
        .map(|(available, _)| available);
    let install_root = app.settings.install_path.clone();
    let can_play = install_root.is_some() && !app.worker.is_busy();
    let label = match &update {
        Some(available) => app.t_args(
            "home-update-to",
            &[("version", available.version.to_string())],
        ),
        None => app.t("home-play"),
    };

    if play_button(ui, width, &label, can_play).clicked() {
        match &update {
            Some(available) => crate::screens::updates::start_recof_update(app, available),
            None => {
                if let Some(root) = install_root.clone() {
                    let ctx = ui.ctx().clone();
                    start_game(app, &ctx, &root);
                }
            }
        }
    }
    ui.add_space(4.0);

    let wide = |ui: &mut egui::Ui, enabled: bool, label: String| {
        ui.add_sized([width, 26.0], |ui: &mut egui::Ui| {
            theme::button_enabled(ui, enabled, label)
        })
    };
    if update.is_some() && wide(ui, can_play, app.t("home-play-without-update")).clicked() {
        if let Some(root) = install_root.clone() {
            let ctx = ui.ctx().clone();
            start_game(app, &ctx, &root);
        }
    }
    if wide(ui, true, app.t("home-play-vanilla")).clicked() {
        if let Err(error) = launch::play_vanilla() {
            let id = error.message_id();
            let args = error.message_args();
            app.show_error(id, &args);
        }
    }
    if wide(ui, can_play, format!("{}...", app.t("home-join"))).clicked() {
        app.join_window = Some(app.settings.launch.last_server.clone());
    }

    ui.add_space(14.0);
    if wide(ui, true, format!("{}...", app.t("nav-bug"))).clicked() {
        app.screen = Screen::BugReport;
    }
    if wide(ui, install_root.is_some(), app.t("nav-folder")).clicked() {
        if let Some(root) = install_root.clone() {
            if let Err(error) = recof_platform::open_in_shell(&root.display().to_string()) {
                log::warn!("the install folder could not be opened: {error}");
            }
        }
    }

    ui.add_space(10.0);
    let close_label = app.t("behaviour-close");
    if theme::checkbox(ui, &mut app.settings.behaviour.close_on_launch, close_label).changed() {
        app.save_settings();
    }

    if app.progress.is_some() {
        ui.add_space(12.0);
        crate::screens::updates::progress_compact(app, ui);
    } else if app.game_running {
        ui.add_space(12.0);
        ui.label(
            egui::RichText::new(app.t("home-running"))
                .size(13.0)
                .color(theme::GOOD),
        );
    }
}

/// The default button: dark red, bold, with the black line round it the
/// old dialogs drew round the button Enter presses.
fn play_button(ui: &mut egui::Ui, width: f32, label: &str, enabled: bool) -> egui::Response {
    const HEIGHT: f32 = 40.0;
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(vec2(width, HEIGHT), sense);
    let painter = ui.painter();
    painter.rect_filled(rect, 0.0, Color32::BLACK);
    let face = if enabled {
        theme::face_for(&response, true)
    } else {
        &theme::BUTTON_OFF
    };
    theme::paint(painter, theme::raised(rect.shrink(1.0), face));

    let nudge = if enabled && response.is_pointer_button_down_on() {
        vec2(1.0, 1.0)
    } else {
        vec2(0.0, 0.0)
    };
    let colour = if enabled {
        Color32::from_rgb(0xf3, 0xec, 0xe9)
    } else {
        theme::TEXT_DIM
    };
    let galley = theme::one_line(painter, label, theme::bold(14.0), colour, width - 16.0);
    painter.galley(rect.center() - galley.size() / 2.0 + nudge, galley, colour);
    response
}

/// When it was last played, in words rather than a date.
fn last_played_text(app: &App) -> String {
    match app.playtime.days_since_last() {
        None => app.t("home-played-never"),
        Some(0) => app.t("home-played-today"),
        Some(1) => app.t("home-played-yesterday"),
        Some(days) => app.t_args("home-played-days", &[("days", days.to_string())]),
    }
}

/// How long it has been played, to the minute.
fn playtime_text(app: &App) -> String {
    let (hours, minutes) = app.playtime.hours_and_minutes();
    if app.playtime.seconds == 0 {
        return app.t("home-playtime-none");
    }
    if hours == 0 {
        return app.t_args("home-playtime-minutes", &[("minutes", minutes.to_string())]);
    }
    app.t_args(
        "home-playtime-hours",
        &[
            ("hours", hours.to_string()),
            ("minutes", minutes.to_string()),
        ],
    )
}

fn start_game(app: &mut App, ctx: &egui::Context, install_root: &std::path::Path) {
    // A join the user backed out of (cancelling a warning) is not carried
    // into a normal launch.
    app.join_address = None;
    app.launch_campaign = None;
    start_game_checked(app, ctx, install_root, false);
}

/// Starts ReCoF on a campaign's own menu (`+rc_campaign_menu <folder>`,
/// ReCoF 0.2.7-beta.4 and later), through the same checks as the play
/// button. A campaign without a menu opens the game's difficulty screen for
/// it.
pub fn start_campaign(
    app: &mut App,
    ctx: &egui::Context,
    install_root: &std::path::Path,
    folder: &str,
) {
    app.join_address = None;
    app.launch_campaign = Some(folder.to_owned());
    start_game_checked(app, ctx, install_root, false);
}

/// The window that joins a server: an address box, and the same launch
/// as the play button with `+connect <address>` added for this launch.
pub fn join_window(app: &mut App, ctx: &egui::Context) {
    let Some(mut typed) = app.join_window.clone() else {
        return;
    };

    let address = launch::server_address(&typed);
    let mut open = true;
    let mut join = false;
    egui::Window::new(app.t("join-title"))
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .show(ctx, |ui| {
            ui.set_max_width(460.0);
            theme::body(ui, &app.t("join-help"));
            ui.add_space(8.0);
            ui.label(app.t("join-address"));
            let edit = ui.add(
                egui::TextEdit::singleline(&mut typed)
                    .hint_text("203.0.113.5:27015")
                    .desired_width(320.0),
            );
            let entered =
                edit.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
            if !typed.trim().is_empty() && address.is_none() {
                ui.label(egui::RichText::new(app.t("join-invalid")).color(theme::WARN));
            }
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                let can_join = address.is_some() && !app.worker.is_busy();
                if theme::button_enabled(ui, can_join, app.t("join-button")).clicked()
                    || (can_join && entered)
                {
                    join = true;
                }
                if theme::button(ui, app.t("button-cancel")).clicked() {
                    open = false;
                }
            });
        });

    if join {
        if let (Some(address), Some(root)) = (address, app.settings.install_path.clone()) {
            app.settings.launch.last_server = address.clone();
            app.save_settings();
            app.join_address = Some(address);
            app.join_window = None;
            start_game_checked(app, ctx, &root, false);
            return;
        }
    }
    app.join_window = open.then_some(typed);
}

/// The launch once the user chose to go on with Smart App Control on.
pub fn start_game_past_sac(app: &mut App, ctx: &egui::Context, install_root: &std::path::Path) {
    start_game_checked(app, ctx, install_root, true);
}

fn start_game_checked(
    app: &mut App,
    ctx: &egui::Context,
    install_root: &std::path::Path,
    past_sac: bool,
) {
    let problems = launch::check(install_root, &app.settings.launch);

    // Linux: no Proton, or no runtime for it. Both are free Steam tools,
    // so the answer is a button that asks Steam to install the missing one.
    if let Some((problem, app_id)) = problems
        .iter()
        .find_map(|problem| Some((problem, problem.steam_app_to_install()?)))
    {
        let message = app.t(problem.message_id());
        app.confirm = Some(Confirm::new(
            message,
            app.t("launch-install-with-steam"),
            ConfirmAction::InstallSteamApp(app_id),
        ));
        app.proton_builds = None;
        return;
    }

    // A hard problem stops the launch; Steam not running is reported and
    // the user decides.
    if let Some(problem) = problems.iter().find(|problem| !problem.is_only_a_warning()) {
        let id = problem.message_id();
        app.notice = Some(Notice::warn(
            app.t_args(id, &[("path", install_root.display().to_string())]),
        ));
        return;
    }

    // Smart App Control refuses ReCoF's unsigned DLLs, and all the player
    // would see is a "Bad Image" box from cof.exe. Say why first.
    if !past_sac && problems.contains(&LaunchProblem::SmartAppControl) {
        app.confirm = Some(
            Confirm::new(
                format!("{} {}", app.t("launch-sac"), app.t("launch-sac-help")),
                app.t("launch-open-sac"),
                ConfirmAction::OpenSmartAppControl,
            )
            .or(
                app.t("launch-start-anyway"),
                ConfirmAction::LaunchPastSmartAppControl,
            ),
        );
        return;
    }

    // Steam not running is the user's call, not the launcher's: the
    // game works without it, it just loses what Steam provides.
    if problems.contains(&LaunchProblem::SteamNotRunning) {
        app.confirm = Some(
            Confirm::new(
                format!(
                    "{} {}",
                    app.t("launch-steam-not-running"),
                    app.t("launch-steam-not-running-help")
                ),
                app.t("launch-open-steam"),
                ConfirmAction::OpenSteam,
            )
            .or(app.t("launch-start-anyway"), ConfirmAction::LaunchAnyway),
        );
        return;
    }

    start_game_now(app, ctx, install_root);
}

/// Starts the game without asking anything further, and says whether it
/// started.
///
/// Reached from the play button once the checks have passed, from the
/// "start anyway" answer when Steam is not running, and from `--play`.
pub fn start_game_now(app: &mut App, ctx: &egui::Context, install_root: &std::path::Path) -> bool {
    let cvars = cvar_args(app);
    // The join window's server, for this launch only: the saved options
    // stay as they are.
    let mut settings = app.settings.launch.clone();
    if let Some(address) = app.join_address.take() {
        log::info!("joining {address}");
        settings.extra_args = format!("{} +connect {address}", settings.extra_args)
            .trim()
            .to_owned();
    }
    if let Some(folder) = app.launch_campaign.take() {
        log::info!("starting on the campaign menu of {folder}");
        settings.extra_args = format!("{} +rc_campaign_menu {folder}", settings.extra_args)
            .trim()
            .to_owned();
    }
    match launch::play_recof(install_root, &settings, &cvars) {
        Ok(pid) => {
            log::info!("ReCoF started as process {pid}");
            app.notice = Some(Notice::good(app.t("launch-starting")));
            // Only once it really started: a launcher that closes on a
            // failed launch takes the error message with it.
            app.step_aside(ctx);
            true
        }
        Err(
            error @ (recof_core::Error::CommandLineTooLong { .. }
            | recof_core::Error::NoProton
            | recof_core::Error::NoProtonRuntime(_)),
        ) => {
            log::error!("starting ReCoF: {error}");
            app.show_error(error.message_id(), &error.message_args());
            false
        }
        Err(error) => {
            log::error!("starting ReCoF: {error}");
            app.notice = Some(Notice::bad(app.t("launch-failed")));
            false
        }
    }
}

/// The cvar values to pass, from the data file the installed release
/// shipped.
fn cvar_args(app: &App) -> Vec<launch::CvarArg> {
    match load_cvars(app) {
        Some(file) => file.to_args(&app.settings.launch.cvars),
        None => Vec::new(),
    }
}

/// The cvar file of the installed release, if it ships one.
pub fn load_cvars(app: &App) -> Option<CvarFile> {
    let state = app.installed.as_ref()?;
    let name = state.manifest.cvars_file()?;
    let stored = app
        .store
        .get(recof_core::manifest::Product::Recof, &state.version)
        .ok()??;

    let relative = recof_core::manifest::safe_relative_path(name)?;
    CvarFile::load(&stored.files_dir().join(relative))
        .map_err(|error| log::warn!("the cvar file could not be read: {error}"))
        .ok()
}

/// The options the game is started with, on a page of their own: the
/// display, whatever the installed release lets the user change, by
/// section, and the extra arguments.
pub fn launch_screen(app: &mut App, ui: &mut egui::Ui) {
    let title = app.t("launch-options-title");
    let help = app.t("launch-options-help");
    theme::page_title(ui, &title, Some(&help));
    options(app, ui);
}

const SECTION_DISPLAY: &str = "display";
const SECTION_PROTON: &str = "proton";
const SECTION_ADVANCED: &str = "advanced";

/// The sections of the options, by id: the display settings, Proton where
/// the game runs through it, one per group of the release's cvar file,
/// and the advanced ones last.
fn sections(app: &App, file: Option<&CvarFile>) -> Vec<(String, String)> {
    let mut sections = vec![(SECTION_DISPLAY.to_owned(), app.t("options-section-display"))];
    if recof_platform::GAME_NEEDS_PROTON {
        sections.push((SECTION_PROTON.to_owned(), app.t("options-section-proton")));
    }
    if let Some(file) = file {
        for group in file.groups() {
            sections.push((format!("group:{group}"), group_label(app, group)));
        }
    }
    sections.push((
        SECTION_ADVANCED.to_owned(),
        app.t("options-section-advanced"),
    ));
    sections
}

/// A group name from the cvar file in the user's language when the
/// launcher has it, else as the release wrote it.
fn group_label(app: &App, group: &str) -> String {
    if group.is_empty() {
        return app.t("options-group-other");
    }
    let key = format!("options-group-{}", group.to_lowercase());
    if app.translator.has(&key) {
        app.t(&key)
    } else {
        group.to_owned()
    }
}

/// The sections as tabs, and the chosen one on the sheet under them.
fn options(app: &mut App, ui: &mut egui::Ui) {
    let file = load_cvars(app);
    let sections = sections(app, file.as_ref());
    if !sections.iter().any(|(id, _)| *id == app.options_section) {
        app.options_section = SECTION_DISPLAY.to_owned();
    }

    let labels: Vec<String> = sections.iter().map(|(_, label)| label.clone()).collect();
    let selected = sections
        .iter()
        .position(|(id, _)| *id == app.options_section)
        .unwrap_or(0);
    let section = app.options_section.clone();
    let clicked = theme::tabbed(ui, &labels, selected, true, |ui| {
        egui::ScrollArea::vertical()
            .id_salt("options-section")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                if section == SECTION_DISPLAY {
                    display_options(app, ui);
                } else if section == SECTION_PROTON {
                    proton_options(app, ui);
                } else if section == SECTION_ADVANCED {
                    advanced_options(app, ui, file.as_ref());
                } else if let (Some(group), Some(file)) =
                    (section.strip_prefix("group:"), file.as_ref())
                {
                    group_options(app, ui, file, group);
                }
            });
    });
    if let Some(index) = clicked {
        app.options_section = sections[index].0.clone();
    }
}

/// One option: its name and what it does on the left, the control on the
/// right, and a groove over it unless it is the first.
///
/// The text is measured first, so the row is as tall as it needs and the
/// control sits on its middle however many lines the description takes.
fn option_row(
    ui: &mut egui::Ui,
    first: bool,
    label: &str,
    description: &str,
    control_width: f32,
    add: impl FnOnce(&mut egui::Ui),
) {
    const PAD: f32 = 10.0;

    let width = ui.available_width();
    let text_width = (width - control_width - 24.0).max(120.0);
    let painter = ui.painter().clone();
    let name = painter.layout(label.to_owned(), theme::bold(13.5), theme::TEXT, text_width);
    let about = (!description.is_empty()).then(|| {
        painter.layout(
            description.to_owned(),
            theme::regular(12.5),
            theme::TEXT_DIM,
            text_width,
        )
    });
    let text_height = name.size().y + about.as_ref().map_or(0.0, |about| about.size().y + 3.0);
    let height = text_height.max(28.0) + PAD * 2.0;
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());

    if !first {
        painter.rect_filled(
            Rect::from_min_size(rect.min, vec2(rect.width(), 1.0)),
            0.0,
            theme::SHADOW,
        );
        painter.rect_filled(
            Rect::from_min_size(rect.min + vec2(0.0, 1.0), vec2(rect.width(), 1.0)),
            0.0,
            theme::LIGHT.gamma_multiply(0.5),
        );
    }

    let top = rect.center().y - text_height / 2.0;
    let name_height = name.size().y;
    painter.galley(pos2(rect.left() + 2.0, top), name, theme::TEXT);
    if let Some(about) = about {
        painter.galley(
            pos2(rect.left() + 2.0, top + name_height + 3.0),
            about,
            theme::TEXT_DIM,
        );
    }

    let slot = Rect::from_min_max(
        pos2(rect.right() - control_width - 2.0, rect.top()),
        pos2(rect.right() - 2.0, rect.bottom()),
    );
    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(slot)
            .layout(Layout::right_to_left(Align::Center)),
    );
    add(&mut child);
}

/// Resolution, window and menu.
fn display_options(app: &mut App, ui: &mut egui::Ui) {
    let modes = launch::available_resolutions();
    let current = (app.settings.launch.width, app.settings.launch.height);
    let label = match current {
        (Some(width), Some(height)) => format!("{width} \u{d7} {height}"),
        _ => app.t("launch-resolution-default"),
    };
    let default_label = app.t("launch-resolution-default");

    option_row(ui, true, &app.t("launch-resolution"), "", 210.0, |ui| {
        egui::ComboBox::from_id_salt("resolution")
            .selected_text(label)
            .width(190.0)
            .show_ui(ui, |ui| {
                if ui
                    .selectable_label(current.0.is_none(), default_label)
                    .clicked()
                {
                    app.settings.launch.width = None;
                    app.settings.launch.height = None;
                    app.save_settings();
                }
                for mode in &modes {
                    let selected = current == (Some(mode.width), Some(mode.height));
                    if ui.selectable_label(selected, mode.to_string()).clicked() {
                        choose_resolution(app, *mode);
                    }
                }
            });
    });

    let windowed_label = app.t("launch-windowed");
    let widescreen_label = app.t("launch-widescreen");
    let menu_label = app.t("launch-3dmenu");
    let menu_help = app.t("launch-3dmenu-help");

    let mut changed = false;
    option_row(ui, false, &windowed_label, "", 40.0, |ui| {
        changed |= theme::tick(ui, &mut app.settings.launch.windowed).changed();
    });
    option_row(ui, false, &widescreen_label, "", 40.0, |ui| {
        changed |= theme::tick(ui, &mut app.settings.launch.widescreen).changed();
    });
    option_row(ui, false, &menu_label, &menu_help, 40.0, |ui| {
        changed |= theme::tick(ui, &mut app.settings.launch.three_d_menu).changed();
    });

    if changed {
        app.save_settings();
    }
}

/// Linux: which Proton build starts the game, and its switches.
fn proton_options(app: &mut App, ui: &mut egui::Ui) {
    use recof_core::proton;

    if app.proton_builds.is_none() {
        let builds = match recof_core::steam::steam_path() {
            Ok(Some(steam)) => recof_core::steam::libraries(&steam)
                .map(|layout| proton::find_builds(&layout))
                .unwrap_or_default(),
            _ => Vec::new(),
        };
        log::info!(
            "Proton builds found: {}",
            builds
                .iter()
                .map(|build| build.name.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        );
        app.proton_builds = Some(builds);
    }
    let builds = app.proton_builds.clone().unwrap_or_default();

    theme::help(ui, &app.t("launch-proton-help"));
    ui.add_space(8.0);

    let recommended = app.t("launch-proton-recommended");
    let label_of = |build: &proton::ProtonBuild| match build.rank() {
        Some(0) => format!("{} ({recommended})", build.name),
        _ => build.name.clone(),
    };
    let automatic = match builds.first() {
        Some(first) => app.t_args("launch-proton-auto", &[("name", first.name.clone())]),
        None => app.t_args("launch-proton-auto", &[("name", "-".to_owned())]),
    };
    let chosen = app.settings.launch.proton.clone();
    let selected_text = builds
        .iter()
        .find(|build| build.name == chosen)
        .map(&label_of)
        .unwrap_or_else(|| automatic.clone());

    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(app.t("launch-proton"));
        egui::ComboBox::from_id_salt("proton-build")
            .selected_text(selected_text)
            .width(260.0)
            .show_ui(ui, |ui| {
                if ui.selectable_label(chosen.is_empty(), &automatic).clicked() {
                    app.settings.launch.proton.clear();
                    changed = true;
                }
                for build in &builds {
                    if ui
                        .selectable_label(chosen == build.name, label_of(build))
                        .clicked()
                    {
                        app.settings.launch.proton = build.name.clone();
                        changed = true;
                    }
                }
            });
        if ui.button(app.t("launch-proton-refresh")).clicked() {
            app.proton_builds = None;
        }
    });

    // What is missing, with the button that asks Steam for it.
    let missing = if builds.is_empty() {
        Some(("launch-no-proton", proton::RECOMMENDED_APP_ID))
    } else {
        match launch::proton_setup(&app.settings.launch) {
            Err(recof_core::Error::NoProtonRuntime(app_id)) => Some(("launch-no-runtime", app_id)),
            _ => None,
        }
    };
    if let Some((message, app_id)) = missing {
        ui.add_space(6.0);
        ui.label(egui::RichText::new(app.t(message)).color(theme::WARN));
        if ui.button(app.t("launch-install-with-steam")).clicked() {
            let link = format!("steam://install/{app_id}");
            if let Err(error) = recof_platform::open_in_shell(&link) {
                log::warn!("{link} could not be opened: {error}");
            }
            app.proton_builds = None;
        }
    }
    ui.add_space(10.0);

    let log_label = app.t("launch-proton-log");
    let log_help = app.t_args(
        "launch-proton-log-help",
        &[("path", app.paths.proton_dir().display().to_string())],
    );
    changed |= theme::checkbox(ui, &mut app.settings.launch.proton_log, log_label).changed();
    theme::help(ui, &log_help);
    ui.add_space(4.0);

    let bridge_label = app.t("launch-discord-bridge");
    let bridge_help = app.t("launch-discord-bridge-help");
    changed |= theme::checkbox(ui, &mut app.settings.launch.discord_bridge, bridge_label).changed();
    theme::help(ui, &bridge_help);
    ui.add_space(8.0);

    ui.label(app.t("launch-proton-env"));
    changed |= ui
        .add_sized(
            [ui.available_width(), 24.0],
            egui::TextEdit::singleline(&mut app.settings.launch.proton_env)
                .hint_text("PROTON_USE_WINED3D=1"),
        )
        .changed();
    theme::help(ui, &app.t("launch-proton-env-help"));

    if changed {
        app.save_settings();
    }
}

/// The options of one group of the cvar file.
fn group_options(app: &mut App, ui: &mut egui::Ui, file: &CvarFile, group: &str) {
    // What the game saved, so an option the user never set in the
    // launcher shows what the game will really use.
    let saved = app.saved_cvars();
    let mut changed = false;
    for (index, cvar) in file
        .cvars
        .iter()
        .filter(|cvar| cvar.group == group)
        .enumerate()
    {
        changed |= one_cvar(app, ui, cvar, &saved, index == 0);
    }
    if changed {
        app.save_settings();
    }
}

/// Extra arguments, the command line, and the way back to the defaults.
fn advanced_options(app: &mut App, ui: &mut egui::Ui, file: Option<&CvarFile>) {
    let extra_label = app.t("launch-extra-args");
    let extra_help = app.t("launch-extra-args-help");

    ui.label(
        egui::RichText::new(extra_label)
            .font(theme::bold(13.5))
            .color(theme::TEXT),
    );
    ui.add_space(2.0);
    if ui
        .add_sized(
            [ui.available_width(), 84.0],
            egui::TextEdit::multiline(&mut app.settings.launch.extra_args).desired_rows(4),
        )
        .changed()
    {
        app.save_settings();
    }
    theme::help(ui, &extra_help);

    if app.settings.look.show_command_line {
        ui.add_space(10.0);
        ui.label(
            egui::RichText::new(app.t("launch-preview"))
                .font(theme::bold(13.5))
                .color(theme::TEXT),
        );
        let args = launch::build(&app.settings.launch, &cvar_args(app));
        let exe = app
            .settings
            .install_path
            .as_ref()
            .map(|root| {
                root.join(recof_core::consts::GAME_EXE)
                    .display()
                    .to_string()
            })
            .unwrap_or_else(|| recof_core::consts::GAME_EXE.to_owned());
        let line = launch::preview(&exe, &args);
        let too_long = line.len() > launch::MAX_COMMAND_LINE;
        ui.label(
            egui::RichText::new(&line)
                .monospace()
                .size(11.5)
                .color(theme::TEXT_DIM),
        );
        if too_long {
            ui.label(
                egui::RichText::new(app.t_args(
                    "err-command-line-too-long",
                    &[
                        ("length", line.len().to_string()),
                        ("limit", launch::MAX_COMMAND_LINE.to_string()),
                    ],
                ))
                .color(theme::BAD),
            );
        }
    }

    ui.add_space(10.0);
    match file {
        Some(file) => {
            theme::help(ui, &app.t("launch-cvars-from-release"));
            if theme::button(ui, app.t("launch-cvars-defaults")).clicked() {
                app.settings.launch.cvars.extend(file.defaults());
                app.save_settings();
            }
        }
        None => theme::help(ui, &app.t("launch-cvars-none")),
    }
}

fn choose_resolution(app: &mut App, mode: DisplayMode) {
    app.settings.launch.width = Some(mode.width);
    app.settings.launch.height = Some(mode.height);
    // The widescreen flag follows the shape of the mode, which is what it
    // meant in the retail launcher, but the user can still override it.
    app.settings.launch.widescreen = mode.is_widescreen();
    app.save_settings();
}

/// Draws one option as a row and returns whether it changed.
fn one_cvar(
    app: &mut App,
    ui: &mut egui::Ui,
    cvar: &recof_core::launch::Cvar,
    saved: &std::collections::BTreeMap<String, String>,
    first: bool,
) -> bool {
    // A label the launcher has a translation for wins; otherwise the
    // English text the release shipped is used, so an option added after
    // this launcher was built is still readable.
    let label = match &cvar.key {
        Some(key) if app.translator.has(key) => app.t(key),
        _ => cvar.label_en.clone(),
    };
    let description = match &cvar.key {
        Some(key) => app
            .translator
            .attribute(key, "desc")
            .unwrap_or_else(|| cvar.desc_en.clone()),
        None => cvar.desc_en.clone(),
    };

    let current = cvar.current(&app.settings.launch.cvars, saved).to_owned();
    let mut changed = false;

    match cvar.kind {
        CvarKind::Bool | CvarKind::Flag => {
            option_row(ui, first, &label, &description, 40.0, |ui| {
                let mut on = current == "1";
                if theme::tick(ui, &mut on).changed() {
                    app.settings
                        .launch
                        .cvars
                        .insert(cvar.name.clone(), if on { "1" } else { "0" }.to_owned());
                    changed = true;
                }
            });
        }
        CvarKind::Int | CvarKind::Float => {
            option_row(ui, first, &label, &description, 220.0, |ui| {
                let mut text = current.clone();
                if ui
                    .add_sized([90.0, 24.0], egui::TextEdit::singleline(&mut text))
                    .changed()
                    && cvar.accepts(&text)
                {
                    app.settings.launch.cvars.insert(cvar.name.clone(), text);
                    changed = true;
                }
                if let (Some(min), Some(max)) = (cvar.min, cvar.max) {
                    theme::help(ui, &format!("{min} to {max}"));
                }
            });
        }
        CvarKind::Text => {
            option_row(ui, first, &label, &description, 220.0, |ui| {
                let mut text = current.clone();
                if ui
                    .add_sized([200.0, 24.0], egui::TextEdit::singleline(&mut text))
                    .changed()
                    && cvar.accepts(&text)
                {
                    app.settings.launch.cvars.insert(cvar.name.clone(), text);
                    changed = true;
                }
            });
        }
    }
    changed
}

#[cfg(test)]
mod tests {
    use recof_core::playtime::Playtime;

    /// The wording the stat row picks, without needing an App.
    fn bucket(played: &Playtime) -> &'static str {
        match played.days_since_last() {
            None => "never",
            Some(0) => "today",
            Some(1) => "yesterday",
            Some(_) => "days",
        }
    }

    fn seconds_ago(seconds: u64) -> Playtime {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        Playtime {
            last_played: Some(now - seconds),
            ..Default::default()
        }
    }

    #[test]
    fn a_copy_nobody_has_opened_says_never_rather_than_a_date() {
        assert_eq!(bucket(&Playtime::default()), "never");
    }

    #[test]
    fn the_last_launch_reads_in_words() {
        assert_eq!(bucket(&seconds_ago(60)), "today");
        assert_eq!(bucket(&seconds_ago(86_400 + 60)), "yesterday");
        assert_eq!(bucket(&seconds_ago(86_400 * 9)), "days");
    }

    #[test]
    fn an_hour_boundary_does_not_read_as_sixty_minutes() {
        // "1 h 0 min" is right and "0 h 60 min" is not, which is the
        // whole reason the split is done in one place.
        let played = Playtime {
            seconds: 3_600,
            ..Default::default()
        };
        assert_eq!(played.hours_and_minutes(), (1, 0));
    }
}
