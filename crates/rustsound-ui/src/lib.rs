//! egui front-end for RustSound.
//!
//! The UI owns no service: it sends [`Command`]s through a channel, renders
//! [`Event`]s, and drives a [`AudioControl`] trait object. No blocking I/O runs
//! in the frame loop.

use std::{
    sync::mpsc::{Receiver, Sender},
    time::{Duration, Instant},
};

use eframe::egui;
use rustsound_core::{AudioControl, Command, DEFAULT_VOLUME, Event, PlaylistSummary, Queue, Track};

pub mod a11y;
pub mod theme;
pub mod views;

pub use theme::ThemeKind;

/// Ctrl+F / Cmd+F jumps to the search field from anywhere in the window.
const SEARCH_SHORTCUT: egui::KeyboardShortcut =
    egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, egui::Key::F);

/// Placeholder used when no audio device is available (CI, headless machines).
pub struct UnavailableAudio {
    reason: String,
}

impl UnavailableAudio {
    #[must_use]
    pub fn new(reason: impl Into<String>) -> Self {
        Self {
            reason: reason.into(),
        }
    }
}

impl AudioControl for UnavailableAudio {
    fn play_file(&mut self, _path: &std::path::Path) -> Result<(), String> {
        Err(self.reason.clone())
    }
    fn pause(&mut self) {}
    fn resume(&mut self) {}
    fn stop(&mut self) {}
    fn set_volume(&mut self, _volume: f32) {}
    fn is_finished(&self) -> bool {
        true
    }
    fn position(&self) -> Duration {
        Duration::ZERO
    }
}

/// Main application window state.
// Flags describe independent, transient UI conditions; a state machine
// would add ceremony without removing an invalid state.
#[allow(clippy::struct_excessive_bools)]
pub struct RustSoundApp {
    query: String,
    tracks: Vec<Track>,
    queue: Queue,
    now_playing: Option<Track>,
    status: String,
    volume: f32,
    pending: usize,
    playing: bool,
    playlists: Vec<PlaylistSummary>,
    selected_playlist: Option<i64>,
    preparing: bool,
    theme: ThemeKind,
    applied_theme: Option<ThemeKind>,
    selected_track: Option<usize>,
    scroll_target: Option<usize>,
    text_focus: bool,
    enter_consumed: bool,
    new_playlist_name: String,
    error: Option<String>,
    settings: views::settings::Preferences,
    command_tx: Sender<Command>,
    event_rx: Receiver<Event>,
    audio: Box<dyn AudioControl>,
}

impl RustSoundApp {
    #[must_use]
    pub fn new(
        command_tx: Sender<Command>,
        event_rx: Receiver<Event>,
        audio: Box<dyn AudioControl>,
    ) -> Self {
        let mut app = Self {
            query: String::new(),
            tracks: Vec::new(),
            queue: Queue::new(),
            now_playing: None,
            status: "Pesquise no YouTube para começar.".into(),
            volume: DEFAULT_VOLUME,
            pending: 0,
            playing: false,
            playlists: Vec::new(),
            selected_playlist: None,
            preparing: false,
            theme: ThemeKind::default(),
            applied_theme: None,
            selected_track: None,
            scroll_target: None,
            text_focus: false,
            enter_consumed: false,
            new_playlist_name: String::new(),
            error: None,
            settings: views::settings::Preferences::default(),
            command_tx,
            event_rx,
            audio,
        };
        app.audio.set_volume(app.volume);
        app.send(Command::LoadSession);
        app.send(Command::LoadPlaylists);
        app
    }

    /// Number of commands sent to the controller that have no answer yet.
    ///
    /// Exposed so UI tests can observe the busy state without reaching into
    /// private fields.
    #[must_use]
    pub fn pending(&self) -> usize {
        self.pending
    }

    /// Last user-facing status message.
    #[must_use]
    pub fn status(&self) -> &str {
        &self.status
    }

    /// Tracks currently shown in the result list.
    #[must_use]
    pub fn tracks(&self) -> &[Track] {
        &self.tracks
    }

    /// Track currently loaded in the transport, if any.
    #[must_use]
    pub fn now_playing(&self) -> Option<&Track> {
        self.now_playing.as_ref()
    }

