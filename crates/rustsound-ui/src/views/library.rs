//! Library and browsing surface of the desktop app.
//!
//! Track rows, section headers, the search field, the playlist list and the
//! status line live here. Every widget reads the same [`RustSoundApp`] state
//! and sends the same commands as before; this module changes how the library
//! looks, not what it does.

use eframe::egui;
use rustsound_core::{Command, Track};

use crate::{
    RustSoundApp,
    theme::{Palette, space},
};

/// Fixed track-row height. `show_rows` and the scroll offset both depend on it.
const ROW_HEIGHT: f32 = 40.0;
/// Mono index column, wide enough for three digits.
const INDEX_WIDTH: f32 = 36.0;
/// Mono duration column, right aligned.
const DURATION_WIDTH: f32 = 52.0;
/// Minimum width the title/artist block keeps before the duration wins.
const TITLE_MIN_WIDTH: f32 = 48.0;

/// Search field and its submit action, as shown in the top bar.
pub(crate) fn search_bar(app: &mut RustSoundApp, ui: &mut egui::Ui) {
    let label = ui.label(
        egui::RichText::new("Buscar no YouTube")
            .small()
            .color(app.theme.palette().muted),
    );
    // The label and the trailing controls already consumed part of the row:
    // measure after them so the field never pushes the theme selector out.
    let field_width = (ui.available_width() - 190.0).max(120.0);
    let response = ui.add(
        egui::TextEdit::singleline(&mut app.query)
            .hint_text("Artista, música…")
            .desired_width(field_width),
    );
    let response = response.labelled_by(label.id);
    app.text_focus = response.has_focus();
    if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
        // The same Enter must not also activate the track list.
        app.enter_consumed = true;
        app.start_search();
    }
    if ui.button("Buscar").clicked() {
        app.start_search();
    }
}

/// Status line plus the result list, the main library column.
pub(crate) fn library_panel(app: &mut RustSoundApp, ui: &mut egui::Ui) {
    if app.pending > 0 {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(&app.status);
        });
    } else {
        ui.label(egui::RichText::new(&app.status).weak());
    }
    ui.separator();
    track_list(app, ui);
}

/// Playlist sidebar: creation form, list and playlist actions.
pub(crate) fn playlist_panel(app: &mut RustSoundApp, ui: &mut egui::Ui) {
    let palette = *app.theme.palette();
    ui.add_space(space::S);
    section_header(
        ui,
        "02",
        "PLAYLISTS",
        &app.playlists.len().to_string(),
        palette,
    );

    ui.horizontal(|ui| {
        let name_field = ui.add(
            egui::TextEdit::singleline(&mut app.new_playlist_name)
                .hint_text("Nome")
                .desired_width(100.0),
        );
        app.text_focus |= name_field.has_focus();
        let submitted = name_field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        if submitted {
            // The same Enter must not reach the track list.
            app.enter_consumed = true;
        }
        if ui.button("Nova playlist").clicked() || submitted {
            let name = app.new_playlist_name.trim().to_owned();
            if !name.is_empty() {
                app.send(Command::CreatePlaylist { name });
                app.new_playlist_name.clear();
            }
        }
    });
    ui.separator();

    let list_height = (ui.available_height() - 96.0).max(80.0);
    let mut clicked = None;
    egui::ScrollArea::vertical()
        .max_height(list_height)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            if app.playlists.is_empty() {
                ui.label(egui::RichText::new("Nenhuma playlist ainda.").weak());
            }
            for playlist in &app.playlists {
                ui.horizontal(|ui| {
                    let response = ui.selectable_label(
                        app.selected_playlist == Some(playlist.id),
                        playlist.name.as_str(),
                    );
                    // egui does not scroll focused widgets into view by itself.
                    if response.has_focus() {
                        ui.scroll_to_rect(response.rect, None);
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(playlist.track_count.to_string())
                                .monospace()
                                .small()
                                .color(palette.muted),
                        );
                    });
                    if response.clicked() {
                        clicked = Some(playlist.id);
                    }
                });
            }
        });
    if let Some(id) = clicked {
        app.selected_playlist = Some(id);
    }

    ui.separator();
    let has_selection = app.selected_playlist.is_some();
    let current_track = app
        .now_playing
        .clone()
        .or_else(|| app.queue.current().cloned());
    if ui
        .add_enabled(
            has_selection && current_track.is_some(),
            egui::Button::new("Adicionar atual"),
        )
        .clicked()
        && let (Some(playlist_id), Some(track)) = (app.selected_playlist, current_track)
    {
        app.send(Command::AddToPlaylist {
            playlist_id,
            video_id: track.video_id,
        });
    }
    if ui
        .add_enabled(has_selection, egui::Button::new("▶ Tocar playlist"))
        .clicked()
        && let Some(playlist_id) = app.selected_playlist
    {
        app.send(Command::PlayPlaylist { playlist_id });
    }
}

