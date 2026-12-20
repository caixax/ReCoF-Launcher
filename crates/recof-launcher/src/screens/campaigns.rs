//! The Campaigns page: the custom campaigns of the install, installing one
//! from a zip into a folder of its own, removing one.
//!
//! ReCoF plays a campaign from `cryoffear/custom/<folder>/`, so its files
//! never mix with the game's or another campaign's. A campaign extracted
//! into `cryoffear/` the old way is listed but not removed: its files cannot
//! be told apart from the game's. The work is in `recof_core::campaigns`.

use recof_core::campaigns::{Campaign, Installed, Place};

use crate::app::{App, Confirm, ConfirmAction, Notice};
use crate::theme;
use crate::worker::Job;

/// What the page has read and done.
#[derive(Default)]
pub struct CampaignsState {
    /// The campaigns, once read.
    pub list: Option<Vec<Campaign>>,
    loading: bool,
    again: bool,
    /// The last install, for the files it left out.
    pub last: Option<Installed>,
}

/// Reads the campaigns again, in the background.
pub fn reload(app: &mut App) {
    let Some(install_root) = app.settings.install_path.clone() else {
        app.campaigns.list = None;
        return;
    };
    if app.campaigns.loading {
        app.campaigns.again = true;
        return;
    }
    app.campaigns.loading = true;
    app.campaigns.again = false;
    app.worker
        .send_background(Job::ListCampaigns { install_root });
}

/// A read finished.
pub fn loaded(app: &mut App, list: Vec<Campaign>) {
    app.campaigns.list = Some(list);
    app.campaigns.loading = false;
    if app.campaigns.again {
        reload(app);
    }
}

/// An install finished.
pub fn installed(app: &mut App, done: Installed) {
    app.notice = Some(Notice::good(app.t_args(
        "campaigns-installed",
        &[
            ("name", done.folder.clone()),
            ("count", done.files.to_string()),
        ],
    )));
    app.campaigns.last = Some(done);
    reload(app);
}

/// A remove finished.
pub fn removed(app: &mut App, folder: String) {
    app.notice = Some(Notice::good(
        app.t_args("campaigns-removed", &[("name", folder)]),
    ));
    app.campaigns.last = None;
    reload(app);
}

/// The size in megabytes, one decimal.
fn megabytes(bytes: u64) -> String {
    format!("{:.1} MB", bytes as f64 / 1_048_576.0)
}

/// The line under a campaign's name: where it is, its size, its first map
/// and its saves.
fn details(app: &App, campaign: &Campaign) -> String {
    let mut parts = vec![match &campaign.place {
        Place::Folder(folder) => format!("custom/{folder}"),
        Place::Loose => app.t("campaigns-loose"),
        Place::Game => app.t("campaigns-game"),
    }];
    if let Some(size) = campaign.size {
        parts.push(megabytes(size));
    }
    if campaign.manifest_path.is_none() {
        parts.push(app.t("campaigns-no-manifest"));
    } else if !campaign.manifest.first_map.is_empty() {
        parts.push(app.t_args(
            "campaigns-first-map",
            &[("map", campaign.manifest.first_map.clone())],
        ));
    }
    if campaign.saves > 0 {
        parts.push(app.t_args("campaigns-saves", &[("count", campaign.saves.to_string())]));
    }
    parts.join("  \u{00b7}  ")
}

