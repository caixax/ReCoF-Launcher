//! The screen the launcher opens on once something is installed, and
//! the launch options.
//!
//! The main screen is a banner, the wordmark over the picture, and under
//! it the group the launcher is opened for: the play button, the menu
//! with the other ways to start, where things stand, and the figures
//! (what is installed, when it was last played, for how long, and the
//! achievements). The pages are in the sidebar (chrome.rs).

use egui::{pos2, vec2, Align, Color32, Layout, Rect, Sense, UiBuilder};

use recof_core::launch::{self, CvarFile, CvarKind, LaunchProblem};
use recof_platform::DisplayMode;

use crate::app::{App, Confirm, ConfirmAction, Notice, Screen};
use crate::theme;

/// The group under the banner: its margins, the row of buttons, the gap
/// and the figures.
const PANEL: f32 = 14.0 + 40.0 + 12.0 + 54.0 + 14.0;

/// Between the banner and the group.
const GAP: f32 = 8.0;

pub fn home(app: &mut App, ui: &mut egui::Ui) {
    let full = ui.available_rect_before_wrap();
    let banner_height = (full.height() - PANEL - GAP).max(120.0).round();
    let banner = Rect::from_min_size(full.min, vec2(full.width(), banner_height));
    let panel = Rect::from_min_max(pos2(full.left(), banner.bottom() + GAP), full.max);
    ui.advance_cursor_after_rect(full);

    paint_banner(app, ui, banner);
    // Nothing installed yet is a different group: there is no version to
    // show, nothing has been played, and the only useful thing to offer
    // is the way in.
    if app.installed.is_none() {
        nothing_installed(app, ui, panel);
    } else {
        actions_panel(app, ui, panel);
    }
}

fn nothing_installed(app: &mut App, ui: &mut egui::Ui, rect: Rect) {
    theme::paint(ui.painter(), theme::etched(rect, theme::SURFACE));
    let mut row = ui.new_child(
        UiBuilder::new()
            .max_rect(rect.shrink(14.0))
            .layout(Layout::left_to_right(Align::Center)),
    );
    row.label(
        egui::RichText::new(app.t("home-no-install"))
            .size(14.0)
            .color(theme::WARN),
    );
    row.with_layout(Layout::right_to_left(Align::Center), |ui| {
        if theme::primary_button(ui, &app.t("home-install-now")).clicked() {
            app.screen = Screen::Detect;
        }
    });
}

/// The picture in a sunken frame, shaded where the wordmark sits, and the
/// wordmark.
fn paint_banner(app: &App, ui: &egui::Ui, rect: Rect) {
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, Color32::BLACK);
    let inner = rect.shrink(1.0);

    match app.hero() {
        Some(hero) => {
            let uv = crate::brand::cover_right(hero.size_vec2(), inner.size());
            painter.image(hero.id(), inner, uv, Color32::WHITE);
            // The setting was made for a picture behind the whole window;
            // in the banner the shade on the left does most of the work.
            let dim = app.settings.look.dim().clamp(0.0, 1.0) * 0.5;
            painter.rect_filled(inner, 0.0, Color32::from_black_alpha((dim * 255.0) as u8));
        }
        None => crate::brand::paint_background(ui, inner, None, 0.0, None),
    }

    painter.add(theme::hgradient(
        Rect::from_min_max(
            inner.min,
            pos2(inner.left() + inner.width() * 0.6, inner.bottom()),
        ),
        Color32::from_black_alpha(220),
        Color32::TRANSPARENT,
    ));
    if let Some(grain) = app.grain() {
        grain.paint(ui, inner, 0.6);
    }

    let left = inner.left() + (inner.width() * 0.05).clamp(20.0, 48.0);
    match app.wordmark() {
        Some(logo) => {
            let size = logo.size_vec2();
            // A wide logo: up to most of the banner's width, never more
            // than half its height, and never larger than it was drawn.
            let scale = (inner.width() * 0.62 / size.x)
                .min(inner.height() * 0.5 / size.y)
                .min(1.0);
            let shown = size * scale;
            let at = Rect::from_min_size(pos2(left, inner.center().y - shown.y / 2.0), shown);
            painter.image(
                logo.id(),
                at,
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        }
        None => {
            let width = inner.width() * 0.8;
            let height = crate::brand::wordmark_height(width);
            crate::brand::wordmark_at(
                &painter,
                pos2(left, (inner.center().y - height / 2.0).round()),
                width,
            );
        }
    }

    painter.extend(theme::edges(rect, theme::SHADOW, theme::LIGHT));
}

