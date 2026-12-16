//! Shared test doubles and helpers for the `rustsound-ui` integration tests.

#![allow(dead_code)]

use std::{
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        mpsc::{self, Receiver, Sender},
    },
    time::Duration,
};

use egui_kittest::{Harness, kittest::Queryable};
use rustsound_core::{AudioControl, Command, Event, Track, VideoId};
use rustsound_ui::RustSoundApp;

/// One call observed by [`FakeAudio`].
#[derive(Debug, Clone, PartialEq)]
pub enum AudioCall {
    PlayFile(PathBuf),
    Pause,
    Resume,
    Stop,
    SetVolume(f32),
}

#[derive(Debug, Default)]
struct FakeAudioState {
    calls: Vec<AudioCall>,
    finished: bool,
}

/// In-memory [`AudioControl`] that records every call.
///
/// Clones share the same log, so a test keeps one handle while the app owns
/// another inside its `Box<dyn AudioControl>`.
#[derive(Debug, Clone, Default)]
pub struct FakeAudio {
    state: Arc<Mutex<FakeAudioState>>,
}

impl FakeAudio {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Every call recorded so far, in order.
    #[must_use]
    pub fn calls(&self) -> Vec<AudioCall> {
        self.state.lock().unwrap().calls.clone()
    }

    /// Paths passed to `play_file`, in order.
    #[must_use]
    pub fn played_files(&self) -> Vec<PathBuf> {
        self.calls()
            .into_iter()
            .filter_map(|call| match call {
                AudioCall::PlayFile(path) => Some(path),
                _ => None,
            })
            .collect()
    }

    /// Makes `is_finished` report `finished` on the next frame.
    pub fn set_finished(&self, finished: bool) {
        self.state.lock().unwrap().finished = finished;
    }

    fn record(&self, call: AudioCall) {
        self.state.lock().unwrap().calls.push(call);
    }
}

impl AudioControl for FakeAudio {
    fn play_file(&mut self, path: &Path) -> Result<(), String> {
        self.record(AudioCall::PlayFile(path.to_path_buf()));
        Ok(())
    }

    fn pause(&mut self) {
        self.record(AudioCall::Pause);
    }

    fn resume(&mut self) {
        self.record(AudioCall::Resume);
    }

    fn stop(&mut self) {
        self.record(AudioCall::Stop);
    }

    fn set_volume(&mut self, volume: f32) {
        self.record(AudioCall::SetVolume(volume));
    }

    fn is_finished(&self) -> bool {
        self.state.lock().unwrap().finished
    }

    fn position(&self) -> Duration {
        Duration::ZERO
    }
}

/// A mounted [`RustSoundApp`] plus the ends of the channels the test drives.
pub struct TestApp {
    pub harness: Harness<'static, RustSoundApp>,
    pub commands: Receiver<Command>,
    pub events: Sender<Event>,
    pub audio: FakeAudio,
}

impl TestApp {
    /// Types `query` into the search field.
    pub fn type_query(&mut self, query: &str) {
        let field = self.harness.get_by_label("Buscar no YouTube");
        field.click();
        self.harness.step();
        self.harness
            .get_by_label("Buscar no YouTube")
            .type_text(query);
        self.harness.step();
    }

    /// Discards commands sent during startup (session and playlist loads).
    pub fn drain_commands(&self) {
        while self.commands.try_recv().is_ok() {}
    }

    /// Takes the next command the UI sent, panicking when there is none.
    pub fn next_command(&self) -> Command {
        self.commands
            .try_recv()
            .expect("the UI should have sent a command")
    }
}

/// Builds a headless app wired to a fresh channel pair and a [`FakeAudio`].
#[must_use]
pub fn test_app() -> TestApp {
    let (command_tx, commands) = mpsc::channel();
    let (events, event_rx) = mpsc::channel();
    let audio = FakeAudio::new();
    let harness = Harness::builder()
        .with_size([900.0, 600.0])
        .allow_missing_glyphs()
        .build_eframe(|_cc| RustSoundApp::new(command_tx, event_rx, Box::new(audio.clone())));
    TestApp {
        harness,
        commands,
        events,
        audio,
    }
}

/// Builds a track with a valid id, title and artist.
#[must_use]
pub fn track(id: &str, title: &str) -> Track {
    Track::new(VideoId::parse(id).unwrap(), title, "Artista")
}
