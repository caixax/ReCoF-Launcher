//! The achievements page, and the count on the main screen.
//!
//! Everything shown comes from two files the launcher only reads: the
//! list the installed ReCoF ships next to `cof.exe`, and the signed file
//! the game keeps for each Steam account in `%APPDATA%\ReCoF\achievements`.
//! Both are read on a background thread, when the launcher starts, when
//! the page opens and every few seconds while the game runs, so the page
//! fills in as achievements are unlocked.

use std::collections::BTreeMap;
use std::path::Path;

use recof_core::achievements::{self, AccountFile, Achievement, Snapshot, Status, Unlocked};
use recof_core::steam::accounts;

use crate::app::{App, Screen};
use crate::icon::Icon;
use crate::theme;
use crate::worker::Job;

/// Room on the right of a row for the date and the tags.
const META_WIDTH: f32 = 200.0;
/// The row's icon, square, and the space after it.
const ICON_SIDE: f32 = 22.0;
const ICON_GAP: f32 = 10.0;
/// Text sizes of the name, the description and the date.
const NAME_SIZE: f32 = 14.5;
const DESCRIPTION_SIZE: f32 = 12.5;
const DATE_SIZE: f32 = 12.0;
/// Between the name and the description, and between the date and the tags.
const LINE_GAP: f32 = 2.0;
const META_GAP: f32 = 4.0;
/// The height of the line of tags.
const TAG_LINE: f32 = 18.0;

/// What a read found, with the dates already in the player's time zone.
#[derive(Debug, Clone, Default)]
pub struct Achievements {
    pub snapshot: Snapshot,
    /// The local date of every unlock time in the snapshot.
    pub dates: BTreeMap<i64, String>,
}

/// Which achievements the page lists.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Filter {
    #[default]
    All,
    Unlocked,
    Locked,
}

impl Filter {
    const ALL: [Filter; 3] = [Filter::All, Filter::Unlocked, Filter::Locked];

    fn key(self) -> &'static str {
        match self {
            Filter::All => "achievements-filter-all",
            Filter::Unlocked => "achievements-filter-unlocked",
            Filter::Locked => "achievements-filter-locked",
        }
    }

    fn keeps(self, unlocked: bool) -> bool {
        match self {
            Filter::All => true,
            Filter::Unlocked => unlocked,
            Filter::Locked => !unlocked,
        }
    }
}

/// The page's state on [`App`].
#[derive(Debug, Default)]
pub struct AchievementsState {
    /// The last read, once one has finished.
    pub loaded: Option<Achievements>,
    /// A read is under way.
    pub loading: bool,
    /// Another read was asked for while one was under way.
    pub again: bool,
    /// The account the player picked, for this run of the launcher only.
    pub account: Option<String>,
    pub filter: Filter,
}

/// Reads the list and the files again, on a background thread, unless a
/// read is already under way, in which case one more follows it.
pub fn reload(app: &mut App) {
    let Some(root) = app.settings.install_path.clone() else {
        app.achievements.loaded = None;
        return;
    };
    if app.achievements.loading {
        app.achievements.again = true;
        return;
    }
    app.achievements.loading = true;
    app.achievements.again = false;
    app.worker.send_background(Job::LoadAchievements {
        list: root.join(achievements::LIST_FILE),
    });
}

/// A read finished.
pub fn loaded(app: &mut App, found: Achievements) {
    app.achievements.loaded = Some(found);
    app.achievements.loading = false;
    if app.achievements.again {
        reload(app);
    }
}

/// The read itself, on the background thread.
pub fn load(list: &Path) -> Achievements {
    let dir = achievements::files_dir().unwrap_or_else(|error| {
        log::warn!("the achievements folder could not be found: {error}");
        std::path::PathBuf::new()
    });
    let steam = accounts::find();
    let key = achievements::official_key();
    let snapshot = achievements::snapshot(list, &dir, &steam, key.as_ref());

    let dates = snapshot
        .files
        .iter()
        .flat_map(|file| file.status.unlocked())
        .map(|entry| (entry.time, local_date(entry.time)))
        .collect();
    Achievements { snapshot, dates }
}

/// A date as `YYYY-MM-DD` in the player's time zone, which reads the same
/// in every language. UTC when the system cannot say.
fn local_date(time: i64) -> String {
    match recof_platform::local_date(time) {
        Ok((year, month, day)) => format!("{year:04}-{month:02}-{day:02}"),
        Err(_) => crate::format_rfc3339(time)[..10].to_owned(),
    }
}

