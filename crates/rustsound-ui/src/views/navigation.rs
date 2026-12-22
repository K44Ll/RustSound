//! Navigation chrome: top bar, section header and the queue panel.
//!
//! These regions only read app state and reuse the commands the UI already
//! sends. The queue is UI-owned state, so reordering or trimming it needs no
//! new `Command` or `Event`; it is persisted by the existing `SaveSession` on
//! exit.

use eframe::egui;
use egui::{Align, Color32, Layout, RichText};

use crate::{
    RustSoundApp,
    theme::{Palette, ThemeKind, space, type_scale},
};

/// egui memory key for whether the queue panel is open.
///
/// Kept in egui memory so the navigation module adds no state to
/// [`RustSoundApp`]; the panel and its top-bar toggle read the same value.
const QUEUE_OPEN: &str = "rustsound.queue_open";

/// A queue edit collected while the list is borrowed, applied afterwards.
#[derive(Clone, Copy)]
enum QueueAction {
    Play(usize),
    Remove(usize),
    MoveUp(usize),
    MoveDown(usize),
    ClearUpcoming,
}

fn queue_open(ui: &egui::Ui) -> bool {
    ui.ctx()
        .data(|data| data.get_temp::<bool>(egui::Id::unique(QUEUE_OPEN)))
        .unwrap_or(true)
}

fn set_queue_open(ui: &egui::Ui, open: bool) {
    ui.ctx()
        .data_mut(|data| data.insert_temp(egui::Id::unique(QUEUE_OPEN), open));
}

/// Small, quiet metadata text.
fn micro(ui: &mut egui::Ui, text: &str, color: Color32) {
    ui.label(RichText::new(text).size(type_scale::MICRO).color(color));
}

/// Shortens `text` to `max` characters, ending with an ellipsis when cut.
///
/// Counts characters, not bytes, so a title with accents or emoji never gets
/// sliced mid-codepoint.
fn truncate(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_owned();
    }
    let mut out: String = text.chars().take(max.saturating_sub(1)).collect();
    out.push('…');
    out
}

/// Top bar: wordmark, search entry, theme selector and the queue toggle.
pub fn top_bar(app: &mut RustSoundApp, ui: &mut egui::Ui) {
    let palette = app.theme.palette();
    ui.add_space(space::S);

    ui.horizontal(|ui| {
        ui.label(
            RichText::new("RustSound")
                .size(type_scale::TITLE)
                .strong()
                .color(palette.ink),
        );
        // The action sits rightmost; the selector is placed to its left because
        // a right-to-left layout lays out the first widget added at the edge.
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let open = queue_open(ui);
            let toggle = format!("Fila ({})", app.queue.len());
            if ui
                .selectable_label(open, toggle)
                .on_hover_text("Mostrar ou ocultar a fila")
                .clicked()
            {
                set_queue_open(ui, !open);
            }
            ui.add_space(space::S);
            let combo = egui::ComboBox::from_id_salt("theme")
                .selected_text(app.theme.label())
                .width(104.0)
                .show_ui(ui, |ui| {
                    for kind in ThemeKind::ALL {
                        ui.selectable_value(&mut app.theme, kind, kind.label());
                    }
                });
            let tema = ui.label(
                RichText::new("Tema")
                    .size(type_scale::MICRO)
                    .color(palette.muted),
            );
            // Name the selector for screen readers, like the search field.
            combo.response.labelled_by(tema.id);
            ui.add_space(space::S);
            if ui.button("Ajustes").clicked() {
                app.settings.open_dialog(ui.ctx());
            }
        });
    });

    ui.add_space(space::S);

    // Search lives on its own row: the old single row pushed the button past
    // the viewport once the theme selector was added.
    ui.horizontal(|ui| {
        let label = ui.label(
            RichText::new("Buscar no YouTube")
                .size(type_scale::SMALL)
                .color(palette.muted),
        );
        // Reserve room for the button so the field never pushes it off-screen.
        let field_width = (ui.available_width() - 84.0).max(120.0);
        let response = ui.add(
            egui::TextEdit::singleline(&mut app.query)
                .hint_text("Artista, música…  (Ctrl+F)")
                .desired_width(field_width),
        );
        let response = response.labelled_by(label.id);
        let focus_search =
            ui.input_mut(|input| input.consume_key(egui::Modifiers::CTRL, egui::Key::F));
        if focus_search {
            response.request_focus();
        }
        // Treat the shortcut as focus for this frame too, so the track list
        // does not also react to the same key press.
        app.text_focus = response.has_focus() || focus_search;
        if response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
            // The same Enter must not also activate the track list.
            app.enter_consumed = true;
            app.start_search();
        }
        if ui.button("Buscar").clicked() {
            app.start_search();
        }
    });
    ui.add_space(space::S);
}