    /// Whether the transport considers playback active.
    #[must_use]
    pub fn is_playing(&self) -> bool {
        self.playing
    }

    fn send(&mut self, command: Command) {
        if self.command_tx.send(command).is_ok() {
            self.pending += 1;
        } else {
            self.status = "O serviço de música não está disponível.".into();
            self.error = Some(self.status.clone());
        }
    }

    fn start_search(&mut self) {
        let query = self.query.trim().to_owned();
        if query.is_empty() {
            return;
        }
        self.status = "Pesquisando…".into();
        self.send(Command::Search { query, limit: 25 });
    }

    fn play(&mut self, track: Track) {
        // One preparation at a time: a second click must not enqueue the same
        // (or an older) track behind the one already in flight.
        if self.preparing {
            return;
        }
        self.status = format!("Preparando “{}”…", track.title);
        self.preparing = true;
        self.send(Command::PreparePlayback { track });
    }

    fn drain_events(&mut self) {
        while let Ok(event) = self.event_rx.try_recv() {
            self.pending = self.pending.saturating_sub(1);
            match event {
                Event::SearchResults { query, tracks } => {
                    self.status = format!("{} resultado(s) para “{query}”.", tracks.len());
                    self.queue.set_items(tracks.clone());
                    self.tracks = tracks;
                    self.selected_track = None;
                    self.scroll_target = None;
                }
                Event::PlaybackReady { track, path } => match self.audio.play_file(&path) {
                    Ok(()) => {
                        self.preparing = false;
                        self.status = format!("Tocando “{}”.", track.title);
                        self.now_playing = Some(track);
                        self.playing = true;
                    }
                    Err(err) => {
                        // Keep the previous track's state: a failure to open
                        // the next file does not stop audio already playing.
                        self.preparing = false;
                        self.status = err;
                    }
                },
                Event::Playlists { playlists } => {
                    self.playlists = playlists;
                    if let Some(selected) = self.selected_playlist
                        && !self.playlists.iter().any(|list| list.id == selected)
                    {
                        self.selected_playlist = None;
                    }
                }
                Event::PlaylistLoaded { name, tracks } => {
                    if tracks.is_empty() {
                        self.status = format!("A playlist “{name}” está vazia.");
                    } else {
                        self.queue.set_items(tracks.clone());
                        self.tracks = tracks;
                        self.selected_track = None;
                        self.scroll_target = None;
                        if let Some(first) = self.queue.current().cloned() {
                            self.play(first);
                        }
                    }
                }
                Event::SessionRestored {
                    tracks,
                    current_index,
                    volume,
                } => {
                    self.volume = volume.clamp(0.0, 1.0);
                    self.audio.set_volume(self.volume);
                    self.queue.set_items(tracks.clone());
                    if let Some(index) = current_index {
                        self.queue.select(index);
                    }
                    if !tracks.is_empty() {
                        self.status = format!("Sessão restaurada: {} faixa(s).", tracks.len());
                        self.now_playing = self.queue.current().cloned();
                        self.tracks = tracks;
                        self.selected_track = current_index;
                        self.scroll_target = current_index;
                    }
                }
                Event::SessionSaved => {}
                Event::Failed { context, message } => {
                    // A failed search/playlist must not stop audio that is
                    // already playing.
                    self.preparing = false;
                    self.status = format!("{context}: {message}");
                    self.error = Some(self.status.clone());
                }
            }
        }
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.heading("RustSound");
            ui.add_space(16.0);
            let label = ui.label("Buscar no YouTube");
            // The label and the trailing controls already consumed part of the
            // row: measure after them so the field never pushes the theme
            // selector out of the window.
            let field_width = (ui.available_width() - 190.0).max(120.0);
            let response = ui.add(
                egui::TextEdit::singleline(&mut self.query)
                    .hint_text("Artista, música…")
                    .desired_width(field_width),
            );
            let response = response.labelled_by(label.id);
            if !self.settings.open
                && ui.input_mut(|input| input.consume_shortcut(&SEARCH_SHORTCUT))
            {
                response.request_focus();
            }
            self.text_focus = response.has_focus();
            if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                // The same Enter must not also activate the track list.
                self.enter_consumed = true;
                self.start_search();
            }
            if ui.button("Buscar").clicked() {
                self.start_search();
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let theme_combo = egui::ComboBox::from_id_salt("theme")
                    .selected_text(self.theme.label())
                    .width(96.0)
                    .show_ui(ui, |ui| {
                        for kind in ThemeKind::ALL {
                            ui.selectable_value(&mut self.theme, kind, kind.label());
                        }
                    });
                a11y::name_widget(&theme_combo.response, "Tema da interface");
                let _theme_hint = theme_combo.response.on_hover_text("Tema da interface");
                if ui.button("Ajustes").clicked() {
                    self.settings.open_dialog(ui.ctx());
                }
            });
        });
        ui.add_space(8.0);
    }

    fn playlist_panel(&mut self, ui: &mut egui::Ui) {
        ui.add_space(8.0);
        ui.heading("Playlists");
        ui.add_space(4.0);
        let name_label = ui.label(egui::RichText::new("Nome da nova playlist").small().weak());
        ui.horizontal(|ui| {
            let name_field = ui
                .add(
                    egui::TextEdit::singleline(&mut self.new_playlist_name)
                        .hint_text("Nome")
                        .desired_width(100.0),
                )
                .labelled_by(name_label.id);
            self.text_focus |= name_field.has_focus();
            let submitted =
                name_field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if submitted {
                // The same Enter must not reach the track list.
                self.enter_consumed = true;
            }
            if ui.button("Nova playlist").clicked() || submitted {
                let name = self.new_playlist_name.trim().to_owned();
                if !name.is_empty() {
                    self.send(Command::CreatePlaylist { name });
                    self.new_playlist_name.clear();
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
                if self.playlists.is_empty() {
                    ui.label(egui::RichText::new("Nenhuma playlist ainda.").weak());
                }
                for playlist in &self.playlists {
                    let label = format!("{} ({})", playlist.name, playlist.track_count);
                    let response =
                        ui.selectable_label(self.selected_playlist == Some(playlist.id), label);
                    // egui does not scroll focused widgets into view by itself.
                    if response.has_focus() {
                        ui.scroll_to_rect(response.rect, None);
                    }
                    if response.clicked() {
                        clicked = Some(playlist.id);
                    }
                }
            });
        if let Some(id) = clicked {
            self.selected_playlist = Some(id);
        }

        ui.separator();
        let has_selection = self.selected_playlist.is_some();
        let current_track = self
            .now_playing
            .clone()
            .or_else(|| self.queue.current().cloned());
        let add_current = ui.add_enabled(
            has_selection && current_track.is_some(),
            egui::Button::new("Adicionar atual"),
        );
        if add_current
            .on_disabled_hover_text("Selecione uma playlist e uma faixa.")
            .clicked()
            && let (Some(playlist_id), Some(track)) = (self.selected_playlist, current_track)
        {
            self.send(Command::AddToPlaylist {
                playlist_id,
                video_id: track.video_id,
            });
        }
        let play_playlist = ui.add_enabled(has_selection, egui::Button::new("▶ Tocar playlist"));
        if play_playlist
            .on_disabled_hover_text("Selecione uma playlist.")
            .clicked()
            && let Some(playlist_id) = self.selected_playlist
        {
            self.send(Command::PlayPlaylist { playlist_id });
        }
    }

    fn transport(&mut self, ui: &mut egui::Ui) {
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let play_label = if self.playing {
                "⏸ Pausar"
            } else {
                "▶ Tocar"
            };
            let play = ui.add_enabled(self.now_playing.is_some(), egui::Button::new(play_label));
            if play
                .on_disabled_hover_text("Nenhuma faixa carregada.")
                .clicked()
            {
                if self.playing {
                    self.audio.pause();
                    self.playing = false;
                } else if self.audio.is_finished() {
                    // Nothing is loaded (fresh start or restored session):
                    // prepare the selected track instead of resuming silence.
                    if let Some(track) = self.now_playing.clone() {
                        self.play(track);
                    }
                } else {
                    self.audio.resume();
                    self.playing = true;
                }
            }
            if ui.button("⏹ Parar").clicked() {
                self.audio.stop();
                self.playing = false;
                self.preparing = false;
                self.now_playing = None;
            }
            if !self.preparing {
                let next = ui.add_enabled(!self.queue.is_empty(), egui::Button::new("⏭ Próxima"));
                if next.on_disabled_hover_text("A fila está vazia.").clicked()
                    && let Some(track) = self.queue.advance().cloned()
                {
                    self.play(track);
                }
            }
            ui.add_space(12.0);
            if let Some(track) = &self.now_playing {
                ui.add(egui::Label::new(format!("{} — {}", track.title, track.artist)).truncate());
            } else {
                ui.label("Nada tocando");
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let slider =
                    ui.add(egui::Slider::new(&mut self.volume, 0.0..=1.0).show_value(false));
                if slider.changed() {
                    self.audio.set_volume(self.volume);
                }
                let label = ui.label("Volume");
                slider.labelled_by(label.id);
            });
        });
        ui.add_space(6.0);
    }

    fn track_list(&mut self, ui: &mut egui::Ui) {
        if self.tracks.is_empty() {
            // The status line already sits above the list; do not repeat it.
            ui.centered_and_justified(|ui| {
                ui.label(egui::RichText::new("Busque uma música ou abra uma playlist.").weak());
            });
            return;
        }
        let len = self.tracks.len();
        ui.label(egui::RichText::new(format!("{len} faixa(s)")).weak());

        // Keyboard navigation: arrows/Home/End move a selection, Enter plays.
        // Suspended while a text field owns the keyboard, and Enter is ignored
        // when the search field already consumed it in this frame.
        // Never steal keys from a focused widget (button, slider, playlist row):
        // egui already turns Enter into a synthetic click there.
        let no_widget_focus = ui.ctx().memory(|memory| memory.focused().is_none());
        if !self.text_focus {
            let (up, down, home, end, enter) = ui.input(|input| {
                (
                    input.key_pressed(egui::Key::ArrowUp),
                    input.key_pressed(egui::Key::ArrowDown),
                    input.key_pressed(egui::Key::Home),
                    input.key_pressed(egui::Key::End),
                    input.key_pressed(egui::Key::Enter),
                )
            });
            let had_selection = self.selected_track.is_some();
            let mut selected = self.selected_track.unwrap_or(0).min(len - 1);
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
                self.selected_track = Some(selected);
                // Scroll even when the target row is not rendered yet.
                self.scroll_target = Some(selected);
            }
            if enter
                && no_widget_focus
                && !self.enter_consumed
                && let Some(track) = self.tracks.get(selected).cloned()
            {
                self.selected_track = Some(selected);
                if !self.preparing {
                    self.queue.select(selected);
                    self.play(track);
                }
            }
        }

        let selected_index = self.selected_track;
        let row_height = 40.0;
        let mut clicked = None;
        let mut scroll = egui::ScrollArea::vertical();
        if let Some(target) = self.scroll_target.take() {
            // `show_rows` advances by row height plus item spacing.
            let row_step = row_height + ui.spacing().item_spacing.y;
            #[allow(clippy::cast_precision_loss)]
            let offset = (target as f32 * row_step - 120.0).max(0.0);
            scroll = scroll.vertical_scroll_offset(offset);
        }
        scroll.show_rows(ui, row_height, len, |ui, range| {
            for index in range {
                let track = &self.tracks[index];
                let duration = track.duration_label().unwrap_or_default();
                let selected = selected_index == Some(index);
                let label = format!("{}  ·  {}  ·  {}", track.title, track.artist, duration);
                let accessible = if selected {
                    format!("{label}, selecionada")
                } else {
                    label.clone()
                };
                // Stable id per track: filtering/sorting must not move focus
                // or widget state to another row.
                let response = ui
                    // The same video can legitimately appear twice in a queue.
                    .push_id((track.video_id.as_str(), index), |ui| {
                        ui.horizontal(|ui| {
                            ui.set_height(row_height);
                            let row_rect = ui.max_rect();
                            if selected {
                                ui.painter().rect_filled(
                                    row_rect,
                                    0.0,
                                    ui.visuals().selection.bg_fill,
                                );
                            }
                            ui.add(egui::Label::new(label).truncate());
                            // The whole row is the target, not just the text.
                            let response = ui.interact(
                                row_rect,
                                ui.scope_id().with("row"),
                                egui::Sense::click(),
                            );
                            // A row built from `interact` has no name of its
                            // own; without this a screen reader says "button".
                            a11y::name_widget(&response, &accessible);
                            response
                        })
                        .inner
                    })
                    .inner;
                if response.clicked() {
                    clicked = Some(index);
                }
            }
        });
        if let Some(index) = clicked {
            self.selected_track = Some(index);
            // Only move the queue cursor if playback will actually start.
            if !self.preparing
                && let Some(track) = self.tracks.get(index).cloned()
            {
                self.queue.select(index);
                self.play(track);
            }
        }
    }

    /// Reinstalls the theme and forwards motion/scale preferences.
    ///
    /// Called before drawing and again after the settings surface, because a
    /// theme picked inside it should affect the very next frame.
    fn apply_preferences(&mut self, ctx: &egui::Context) {
        if self.applied_theme != Some(self.theme) {
            self.theme.apply(ctx);
            self.applied_theme = Some(self.theme);
            self.settings.invalidate_style();
        }
        self.settings.apply(ctx);
    }
}

