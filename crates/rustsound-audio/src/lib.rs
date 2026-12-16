//! Audio playback adapter.
//!
//! The first implementation uses `rodio` over `cpal` (WASAPI on Windows) with a
//! `symphonia` decoder. The engine is deliberately hidden behind
//! [`rustsound_core::AudioControl`]: replacing it with a custom real-time engine
//! must not touch the UI.

use std::{fs::File, io::BufReader, path::Path, time::Duration};

use rodio::{Decoder, DeviceSinkBuilder, DeviceSinkError, MixerDeviceSink, Player};
use rustsound_core::AudioControl;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AudioError {
    #[error("não foi possível abrir a saída de áudio: {0}")]
    Device(#[from] DeviceSinkError),
}

/// `rodio`-backed playback.
///
/// The device handle must outlive the player; both live in this struct, which
/// stays on the UI thread.
pub struct RodioAudio {
    _device: MixerDeviceSink,
    player: Player,
}

impl RodioAudio {
    /// Opens the default output device.
    ///
    /// # Errors
    /// Fails when there is no audio device or the stream cannot be created.
    pub fn new() -> Result<Self, AudioError> {
        let device = DeviceSinkBuilder::open_default_sink()?;
        let player = Player::connect_new(device.mixer());
        Ok(Self {
            _device: device,
            player,
        })
    }
}

impl AudioControl for RodioAudio {
    fn play_file(&mut self, path: &Path) -> Result<(), String> {
        let file = File::open(path)
            .map_err(|err| format!("não foi possível abrir {}: {err}", path.display()))?;
        let decoder = Decoder::try_from(BufReader::new(file))
            .map_err(|err| format!("formato de áudio não suportado: {err}"))?;
        // clear() waits for the audio thread; skip it when nothing is queued.
        if !self.player.empty() {
            self.player.clear();
        }
        // Short fade-in avoids the click when a track starts or replaces another.
        self.player
            .append(rodio::Source::fade_in(decoder, Duration::from_millis(40)));
        self.player.play();
        Ok(())
    }

    fn pause(&mut self) {
        self.player.pause();
    }

    fn resume(&mut self) {
        self.player.play();
    }

    fn stop(&mut self) {
        if !self.player.empty() {
            self.player.clear();
        }
    }

    fn set_volume(&mut self, volume: f32) {
        self.player.set_volume(volume.clamp(0.0, 1.5));
    }

    fn is_finished(&self) -> bool {
        self.player.empty()
    }

    fn position(&self) -> Duration {
        self.player.get_pos()
    }
}
