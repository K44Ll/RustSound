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

pub mod theme;
mod views;

pub use theme::ThemeKind;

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
                }
            }
        }
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.heading("RustSound");
            ui.add_space(16.0);
            views::library::search_bar(self, ui);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                egui::ComboBox::from_id_salt("theme")
                    .selected_text(self.theme.label())
                    .width(96.0)
                    .show_ui(ui, |ui| {
                        for kind in ThemeKind::ALL {
                            ui.selectable_value(&mut self.theme, kind, kind.label());
                        }
                    });
            });
        });
        ui.add_space(8.0);
    }

    fn transport(&mut self, ui: &mut egui::Ui) {
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let play_label = if self.playing {
                "⏸ Pausar"
            } else {
                "▶ Tocar"
            };
            if ui
                .add_enabled(self.now_playing.is_some(), egui::Button::new(play_label))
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
            if !self.preparing
                && ui
                    .add_enabled(!self.queue.is_empty(), egui::Button::new("⏭ Próxima"))
                    .clicked()
                && let Some(next) = self.queue.advance().cloned()
            {
                self.play(next);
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
}

impl eframe::App for RustSoundApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.drain_events();

        if self.applied_theme != Some(self.theme) {
            self.theme.apply(ui.ctx());
            self.applied_theme = Some(self.theme);
        }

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
            .show(ui, |ui| views::library::playlist_panel(self, ui));
        egui::CentralPanel::default().show(ui, |ui| {
            views::library::library_panel(self, ui);
        });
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