impl eframe::App for RustSoundApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.drain_events();
        self.apply_preferences(ui.ctx());

        let busy = self.pending > 0;
        if busy || self.playing {
            ui.ctx().request_repaint_after(Duration::from_millis(200));
        }
        if self.playing && !self.preparing && self.audio.is_finished() {
            self.playing = false;
            if let Some(next) = self.queue.advance().cloned() {
                self.play(next);
            }
        }

        egui::Panel::top("top_bar").show(ui, |ui| self.top_bar(ui));
        egui::Panel::bottom("transport").show(ui, |ui| self.transport(ui));
        egui::Panel::left("playlists")
            .resizable(true)
            .default_size(220.0)
            .min_size(180.0)
            .show(ui, |ui| self.playlist_panel(ui));
        egui::CentralPanel::default().show(ui, |ui| {
            if let Some(message) = self.error.clone() {
                if views::settings::error_banner(ui, &message) {
                    self.error = None;
                }
                ui.separator();
            }
            if self.pending > 0 {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(&self.status);
                });
            } else {
                ui.label(egui::RichText::new(&self.status).weak());
            }
            ui.separator();
            self.track_list(ui);
        });
        // Drawn after the panels: a modal must sit above the whole window.
        views::settings::show(ui.ctx(), &mut self.settings, &mut self.theme);
        self.apply_preferences(ui.ctx());
        // One-frame ownership: set by the search/name fields, read by the list.
        self.enter_consumed = false;
    }

    /// Persists the queue, current track and volume before the process exits.
    ///
    /// This waits for the controller's acknowledgement because the controller
    /// thread would otherwise be killed with the process. It runs at shutdown,
    /// never in the frame loop.
    fn on_exit(&mut self) {
        // An empty queue must never overwrite the previous session.
        if self.queue.is_empty() && self.now_playing.is_none() {
            return;
        }
        let current = self
            .now_playing
            .as_ref()
            .or_else(|| self.queue.current())
            .map(|track| track.video_id.clone());
        let mut queue: Vec<_> = self
            .queue
            .items()
            .iter()
            .map(|track| track.video_id.clone())
            .collect();
        // What was actually playing wins over the queue cursor, and must be
        // part of the saved queue or the next session cannot select it.
        if let Some(current) = &current
            && !queue.contains(current)
        {
            queue.push(current.clone());
        }
        if self
            .command_tx
            .send(Command::SaveSession {
                queue,
                current,
                volume: self.volume,
            })
            .is_err()
        {
            return;
        }
        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                break;
            }
            match self.event_rx.recv_timeout(remaining) {
                Ok(Event::SessionSaved) | Err(_) => break,
                Ok(_) => {}
            }
        }
    }
}
