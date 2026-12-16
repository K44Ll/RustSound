//! RustSound desktop binary: composition root.
//!
//! Wires the YouTube source, the database and the audio adapter to the egui
//! front-end through typed channels. No service detail leaks into the UI.

use std::{sync::mpsc, thread};

use directories::ProjectDirs;
use rustsound_audio::RodioAudio;
use rustsound_core::{AudioControl, Command, Event};
use rustsound_db::Database;
use rustsound_ui::{RustSoundApp, UnavailableAudio};
use rustsound_youtube::{YouTubeError, YouTubeGateway, YtDlpGateway};
use tracing_subscriber::EnvFilter;

fn main() -> eframe::Result {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let dirs = ProjectDirs::from("dev", "RustSound", "RustSound").unwrap_or_else(|| {
        ProjectDirs::from("dev", "RustSound", "RustSound").expect("project dirs")
    });
    let data_dir = dirs.data_local_dir().to_path_buf();
    let cache_dir = dirs.cache_dir().join("audio");
    if let Err(err) = std::fs::create_dir_all(&cache_dir) {
        tracing::warn!(?err, "não foi possível criar o cache de áudio");
    }

    let (command_tx, command_rx) = mpsc::channel();
    let (event_tx, event_rx) = mpsc::channel();

    let db_path = data_dir.join("library.db");
    thread::Builder::new()
        .name("controller".into())
        .spawn(move || controller(&command_rx, &event_tx, &db_path, &cache_dir))
        .expect("spawn controller");

    let audio: Box<dyn AudioControl> = match RodioAudio::new() {
        Ok(audio) => Box::new(audio),
        Err(err) => {
            tracing::warn!(%err, "áudio indisponível");
            Box::new(UnavailableAudio::new(err.to_string()))
        }
    };

    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([960.0, 640.0])
            .with_title("RustSound"),
        ..Default::default()
    };

    eframe::run_native(
        "RustSound",
        options,
        Box::new(move |_cc| Ok(Box::new(RustSoundApp::new(command_tx, event_rx, audio)))),
    )
}

/// Owns the YouTube gateway and the database connection for the whole session.
///
/// This is the only thread that touches SQLite, matching ADR-0004.
fn controller(
    command_rx: &mpsc::Receiver<Command>,
    event_tx: &mpsc::Sender<Event>,
    db_path: &std::path::Path,
    cache_dir: &std::path::Path,
) {
    let gateway = YtDlpGateway::discover();
    if let Err(err) = &gateway {
        tracing::warn!(%err, "fonte do YouTube indisponível");
    }
    let mut db = match Database::open(db_path) {
        Ok(db) => Some(db),
        Err(err) => {
            tracing::error!(%err, "banco indisponível");
            None
        }
    };

    while let Ok(command) = command_rx.recv() {
        match command {
            Command::Search { query, limit } => {
                let result = match &gateway {
                    Ok(gateway) => gateway.search(&query, limit),
                    Err(_) => Err(YouTubeError::ToolNotFound),
                };
                match result {
                    Ok(tracks) => {
                        if let Some(db) = &mut db {
                            for track in &tracks {
                                if let Err(err) = db.upsert_track(track) {
                                    tracing::warn!(%err, "falha ao salvar faixa");
                                }
                            }
                        }
                        let _ = event_tx.send(Event::SearchResults { query, tracks });
                    }
                    Err(err) => {
                        let _ = event_tx.send(Event::Failed {
                            context: "Pesquisa".into(),
                            message: err.to_string(),
                        });
                    }
                }
            }
            Command::PreparePlayback { track } => {
                let result = match &gateway {
                    Ok(gateway) => gateway.download_audio(&track.video_id, cache_dir),
                    Err(_) => Err(YouTubeError::ToolNotFound),
                };
                match result {
                    Ok(path) => {
                        if let Some(db) = &mut db {
                            let _ = db.record_play(&track.video_id);
                        }
                        let _ = event_tx.send(Event::PlaybackReady { track, path });
                    }
                    Err(err) => {
                        let _ = event_tx.send(Event::Failed {
                            context: format!("Reproduzir “{}”", track.title),
                            message: err.to_string(),
                        });
                    }
                }
            }
        }
    }
}