/// The file the page shows: the account the player picked, else the one
/// the read chose.
fn chosen<'a>(found: &'a Achievements, picked: Option<&str>) -> Option<&'a AccountFile> {
    let files = &found.snapshot.files;
    picked
        .and_then(|steamid| files.iter().find(|file| file.steamid == steamid))
        .or_else(|| found.snapshot.preferred.and_then(|index| files.get(index)))
}

/// Unlocked and total, for the main screen, when the installed ReCoF has
/// achievements at all.
pub fn summary(app: &App) -> Option<(usize, usize)> {
    let found = app.achievements.loaded.as_ref()?;
    let list = found.snapshot.list.as_ref()?;
    let unlocked = chosen(found, app.achievements.account.as_deref())
        .map(|file| list.unlocked_count(file.status.unlocked()))
        .unwrap_or(0);
    Some((unlocked, list.total()))
}

pub fn page(app: &mut App, ui: &mut egui::Ui) {
    // Taken out while drawing, so the page can read the translations on
    // the app and change its own state at the same time.
    let mut state = std::mem::take(&mut app.achievements);
    let back = draw(app, &mut state, ui);
    app.achievements = state;
    if back {
        app.screen = Screen::Home;
    }
}

/// Draws the page and returns whether Back was pressed.
fn draw(app: &App, state: &mut AchievementsState, ui: &mut egui::Ui) -> bool {
    let mut back = false;
    ui.horizontal(|ui| {
        back = ui.button(app.t("button-back")).clicked();
        ui.add_space(6.0);
        ui.label(
            egui::RichText::new(app.t("achievements-title"))
                .size(18.0)
                .strong(),
        );
        let several = state
            .loaded
            .as_ref()
            .is_some_and(|found| found.snapshot.list.is_some() && found.snapshot.files.len() > 1);
        if several {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                account_picker(app, state, ui);
            });
        }
    });
    theme::rule(ui);

    let Some(found) = &state.loaded else {
        return back;
    };
    let Some(list) = &found.snapshot.list else {
        theme::help(ui, &app.t("achievements-no-list"));
        return back;
    };
    let file = chosen(found, state.account.as_deref());
    let status = file.map(|file| &file.status);
    let unlocked: &[Unlocked] = status.map(Status::unlocked).unwrap_or(&[]);

    let unlocked_count = list.unlocked_count(unlocked);
    header(app, ui, status, unlocked_count, list.total());
    ui.add_space(10.0);

    let mut filter = state.filter;
    ui.horizontal(|ui| {
        for choice in Filter::ALL {
            let count = match choice {
                Filter::All => list.total(),
                Filter::Unlocked => unlocked_count,
                Filter::Locked => list.total() - unlocked_count,
            };
            let label = format!("{}  {count}", app.t(choice.key()));
            if ui.selectable_label(filter == choice, label).clicked() {
                filter = choice;
            }
        }
    });
    state.filter = filter;
    ui.add_space(6.0);

    let find = |id: &str| unlocked.iter().find(|entry| entry.id == id);
    egui::ScrollArea::vertical()
        .id_salt("achievements")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let mut shown = false;
            for section in list.sections() {
                let rows: Vec<(&Achievement, Option<&Unlocked>)> = section
                    .achievements
                    .iter()
                    .map(|achievement| (*achievement, find(&achievement.id)))
                    .filter(|(_, entry)| filter.keeps(entry.is_some()))
                    .collect();
                if rows.is_empty() {
                    continue;
                }
                if shown {
                    ui.add_space(14.0);
                }
                shown = true;

                let done = section
                    .achievements
                    .iter()
                    .filter(|achievement| find(&achievement.id).is_some())
                    .count();
                section_header(
                    ui,
                    Icon::for_category(section.icon),
                    section.name,
                    done,
                    section.achievements.len(),
                );
                for (achievement, entry) in rows {
                    row(app, ui, &found.dates, achievement, entry);
                    ui.add_space(6.0);
                }
            }
            if !shown {
                theme::help(ui, &app.t("achievements-filter-empty"));
            }
        });
    back
}