/// The group under the banner: the play button, the menu beside it,
/// where things stand, and the figures under them.
fn actions_panel(app: &mut App, ui: &mut egui::Ui, rect: Rect) {
    theme::paint(ui.painter(), theme::etched(rect, theme::SURFACE));
    let inner = rect.shrink(14.0);
    let row = Rect::from_min_size(inner.min, vec2(inner.width(), 40.0));
    let figures = Rect::from_min_max(
        pos2(inner.left(), row.bottom() + 12.0),
        pos2(
            inner.right(),
            (row.bottom() + 12.0 + 54.0).min(inner.bottom()),
        ),
    );

    let mut row_ui = ui.new_child(
        UiBuilder::new()
            .max_rect(row)
            .layout(Layout::left_to_right(Align::Center)),
    );
    buttons(app, &mut row_ui);
    stats(app, ui, figures);
}

/// The row: the play button, the menu, and where things stand.
///
/// When a ReCoF update is out, the play button becomes the update button,
/// so the update cannot be missed, and playing the installed version is
/// still in the menu beside it.
fn buttons(app: &mut App, ui: &mut egui::Ui) {
    let update = crate::screens::updates::recof_update(app)
        .filter(|(_, needs_newer)| !needs_newer)
        .map(|(available, _)| available);

    let install_root = app.settings.install_path.clone();
    let enabled = install_root.is_some() && !app.worker.is_busy();
    let label = match &update {
        Some(available) => app.t_args(
            "home-update-to",
            &[("version", available.version.to_string())],
        ),
        None => app.t("home-play"),
    };

    if play_button(ui, &label, enabled).clicked() {
        match &update {
            Some(available) => crate::screens::updates::start_recof_update(app, available),
            None => {
                if let Some(root) = install_root {
                    let ctx = ui.ctx().clone();
                    start_game(app, &ctx, &root);
                }
            }
        }
    }
    ui.add_space(6.0);
    more_menu(app, ui, update.is_some());

    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        where_things_stand(app, ui);
    });
}

/// The right of the row: the progress of what is running, a ReCoF
/// update, the game running, or ready to play.
fn where_things_stand(app: &mut App, ui: &mut egui::Ui) {
    if app.progress.is_some() {
        let width = ui.available_width().min(360.0);
        ui.allocate_ui_with_layout(vec2(width, 40.0), Layout::top_down(Align::Min), |ui| {
            crate::screens::updates::progress_compact(app, ui)
        });
        return;
    }

    if app.game_running {
        status_line(ui, theme::GOOD, &app.t("home-running"));
        return;
    }

    if let Some((available, needs_newer)) = crate::screens::updates::recof_update(app) {
        if theme::button(ui, app.t("update-changelog")).clicked() {
            app.recof_notes_popup = true;
        }
        ui.add_space(4.0);
        let line = app.t_args(
            "home-update-available",
            &[("version", available.version.to_string())],
        );
        let shown = status_line(ui, theme::WARN, &line);
        if needs_newer {
            let needed = app
                .installed
                .as_ref()
                .map(|state| state.manifest.min_launcher.to_string())
                .unwrap_or_default();
            shown.on_hover_text(app.t_args("update-launcher-first", &[("needed", needed)]));
        }
        return;
    }

    status_line(ui, theme::GOOD, &app.t("home-ready"));
}

/// A small square in the colour of the state, and a line of text.
fn status_line(ui: &mut egui::Ui, colour: Color32, text: &str) -> egui::Response {
    let room = (ui.available_width() - 20.0).clamp(60.0, 360.0);
    let galley = theme::one_line(ui.painter(), text, theme::regular(13.0), theme::TEXT, room);
    let size = vec2(galley.size().x + 18.0, galley.size().y.max(14.0));
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter();
    let square = Rect::from_min_size(
        pos2(rect.left(), (rect.center().y - 4.0).round()),
        vec2(8.0, 8.0),
    );
    painter.rect_filled(square, 0.0, colour);
    painter.extend(theme::edges(
        square,
        colour.gamma_multiply(1.3),
        theme::SHADOW,
    ));
    painter.galley(
        pos2(rect.left() + 16.0, rect.center().y - galley.size().y / 2.0),
        galley,
        theme::TEXT,
    );
    response
}