/// Virtualised result list with keyboard selection.
fn track_list(app: &mut RustSoundApp, ui: &mut egui::Ui) {
    let len = app.tracks.len();
    let palette = *app.theme.palette();
    section_header(
        ui,
        "01",
        "BIBLIOTECA",
        &format!("{len} faixa(s)"),
        palette,
    );

    if len == 0 {
        empty_state(app, ui);
        return;
    }

    keyboard_navigation(app, ui, len);

    let selected_index = app.selected_track;
    let mut clicked = None;
    // Contiguous rows read as a table; the hairline is the only separator.
    ui.spacing_mut().item_spacing.y = 0.0;
    let mut scroll = egui::ScrollArea::vertical();
    if let Some(target) = app.scroll_target.take() {
        let row_step = ROW_HEIGHT + ui.spacing().item_spacing.y;
        #[allow(clippy::cast_precision_loss)]
        let offset = (target as f32 * row_step - 120.0).max(0.0);
        scroll = scroll.vertical_scroll_offset(offset);
    }
    scroll.show_rows(ui, ROW_HEIGHT, len, |ui, range| {
        for index in range {
            let selected = selected_index == Some(index);
            let response = track_row(ui, &app.tracks[index], index, selected, palette);
            if response.clicked() {
                clicked = Some(index);
            }
        }
    });
    if let Some(index) = clicked {
        app.selected_track = Some(index);
        // Only move the queue cursor if playback will actually start.
        if !app.preparing
            && let Some(track) = app.tracks.get(index).cloned()
        {
            app.queue.select(index);
            app.play(track);
        }
    }
}

/// Arrow/Home/End selection and Enter to play.
///
/// Suspended while a text field owns the keyboard, and Enter is ignored when
/// the search field already consumed it in this frame. Never steals keys from a
/// focused widget (button, slider, playlist row): egui already turns Enter into
/// a synthetic click there.
fn keyboard_navigation(app: &mut RustSoundApp, ui: &egui::Ui, len: usize) {
    if app.text_focus {
        return;
    }
    let no_widget_focus = ui.ctx().memory(|memory| memory.focused().is_none());
    let (up, down, home, end, enter) = ui.input(|input| {
        (
            input.key_pressed(egui::Key::ArrowUp),
            input.key_pressed(egui::Key::ArrowDown),
            input.key_pressed(egui::Key::Home),
            input.key_pressed(egui::Key::End),
            input.key_pressed(egui::Key::Enter),
        )
    });
    let had_selection = app.selected_track.is_some();
    let mut selected = app.selected_track.unwrap_or(0).min(len - 1);
    let moved = up || down || home || end;
    if down && had_selection {
        selected = (selected + 1).min(len - 1);
    }
    if up && had_selection {
        selected = selected.saturating_sub(1);
    }
    if home {
        selected = 0;
    }
    if end {
        selected = len - 1;
    }
    if moved {
        app.selected_track = Some(selected);
        // Scroll even when the target row is not rendered yet.
        app.scroll_target = Some(selected);
    }
    if enter
        && no_widget_focus
        && !app.enter_consumed
        && let Some(track) = app.tracks.get(selected).cloned()
    {
        app.selected_track = Some(selected);
        if !app.preparing {
            app.queue.select(selected);
            app.play(track);
        }
    }
}

/// One row: mono index, title/artist, mono duration and a hairline.
///
/// The whole row is the click target; selection adds a bar and a fill, so
/// colour is never the only state signal.
fn track_row(
    ui: &mut egui::Ui,
    track: &Track,
    index: usize,
    selected: bool,
    palette: Palette,
) -> egui::Response {
    let duration = track.duration_label().unwrap_or_default();
    let row_label = row_accessible_label(track, &duration);
    let meta_color = if selected {
        palette.ink_soft
    } else {
        palette.muted
    };

    ui.push_id((track.video_id.as_str(), index), |ui| {
        ui.horizontal(|ui| {
            ui.set_height(ROW_HEIGHT);
            let row_rect = ui.max_rect();
            paint_row_background(ui, row_rect, selected);
            row_cells(ui, track, index, &duration, meta_color, palette);

            let response =
                ui.interact(row_rect, ui.scope_id().with("row"), egui::Sense::click());
            if response.has_focus() {
                focus_ring(ui, row_rect);
            }
            ui.painter().line_segment(
                [row_rect.left_bottom(), row_rect.right_bottom()],
                egui::Stroke::new(1.0, palette.line),
            );
            response.widget_info(|| {
                egui::WidgetInfo::labeled(egui::WidgetType::Button, true, row_label.as_str())
            });
            response
        })
        .inner
    })
    .inner
}

/// Text a screen reader announces for one row.
fn row_accessible_label(track: &Track, duration: &str) -> String {
    let title = display_title(track);
    let artist = display_artist(track);
    if duration.is_empty() {
        format!("{title} - {artist}")
    } else {
        format!("{title} - {artist} - {duration}")
    }
}

fn display_title(track: &Track) -> &str {
    let title = track.title.trim();
    if title.is_empty() {
        "Sem título"
    } else {
        title
    }
}