/// The list of accounts that have a file, by their Steam name.
fn account_picker(app: &App, state: &mut AchievementsState, ui: &mut egui::Ui) {
    let Some(found) = &state.loaded else {
        return;
    };
    let current = chosen(found, state.account.as_deref()).map(|file| file.steamid.clone());
    let name = |file: &AccountFile| file.persona.clone().unwrap_or_else(|| file.steamid.clone());
    let selected = found
        .snapshot
        .files
        .iter()
        .find(|file| Some(&file.steamid) == current.as_ref())
        .map(name)
        .unwrap_or_default();

    let mut picked = None;
    egui::ComboBox::from_id_salt("achievements-account")
        .selected_text(selected)
        .width(200.0)
        .show_ui(ui, |ui| {
            for file in &found.snapshot.files {
                let is_current = Some(&file.steamid) == current.as_ref();
                if ui
                    .selectable_label(is_current, name(file))
                    .on_hover_text(&file.steamid)
                    .clicked()
                {
                    picked = Some(file.steamid.clone());
                }
            }
        });
    theme::help(ui, &app.t("achievements-account"));
    if picked.is_some() {
        state.account = picked;
    }
}

/// The count, the bar and what the file turned out to be.
fn header(app: &App, ui: &mut egui::Ui, status: Option<&Status>, done: usize, total: usize) {
    theme::card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(30.0, 30.0), egui::Sense::hover());
            Icon::Trophy.paint(ui.painter(), rect, theme::WARN);
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(format!("{done} / {total}"))
                    .font(egui::FontId::new(
                        26.0,
                        egui::FontFamily::Name(crate::brand::DISPLAY.into()),
                    ))
                    .color(theme::TEXT),
            );
            ui.with_layout(
                egui::Layout::right_to_left(egui::Align::Center),
                |ui| match status {
                    Some(Status::Verified(_)) => badge(
                        ui,
                        Some(Icon::Verified),
                        &app.t("achievements-verified"),
                        theme::GOOD,
                    ),
                    Some(Status::Modified) => badge(
                        ui,
                        Some(Icon::Warning),
                        &app.t("achievements-modified"),
                        theme::BAD,
                    ),
                    Some(Status::Unverified(_)) => badge(
                        ui,
                        Some(Icon::Question),
                        &app.t("achievements-unverified"),
                        theme::TEXT_DIM,
                    ),
                    None => badge(ui, None, &app.t("achievements-none-yet"), theme::TEXT_DIM),
                },
            );
        });
        ui.add_space(8.0);
        progress_bar(
            ui,
            if total == 0 {
                0.0
            } else {
                done as f32 / total as f32
            },
        );

        let explain = match status {
            Some(Status::Modified) => Some(("achievements-modified-help", theme::BAD)),
            Some(Status::Unverified(_)) => Some(("achievements-unverified-help", theme::TEXT_DIM)),
            _ => None,
        };
        if let Some((key, colour)) = explain {
            ui.add_space(8.0);
            ui.label(egui::RichText::new(app.t(key)).size(12.5).color(colour));
        }
    });
}

fn progress_bar(ui: &mut egui::Ui, fraction: f32) {
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 6.0), egui::Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, egui::CornerRadius::same(3), theme::BORDER);
    let fraction = fraction.clamp(0.0, 1.0);
    if fraction > 0.0 {
        let filled =
            egui::Rect::from_min_size(rect.min, egui::vec2(rect.width() * fraction, rect.height()));
        painter.rect_filled(filled, egui::CornerRadius::same(3), theme::ACCENT_HOVER);
    }
}

/// A small outlined label with an icon, for what the file turned out to be.
fn badge(ui: &mut egui::Ui, glyph: Option<Icon>, text: &str, colour: egui::Color32) {
    let font = egui::FontId::proportional(13.0);
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, colour);
    let icon_room = if glyph.is_some() { 20.0 } else { 0.0 };
    let size = egui::vec2(galley.size().x + icon_room + 22.0, 26.0);
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    let painter = ui.painter();
    painter.rect_stroke(
        rect,
        egui::CornerRadius::same(13),
        egui::Stroke::new(1.0, colour.gamma_multiply(0.7)),
        egui::StrokeKind::Inside,
    );
    let mut left = rect.left() + 11.0;
    if let Some(glyph) = glyph {
        let square = egui::Rect::from_center_size(
            egui::pos2(left + 7.0, rect.center().y),
            egui::Vec2::splat(15.0),
        );
        glyph.paint(painter, square, colour);
        left += icon_room;
    }
    let top = rect.center().y - galley.size().y / 2.0;
    painter.galley(egui::pos2(left, top), galley, colour);
}