/// The button the screen is built around: solid red, a play mark and the
/// label in capitals.
fn play_button(ui: &mut egui::Ui, label: &str, enabled: bool) -> egui::Response {
    const HEIGHT: f32 = 40.0;
    /// Room for the mark and the padding on both sides.
    const AROUND: f32 = 66.0;
    /// Never narrower than this, so a short label still reads as the
    /// main button rather than as one more small one.
    const NARROWEST: f32 = 170.0;

    let text = label.to_uppercase();
    // Measured rather than assumed: the label is a different length in
    // every language.
    let galley = theme::spaced(ui.painter(), &text, theme::bold(14.0), theme::TEXT, 1.0);
    let width = (galley.size().x + AROUND).max(NARROWEST).round();
    let size = vec2(width.min(ui.available_width().max(NARROWEST)), HEIGHT);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(size, sense);
    let painter = ui.painter();

    let face = if enabled {
        theme::face_for(&response, true)
    } else {
        &theme::BUTTON_OFF
    };
    theme::paint(painter, theme::raised(rect, face));

    let nudge = if enabled && response.is_pointer_button_down_on() {
        vec2(1.0, 1.0)
    } else {
        vec2(0.0, 0.0)
    };
    let colour = if enabled {
        theme::TEXT
    } else {
        theme::TEXT_DIM
    };
    let mark = pos2(rect.left() + 20.0, rect.center().y.round()) + nudge;
    painter.add(egui::Shape::convex_polygon(
        vec![
            mark + vec2(0.0, -6.0),
            mark + vec2(10.0, 0.0),
            mark + vec2(0.0, 6.0),
        ],
        colour,
        egui::Stroke::NONE,
    ));
    let at = pos2(
        rect.left() + 40.0,
        (rect.center().y - galley.size().y / 2.0).round(),
    ) + nudge;
    painter.galley_with_override_text_color(at, galley, colour);
    response
}

