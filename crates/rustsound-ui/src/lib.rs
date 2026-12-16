//! egui front-end for RustSound.
//!
//! The UI owns no service: it sends [`Command`]s through a channel, renders
//! [`Event`]s, and drives a [`AudioControl`] trait object. No blocking I/O runs
//! in the frame loop.

use std::{
    sync::mpsc::{Receiver, Sender},
    time::Duration,
};

use eframe::egui;
use rustsound_core::{AudioControl, Command, Event, Queue, Track};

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
pub struct RustSoundApp {
    query: String,
    tracks: Vec<Track>,
    queue: Queue,
    now_playing: Option<Track>,
    status: String,
    volume: f32,
    pending: usize,
    playing: bool,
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
        Self {
            query: String::new(),
            tracks: Vec::new(),
            queue: Queue::new(),
            now_playing: None,
            status: "Pesquise no YouTube para começar.".into(),
            volume: 0.8,
            pending: 0,
            playing: false,
            command_tx,
            event_rx,
            audio,
        }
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
        self.status = format!("Preparando “{}”…", track.title);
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
                }
                Event::PlaybackReady { track, path } => match self.audio.play_file(&path) {
                    Ok(()) => {
                        self.status = format!("Tocando “{}”.", track.title);
                        self.now_playing = Some(track);
                        self.playing = true;
                    }
                    Err(err) => {
                        self.status = err;
                        self.playing = false;
                    }
                },
                Event::Failed { context, message } => {
                    self.status = format!("{context}: {message}");
                    self.playing = false;
                }
            }
        }
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.heading("RustSound");
            ui.add_space(16.0);
            let field_width = (ui.available_width() - 90.0).max(120.0);
            let response = ui.add(
                egui::TextEdit::singleline(&mut self.query)
                    .hint_text("Buscar no YouTube…")
                    .desired_width(field_width),
            );
            if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                self.start_search();
            }
            if ui.button("Buscar").clicked() {
                self.start_search();
            }
        });
        ui.add_space(8.0);
    }

    fn transport(&mut self, ui: &mut egui::Ui) {
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if ui
                .button(if self.playing {
                    "⏸ Pausar"
                } else {
                    "▶ Tocar"
                })
                .clicked()
            {
                if self.playing {
                    self.audio.pause();
                    self.playing = false;
                } else {
                    self.audio.resume();
                    self.playing = true;
                }
            }
            if ui.button("⏹ Parar").clicked() {
                self.audio.stop();
                self.playing = false;
                self.now_playing = None;
            }
            if ui.button("⏭ Próxima").clicked()
                && let Some(next) = self.queue.advance().cloned()
            {
                self.play(next);
            }
            ui.add_space(12.0);
            if let Some(track) = &self.now_playing {
                ui.label(format!("{} — {}", track.title, track.artist));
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
            ui.centered_and_justified(|ui| {
                ui.label(&self.status);
            });
            return;
        }
        let row_height = 40.0;
        let mut to_play = None;
        egui::ScrollArea::vertical().show_rows(ui, row_height, self.tracks.len(), |ui, range| {
            for index in range {
                let track = &self.tracks[index];
                let duration = track.duration_label().unwrap_or_default();
                let label = format!("{}  ·  {}  ·  {}", track.title, track.artist, duration);
                let response = ui.add_sized(
                    [ui.available_width(), row_height],
                    egui::Button::new(label).frame(false),
                );
                if response.clicked() {
                    to_play = Some(track.clone());
                }
            }
        });
        if let Some(track) = to_play {
            self.play(track);
        }
    }
}

impl eframe::App for RustSoundApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.drain_events();

        let busy = self.pending > 0;
        if busy || self.playing {
            ui.ctx().request_repaint_after(Duration::from_millis(200));
        }
        if self.playing && self.audio.is_finished() {
            self.playing = false;
            if let Some(next) = self.queue.advance().cloned() {
                self.play(next);
            }
        }

        egui::Panel::top("top_bar").show(ui, |ui| self.top_bar(ui));
        egui::Panel::bottom("transport").show(ui, |ui| self.transport(ui));
        egui::CentralPanel::default().show(ui, |ui| {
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
    }
}