fn display_artist(track: &Track) -> &str {
    let artist = track.artist.trim();
    if artist.is_empty() {
        "Artista desconhecido"
    } else {
        artist
    }
}

/// Selection fill and left bar, or a hover tint when the row is not selected.
fn paint_row_background(ui: &egui::Ui, rect: egui::Rect, selected: bool) {
    if selected {
        ui.painter()
            .rect_filled(rect, 0.0, ui.visuals().selection.bg_fill);
        // A shape, not only the tint, marks the selected row.
        let bar =
            egui::Rect::from_min_max(rect.left_top(), egui::pos2(rect.left() + 2.0, rect.bottom()));
        ui.painter()
            .rect_filled(bar, 0.0, ui.visuals().selection.stroke.color);
        return;
    }
    let hovered = ui.input(|input| {
        input
            .pointer
            .hover_pos()
            .is_some_and(|pos| rect.contains(pos))
    });
    if hovered {
        ui.painter()
            .rect_filled(rect, 0.0, ui.visuals().widgets.hovered.weak_bg_fill);
    }
}

/// Index, title/artist and duration columns of one row.
fn row_cells(
    ui: &mut egui::Ui,
    track: &Track,
    index: usize,
    duration: &str,
    meta_color: egui::Color32,
    palette: Palette,
) {
    let spacing = ui.spacing().item_spacing.x;
    let title_width =
        (ui.available_width() - INDEX_WIDTH - DURATION_WIDTH - spacing * 2.0).max(TITLE_MIN_WIDTH);

    ui.allocate_ui_with_layout(
        egui::Vec2::new(INDEX_WIDTH, ROW_HEIGHT),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            let number = index + 1;
            ui.label(
                egui::RichText::new(format!("{number:02}"))
                    .monospace()
                    .small()
                    .color(meta_color),
            );
        },
    );

    ui.vertical(|ui| {
        ui.set_width(title_width);
        ui.add_space(space::XS);
        let title_text = if track.title.trim().is_empty() {
            egui::RichText::new("Sem título")
                .italics()
                .color(palette.muted)
        } else {
            egui::RichText::new(track.title.trim()).color(palette.ink)
        };
        ui.add(egui::Label::new(title_text).truncate());
        ui.add(
            egui::Label::new(
                egui::RichText::new(display_artist(track))
                    .small()
                    .color(meta_color),
            )
            .truncate(),
        );
    });

    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        let text = if duration.is_empty() {
            "–"
        } else {
            duration
        };
        ui.label(egui::RichText::new(text).monospace().color(meta_color));
    });
}

/// Empty result list, with the query echoed back when there is one.
fn empty_state(app: &RustSoundApp, ui: &mut egui::Ui) {
    let query = app.query.trim();
    ui.centered_and_justified(|ui| {
        let message = if query.is_empty() {
            "Busque uma música ou abra uma playlist.".to_owned()
        } else {
            format!("Nenhum resultado para “{query}”. Ajuste a busca ou abra uma playlist.")
        };
        ui.label(egui::RichText::new(message).weak());
    });
}

/// Editorial section index (`01 / BIBLIOTECA`) with optional right-side meta.
fn section_header(
    ui: &mut egui::Ui,
    index: &str,
    title: &str,
    meta: &str,
    palette: Palette,
) {
    ui.add_space(space::XS);
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(format!("{index} / {title}"))
                .monospace()
                .small()
                .color(palette.muted),
        );
        if !meta.is_empty() {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    egui::RichText::new(meta)
                        .monospace()
                        .small()
                        .color(palette.muted),
                );
            });
        }
    });
    ui.add_space(space::XS);
}

/// 2 px keyboard focus ring drawn inside the row.
///
/// Painted edge by edge because the palette's focus stroke is the only
/// guaranteed 3:1 signal in every theme.
fn focus_ring(ui: &egui::Ui, rect: egui::Rect) {
    let stroke = ui.visuals().selection.stroke;
    let ring = rect.shrink(1.0);
    let painter = ui.painter();
    painter.line_segment([ring.left_top(), ring.right_top()], stroke);
    painter.line_segment([ring.right_top(), ring.right_bottom()], stroke);
    painter.line_segment([ring.right_bottom(), ring.left_bottom()], stroke);
    painter.line_segment([ring.left_bottom(), ring.left_top()], stroke);
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustsound_core::VideoId;

    fn track(title: &str, artist: &str) -> Track {
        Track::new(VideoId::parse("aaaaaaaaaaa").unwrap(), title, artist)
    }

    #[test]
    fn empty_metadata_gets_readable_fallbacks() {
        let track = track("  ", " ");
        assert_eq!(display_title(&track), "Sem título");
        assert_eq!(display_artist(&track), "Artista desconhecido");
        assert_eq!(
            row_accessible_label(&track, "1:05"),
            "Sem título - Artista desconhecido - 1:05"
        );
    }

    #[test]
    fn row_label_omits_an_unknown_duration() {
        let track = track("Faixa", "Artista");
        assert_eq!(row_accessible_label(&track, ""), "Faixa - Artista");
    }
}