/// A small filled tag, for the difficulty and co-op.
fn tag(
    ui: &mut egui::Ui,
    glyph: Option<Icon>,
    text: &str,
    colour: egui::Color32,
) -> egui::Response {
    let font = egui::FontId::proportional(11.5);
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, colour);
    let icon_room = if glyph.is_some() { 15.0 } else { 0.0 };
    let size = egui::vec2(galley.size().x + icon_room + 12.0, 18.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, egui::CornerRadius::same(3), theme::SURFACE_RAISED);
    let mut left = rect.left() + 6.0;
    if let Some(glyph) = glyph {
        let square = egui::Rect::from_center_size(
            egui::pos2(left + 6.0, rect.center().y),
            egui::Vec2::splat(12.0),
        );
        glyph.paint(painter, square, colour);
        left += icon_room;
    }
    let top = rect.center().y - galley.size().y / 2.0;
    painter.galley(egui::pos2(left, top), galley, colour);
    response
}

fn section_header(ui: &mut egui::Ui, glyph: Icon, name: &str, done: usize, total: usize) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::hover());
        glyph.paint(ui.painter(), rect, theme::TEXT_DIM);
        ui.add_space(2.0);
        ui.label(
            egui::RichText::new(name.to_uppercase())
                .font(egui::FontId::new(
                    13.0,
                    egui::FontFamily::Name(crate::brand::DISPLAY.into()),
                ))
                .color(theme::TEXT),
        );
        ui.label(
            egui::RichText::new(format!("{done} / {total}"))
                .size(12.0)
                .color(theme::TEXT_DIM),
        );
    });
    ui.add_space(2.0);
}

/// One achievement. Locked ones are dimmed, and a hidden one says nothing
/// about itself until it is unlocked.
fn row(
    app: &App,
    ui: &mut egui::Ui,
    dates: &BTreeMap<i64, String>,
    achievement: &Achievement,
    entry: Option<&Unlocked>,
) {
    let open = entry.is_some();
    let secret = achievement.hidden && !open;
    let name = if secret {
        app.t("achievements-hidden")
    } else {
        achievement.name.clone()
    };
    let description = if secret {
        "???".to_owned()
    } else {
        achievement.description.clone()
    };

    let (fill, stroke, title, text, glyph, glyph_colour) = if open {
        (
            theme::SURFACE,
            theme::BORDER,
            theme::TEXT,
            theme::TEXT_DIM,
            Icon::Trophy,
            theme::WARN,
        )
    } else {
        (
            theme::SURFACE.gamma_multiply(0.55),
            theme::BORDER.gamma_multiply(0.55),
            theme::TEXT_DIM,
            theme::TEXT_DIM.gamma_multiply(0.7),
            Icon::Lock,
            theme::TEXT_DIM.gamma_multiply(0.6),
        )
    };

    egui::Frame::new()
        .fill(fill)
        .stroke(egui::Stroke::new(1.0, stroke))
        .corner_radius(egui::CornerRadius::same(4))
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            // Laid out from measured sizes, so the icon, the two lines of
            // text and the date column all sit on the middle of the row,
            // however the name and description wrap.
            let full = ui.available_width();
            let meta = if open { META_WIDTH } else { 0.0 };
            let text_left = ICON_SIDE + ICON_GAP;
            let text_width =
                (full - text_left - meta - if open { ICON_GAP } else { 0.0 }).max(120.0);

            let painter = ui.painter().clone();
            let name_galley = painter.layout(
                name,
                egui::FontId::proportional(NAME_SIZE),
                title,
                text_width,
            );
            let description_galley = painter.layout(
                description,
                egui::FontId::proportional(DESCRIPTION_SIZE),
                text,
                text_width,
            );
            let text_height = name_galley.size().y + LINE_GAP + description_galley.size().y;
            let meta_height = entry.map_or(0.0, |entry| meta_height(app, ui, dates, entry));
            let height = text_height.max(meta_height).max(ICON_SIDE);

            let (rect, _) = ui.allocate_exact_size(egui::vec2(full, height), egui::Sense::hover());
            let middle = rect.center().y;

            let icon = egui::Rect::from_center_size(
                egui::pos2(rect.left() + ICON_SIDE / 2.0, middle),
                egui::vec2(ICON_SIDE, ICON_SIDE),
            );
            glyph.paint(&painter, icon, glyph_colour);

            let top = middle - text_height / 2.0;
            let name_height = name_galley.size().y;
            painter.galley(egui::pos2(rect.left() + text_left, top), name_galley, title);
            painter.galley(
                egui::pos2(rect.left() + text_left, top + name_height + LINE_GAP),
                description_galley,
                text,
            );

            if let Some(entry) = entry {
                let column = egui::Rect::from_min_size(
                    egui::pos2(rect.right() - meta, middle - meta_height / 2.0),
                    egui::vec2(meta, meta_height),
                );
                let mut child = ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(column)
                        .layout(egui::Layout::top_down(egui::Align::Max)),
                );
                child.spacing_mut().item_spacing.y = META_GAP;
                meta_column(app, &mut child, dates, entry);
            }
        });
}