/// The figures under the buttons, in columns with a groove between.
fn stats(app: &App, ui: &egui::Ui, rect: Rect) {
    let painter = ui.painter().clone();
    theme::paint(&painter, theme::sunken(rect, theme::INSET));

    let mut figures = vec![
        (app.t("home-stat-version"), version_text(app)),
        (app.t("home-stat-last-played"), last_played_text(app)),
        (app.t("home-stat-playtime"), playtime_text(app)),
    ];
    // Only when the installed ReCoF ships a list of achievements: an older
    // one has none to count.
    if let Some((unlocked, total)) = crate::screens::achievements::summary(app) {
        figures.push((
            app.t("home-stat-achievements"),
            format!("{unlocked} / {total}"),
        ));
    }

    let width = rect.width() / figures.len() as f32;
    for (index, (label, value)) in figures.iter().enumerate() {
        let left = (rect.left() + width * index as f32).round();
        if index > 0 {
            painter.rect_filled(
                Rect::from_min_max(
                    pos2(left, rect.top() + 8.0),
                    pos2(left + 1.0, rect.bottom() - 8.0),
                ),
                0.0,
                theme::SHADOW,
            );
            painter.rect_filled(
                Rect::from_min_max(
                    pos2(left + 1.0, rect.top() + 8.0),
                    pos2(left + 2.0, rect.bottom() - 8.0),
                ),
                0.0,
                theme::LIGHT.gamma_multiply(0.5),
            );
        }
        let room = width - 24.0;
        let caption = theme::spaced_cut(
            &painter,
            &label.to_uppercase(),
            theme::bold(10.5),
            theme::LABEL,
            0.8,
            room,
        );
        painter.galley(pos2(left + 12.0, rect.top() + 10.0), caption, theme::LABEL);
        let figure = theme::one_line(&painter, value, theme::regular(14.5), theme::TEXT, room);
        painter.galley(pos2(left + 12.0, rect.top() + 27.0), figure, theme::TEXT);
    }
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

/// Which version is installed, and on which channel.
fn version_text(app: &App) -> String {
    match app.installed.as_ref() {
        Some(state) => format!(
            "{} ({})",
            state.version,
            app.t(channel_key(state.channel)).to_lowercase()
        ),
        None => String::new(),
    }
}

/// The menu beside the play button, for the things that are not the
/// thing the screen is for.
fn more_menu(app: &mut App, ui: &mut egui::Ui, offering_update: bool) {
    let button = menu_button(ui, &app.t("home-more"));

    let without_update = app.t("home-play-without-update");
    let join = app.t("home-join");
    let vanilla = app.t("home-play-vanilla");
    let options = app.t("launch-options-title");
    let check = app.t("updates-check-now");
    let busy = app.update_checking;
    let can_play = !app.worker.is_busy();
    // A launcher update the user skipped, or a restart put off, stays one
    // click away.
    let launcher_update = app
        .updates
        .launcher
        .as_ref()
        .filter(|_| !app.launcher_popup)
        .map(|available| {
            app.t_args(
                "home-launcher-update-short",
                &[("version", available.version.to_string())],
            )
        });
    let restart = (app.self_update_ready.is_some() && !app.restart_popup)
        .then(|| app.t("update-restart-now"));
    let mut open_launcher_update = false;
    let mut open_restart = false;
    let mut play_installed = false;
    let mut open_join = false;
    let mut play_vanilla = false;
    let mut open_options = false;
    let mut check_updates = false;

    egui::Popup::menu(&button).show(|ui| {
        ui.set_min_width(220.0);
        if offering_update {
            ui.add_enabled_ui(can_play, |ui| {
                play_installed = ui.button(without_update).clicked();
            });
        }
        ui.add_enabled_ui(can_play, |ui| {
            open_join = ui.button(join).clicked();
        });
        play_vanilla = ui.button(vanilla).clicked();
        open_options = ui.button(options).clicked();
        ui.add_enabled_ui(!busy, |ui| {
            check_updates = ui.button(check).clicked();
        });
        if let Some(label) = launcher_update {
            open_launcher_update = ui.button(label).clicked();
        }
        if let Some(label) = restart {
            open_restart = ui.button(label).clicked();
        }
    });

    if open_launcher_update {
        app.launcher_popup = true;
    }
    if open_restart {
        app.restart_popup = true;
    }

    if play_installed {
        if let Some(root) = app.settings.install_path.clone() {
            let ctx = ui.ctx().clone();
            start_game(app, &ctx, &root);
        }
    }
    if open_join {
        app.join_window = Some(app.settings.launch.last_server.clone());
    }
    if open_options {
        app.screen = Screen::LaunchOptions;
    }
    if check_updates {
        crate::screens::updates::check_now(app);
    }
    if play_vanilla {
        if let Err(error) = launch::play_vanilla() {
            let id = error.message_id();
            let args = error.message_args();
            app.show_error(id, &args);
        }
    }
}

/// The button that opens the menu, with its arrow.
fn menu_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), theme::regular(13.0), theme::TEXT);
    let size = vec2((galley.size().x + 40.0).round(), 40.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let painter = ui.painter();
    theme::paint(
        painter,
        theme::raised(rect, theme::face_for(&response, false)),
    );
    let nudge = if response.is_pointer_button_down_on() {
        vec2(1.0, 1.0)
    } else {
        vec2(0.0, 0.0)
    };
    let at = pos2(
        rect.left() + 12.0,
        (rect.center().y - galley.size().y / 2.0).round(),
    ) + nudge;
    painter.galley(at, galley, theme::TEXT);
    let tip = pos2(rect.right() - 16.0, rect.center().y.round() + 1.0) + nudge;
    painter.add(egui::Shape::convex_polygon(
        vec![
            tip + vec2(-4.0, -2.0),
            tip + vec2(4.0, -2.0),
            tip + vec2(0.0, 2.0),
        ],
        theme::TEXT,
        egui::Stroke::NONE,
    ));
    response
}

fn channel_key(channel: recof_core::manifest::Channel) -> &'static str {
    match channel {
        recof_core::manifest::Channel::Stable => "channel-stable",
        recof_core::manifest::Channel::Beta => "channel-beta",
    }
}

fn start_game(app: &mut App, ctx: &egui::Context, install_root: &std::path::Path) {
    // A join the user backed out of (cancelling a warning) is not carried
    // into a normal launch.
    app.join_address = None;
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