/// Breadcrumb and count above the central content.
pub fn section_header(app: &RustSoundApp, ui: &mut egui::Ui) {
    let palette = app.theme.palette();
    ui.add_space(space::S);
    ui.horizontal(|ui| {
        micro(ui, "RUSTSOUND", palette.muted);
        ui.label(
            RichText::new("/")
                .size(type_scale::SMALL)
                .color(palette.muted),
        );
        let (section, detail) = match app.selected_playlist {
            Some(id) => {
                let name = app
                    .playlists
                    .iter()
                    .find(|playlist| playlist.id == id)
                    .map_or("Playlist", |playlist| playlist.name.as_str());
                ("Playlists", name)
            }
            None => ("Busca", "Resultados"),
        };
        ui.label(
            RichText::new(section)
                .size(type_scale::SMALL)
                .color(palette.muted),
        );
        ui.label(
            RichText::new("/")
                .size(type_scale::SMALL)
                .color(palette.muted),
        );
        // The leaf is the only ink-level crumb: hierarchy by type, not colour.
        ui.label(
            RichText::new(detail)
                .size(type_scale::TITLE)
                .strong()
                .color(palette.ink),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            micro(ui, &format!("{} faixa(s)", app.tracks.len()), palette.muted);
        });
    });
    ui.add_space(space::XS);
}

/// Right-hand queue: what plays next, with reorder and trim controls.
pub fn queue_panel(app: &mut RustSoundApp, ui: &mut egui::Ui) {
    if !queue_open(ui) {
        return;
    }
    egui::Panel::right("queue_panel")
        .resizable(true)
        .default_size(260.0)
        .min_size(200.0)
        .show(ui, |ui| queue_contents(app, ui));
}

fn queue_contents(app: &mut RustSoundApp, ui: &mut egui::Ui) {
    let palette = app.theme.palette();
    queue_header(app.queue.len(), ui, palette);
    let mut action = queue_list(app, ui, palette);
    queue_toolbar(app, ui, &mut action);
    if let Some(action) = action {
        apply_queue_action(app, action);
    }
}

fn queue_header(len: usize, ui: &mut egui::Ui, palette: &Palette) {
    ui.add_space(space::S);
    ui.horizontal(|ui| {
        micro(ui, "FILA", palette.muted);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            // A text button, not an icon: an icon alone has no accessible name.
            if ui.small_button("Fechar").clicked() {
                set_queue_open(ui, false);
            }
            micro(ui, &len.to_string(), palette.muted);
        });
    });
    ui.separator();
}

fn queue_list(app: &RustSoundApp, ui: &mut egui::Ui, palette: &Palette) -> Option<QueueAction> {
    let mut action: Option<QueueAction> = None;
    let list_height = (ui.available_height() - 128.0).max(120.0);
    egui::ScrollArea::vertical()
        .id_salt("queue_list")
        .max_height(list_height)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            if app.queue.is_empty() {
                ui.add_space(space::M);
                ui.label(RichText::new("A fila está vazia.").color(palette.ink_soft));
                ui.label(
                    RichText::new("Busque uma música ou toque uma playlist para começar.")
                        .size(type_scale::SMALL)
                        .color(palette.muted),
                );
            } else {
                queue_rows(app, ui, palette, &mut action);
            }
        });
    action
}

fn queue_rows(
    app: &RustSoundApp,
    ui: &mut egui::Ui,
    palette: &Palette,
    action: &mut Option<QueueAction>,
) {
    let current = app.queue.current_index();
    for (index, track) in app.queue.items().iter().enumerate() {
        let is_current = current == Some(index);
        // The marker and weight carry "current", not colour alone.
        let marker = if is_current { "▶" } else { " " };
        let text = RichText::new(format!(
            "{marker} {:>2}  {}",
            index + 1,
            truncate(&track.title, 44)
        ));
        let text = if is_current {
            text.strong()
        } else if current.is_some_and(|cursor| index < cursor) {
            // Already played: recede without removing the row.
            text.color(palette.muted)
        } else {
            text
        };
        ui.push_id(("queue_row", index), |ui| {
            let response = ui.selectable_label(is_current, text);
            if response.clicked() {
                *action = Some(QueueAction::Play(index));
            }
            if response.has_focus() && ui.input(|input| input.key_pressed(egui::Key::Delete)) {
                *action = Some(QueueAction::Remove(index));
            }
            response.on_hover_text(format!("{} — {}", track.title, track.artist));
        });
    }
}