/// Draws the page.
pub fn page(app: &mut App, ui: &mut egui::Ui) {
    theme::page_title(
        ui,
        &app.t("campaigns-title"),
        Some(&app.t("campaigns-subtitle")),
    );
    if app.campaigns.list.is_none() && !app.campaigns.loading {
        reload(app);
    }
    let install_root = app.settings.install_path.clone();
    let idle = !app.worker.is_busy() && install_root.is_some();

    ui.horizontal(|ui| {
        if theme::button_enabled(ui, idle, format!("{}...", app.t("campaigns-install"))).clicked() {
            let picked = rfd::FileDialog::new()
                .set_title(app.t("campaigns-install"))
                .add_filter("zip", &["zip"])
                .pick_file();
            if let (Some(archive), Some(install_root)) = (picked, install_root.clone()) {
                app.notice = Some(Notice::info(app.t("campaigns-installing")));
                app.worker.send(Job::InstallCampaign {
                    archive,
                    install_root,
                });
            }
        }
        if theme::button_enabled(ui, install_root.is_some(), app.t("campaigns-open-folder"))
            .clicked()
        {
            if let Some(root) = &install_root {
                let folder = root
                    .join(recof_core::consts::GAME_DIR)
                    .join(recof_core::campaigns::CUSTOM_DIR);
                if let Err(error) = std::fs::create_dir_all(&folder) {
                    log::warn!("{} could not be made: {error}", folder.display());
                }
                if let Err(error) = recof_platform::open_in_shell(&folder.display().to_string()) {
                    log::warn!("the campaigns folder could not be opened: {error}");
                }
            }
        }
        if theme::button_enabled(ui, install_root.is_some(), app.t("campaigns-refresh")).clicked() {
            reload(app);
        }
    });
    ui.add_space(8.0);

    let Some(list) = app.campaigns.list.clone() else {
        theme::help(ui, &app.t("campaigns-reading"));
        return;
    };

    // room under the list for the files the last install left out
    let reserve = if app
        .campaigns
        .last
        .as_ref()
        .is_some_and(|l| !l.skipped.is_empty())
    {
        36.0
    } else {
        4.0
    };
    let mut remove: Option<String> = None;
    let mut play: Option<String> = None;
    egui::ScrollArea::vertical()
        .auto_shrink([false, true])
        .max_height((ui.available_height() - reserve).max(120.0))
        .show(ui, |ui| {
            theme::card(ui, |ui| {
                if list.is_empty() {
                    theme::body(ui, &app.t("campaigns-none"));
                }
                for (i, campaign) in list.iter().enumerate() {
                    if i > 0 {
                        theme::rule(ui);
                    }
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            let mut title = campaign.name();
                            if !campaign.manifest.author.is_empty() {
                                title = app.t_args(
                                    "campaigns-by",
                                    &[
                                        ("title", title),
                                        ("author", campaign.manifest.author.clone()),
                                    ],
                                );
                            }
                            ui.label(
                                egui::RichText::new(title)
                                    .font(theme::bold(13.0))
                                    .color(theme::TEXT),
                            );
                            theme::help(ui, &details(app, campaign));
                        });
                        if let Place::Folder(folder) = &campaign.place {
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    // one button for a folder with several .custom files
                                    let first = list.iter().position(|c| c.place == campaign.place)
                                        == Some(i);
                                    if first
                                        && theme::button_enabled(
                                            ui,
                                            idle,
                                            app.t("campaigns-remove"),
                                        )
                                        .clicked()
                                    {
                                        remove = Some(folder.clone());
                                    }
                                    // Play: ReCoF on the campaign's own menu, for a folder name
                                    // the engine's command line takes as one word
                                    let playable = campaign.manifest_path.is_some()
                                        && recof_core::campaigns::is_plain_folder(folder);
                                    if first
                                        && theme::button_enabled(
                                            ui,
                                            idle && playable,
                                            app.t("campaigns-play"),
                                        )
                                        .clicked()
                                    {
                                        play = Some(folder.clone());
                                    }
                                },
                            );
                        }
                    });
                }
            });
        });

    if let Some(last) = &app.campaigns.last {
        if !last.skipped.is_empty() {
            ui.add_space(6.0);
            let shown: Vec<&str> = last.skipped.iter().take(6).map(String::as_str).collect();
            let mut text = app.t_args(
                "campaigns-skipped",
                &[
                    ("count", last.skipped.len().to_string()),
                    ("files", shown.join(", ")),
                ],
            );
            if last.skipped.len() > shown.len() {
                text.push_str(", ...");
            }
            theme::help(ui, &text);
        }
    }

    if let (Some(folder), Some(root)) = (play, install_root.clone()) {
        let ctx = ui.ctx().clone();
        crate::screens::home::start_campaign(app, &ctx, &root, &folder);
    }

    if let Some(folder) = remove {
        app.confirm = Some(Confirm::new(
            app.t_args("campaigns-remove-question", &[("name", folder.clone())]),
            app.t("campaigns-remove"),
            ConfirmAction::RemoveCampaign { folder },
        ));
    }
}