/// How tall the date column of an unlocked one is: the date line, and the
/// line of tags when there is a difficulty or co-op to show.
fn meta_height(app: &App, ui: &egui::Ui, dates: &BTreeMap<i64, String>, entry: &Unlocked) -> f32 {
    let mut height = 0.0;
    if let Some(date) = dates.get(&entry.time) {
        let text = app.t_args("achievements-unlocked-on", &[("date", date.clone())]);
        height += ui
            .painter()
            .layout_no_wrap(text, egui::FontId::proportional(DATE_SIZE), theme::TEXT_DIM)
            .size()
            .y;
    }
    if (1..=4).contains(&entry.difficulty) || entry.coop {
        if height > 0.0 {
            height += META_GAP;
        }
        height += TAG_LINE;
    }
    height
}

/// When it was unlocked, on which difficulty, and whether in co-op.
fn meta_column(app: &App, ui: &mut egui::Ui, dates: &BTreeMap<i64, String>, entry: &Unlocked) {
    if let Some(date) = dates.get(&entry.time) {
        let label = ui.label(
            egui::RichText::new(app.t_args("achievements-unlocked-on", &[("date", date.clone())]))
                .size(DATE_SIZE)
                .color(theme::TEXT_DIM),
        );
        if !entry.build.is_empty() {
            label.on_hover_text(format!("ReCoF {}", entry.build));
        }
    }

    let difficulty = (1..=4)
        .contains(&entry.difficulty)
        .then(|| app.t(&format!("achievements-difficulty-{}", entry.difficulty)));
    if difficulty.is_none() && !entry.coop {
        return;
    }
    // One line high: with all the height the row has left, the tags
    // would sit in the middle of it.
    let line = egui::vec2(ui.available_width(), TAG_LINE);
    ui.allocate_ui_with_layout(
        line,
        egui::Layout::right_to_left(egui::Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            // Right to left: the last one written is the first one read.
            if entry.coop {
                tag(
                    ui,
                    Some(Icon::Users),
                    &app.t("achievements-coop"),
                    theme::TEXT,
                )
                .on_hover_text(app.t("achievements-coop-help"));
            }
            if let Some(difficulty) = difficulty {
                let colour = if entry.difficulty == 4 {
                    theme::BAD
                } else {
                    theme::TEXT
                };
                tag(ui, None, &difficulty, colour);
            }
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_filters_keep_what_they_say() {
        assert!(Filter::All.keeps(true) && Filter::All.keeps(false));
        assert!(Filter::Unlocked.keeps(true) && !Filter::Unlocked.keeps(false));
        assert!(!Filter::Locked.keeps(true) && Filter::Locked.keeps(false));
    }

    fn file(steamid: &str, status: Status) -> AccountFile {
        AccountFile {
            steamid: steamid.to_owned(),
            persona: None,
            modified: None,
            status,
        }
    }

    #[test]
    fn the_page_opens_on_the_chosen_file_until_the_player_picks_another() {
        let found = Achievements {
            snapshot: Snapshot {
                list: None,
                files: vec![
                    file("76561198000000001", Status::Modified),
                    file("76561198000000002", Status::Verified(Vec::new())),
                ],
                preferred: Some(1),
            },
            dates: BTreeMap::new(),
        };
        let steamid = |picked| chosen(&found, picked).map(|file| file.steamid.as_str());
        assert_eq!(steamid(None), Some("76561198000000002"));
        assert_eq!(
            steamid(Some("76561198000000001")),
            Some("76561198000000001")
        );
        // An account whose file went away falls back to the chosen one.
        assert_eq!(
            steamid(Some("76561198000000009")),
            Some("76561198000000002")
        );
        assert_eq!(chosen(&Achievements::default(), None), None);
    }

    #[test]
    fn a_date_is_a_plain_day() {
        let date = local_date(1_764_700_000);
        assert_eq!(date.len(), 10, "{date}");
        assert!(date.starts_with("2025-12-0"), "{date}");
    }
}