fn queue_toolbar(app: &RustSoundApp, ui: &mut egui::Ui, action: &mut Option<QueueAction>) {
    ui.separator();
    let current = app.queue.current_index();
    let len = app.queue.len();
    let can_move_up = current.is_some_and(|index| index > 0);
    let can_move_down = current.is_some_and(|index| index + 1 < len);
    let can_clear = current.is_some_and(|index| index + 1 < len);
    ui.add_space(space::XS);
    ui.horizontal_wrapped(|ui| {
        if ui
            .add_enabled(can_move_up, egui::Button::new("Subir"))
            .on_hover_text("Mover a faixa atual para cima")
            .clicked()
            && let Some(index) = current
        {
            *action = Some(QueueAction::MoveUp(index));
        }
        if ui
            .add_enabled(can_move_down, egui::Button::new("Descer"))
            .on_hover_text("Mover a faixa atual para baixo")
            .clicked()
            && let Some(index) = current
        {
            *action = Some(QueueAction::MoveDown(index));
        }
        if ui
            .add_enabled(current.is_some(), egui::Button::new("Remover"))
            .on_hover_text("Remover a faixa atual da fila")
            .clicked()
            && let Some(index) = current
        {
            *action = Some(QueueAction::Remove(index));
        }
        if ui
            .add_enabled(can_clear, egui::Button::new("Limpar próximas"))
            .on_hover_text("Remover tudo depois da faixa atual")
            .clicked()
        {
            *action = Some(QueueAction::ClearUpcoming);
        }
    });
}

fn apply_queue_action(app: &mut RustSoundApp, action: QueueAction) {
    match action {
        QueueAction::Play(index) => {
            if !app.preparing
                && let Some(track) = app.queue.items().get(index).cloned()
            {
                app.queue.select(index);
                app.selected_track = Some(index);
                app.scroll_target = Some(index);
                app.play(track);
            }
        }
        QueueAction::Remove(index) => {
            // `remove` returns the dropped track; sync only when it happened.
            if app.queue.remove(index).is_some() {
                sync_list(app);
            }
        }
        QueueAction::MoveUp(index) => move_queue_item(app, index, index.saturating_sub(1)),
        QueueAction::MoveDown(index) => move_queue_item(app, index, index + 1),
        QueueAction::ClearUpcoming => {
            app.queue.clear_upcoming();
            sync_list(app);
        }
    }
}

/// Moves one queue item, keeping the cursor on the moved track.
fn move_queue_item(app: &mut RustSoundApp, from: usize, to: usize) {
    let mut items = app.queue.items().to_vec();
    if from >= items.len() || to >= items.len() || from == to {
        return;
    }
    let track = items.remove(from);
    items.insert(to, track);
    // `set_items` resets the cursor, so restore repeat and reselect explicitly.
    let repeat = app.queue.repeat();
    app.queue.set_items(items);
    app.queue.set_repeat(repeat);
    app.queue.select(to);
    sync_list(app);
}

/// Keeps the central list and its selection aligned with the queue after an
/// edit. Both are indexed by position, so they must not drift apart.
fn sync_list(app: &mut RustSoundApp) {
    // Bind first so the immutable borrow of the queue ends before the writes.
    let items = app.queue.items().to_vec();
    let current = app.queue.current_index();
    app.tracks = items;
    app.selected_track = current;
    app.scroll_target = current;
}

#[cfg(test)]
mod tests {
    use super::truncate;

    #[test]
    fn short_text_is_kept() {
        assert_eq!(truncate("abc", 5), "abc");
    }

    #[test]
    fn truncation_counts_characters() {
        // "ação longa" is 10 characters but more than 10 bytes: the cut must
        // land on a character boundary and end with an ellipsis.
        let out = truncate("ação longa", 5);
        assert_eq!(out.chars().count(), 5);
        assert!(out.ends_with('…'));
    }
}
