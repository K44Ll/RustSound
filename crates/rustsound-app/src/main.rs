//! RustSound desktop binary: composition root.
//!
//! Wires the YouTube source, the database and the audio adapter to the egui
//! front-end through typed channels. No service detail leaks into the UI.

mod cache;

use std::{
    path::{Path, PathBuf},
    sync::mpsc,
    thread,
};

use directories::ProjectDirs;
use rustsound_audio::RodioAudio;
use rustsound_core::{AudioControl, Command, DEFAULT_VOLUME, Event, Track, VideoId};
use rustsound_db::{Database, SessionState};
use rustsound_ui::{RustSoundApp, UnavailableAudio};
use rustsound_youtube::{InnertubeSearch, YouTubeError, YouTubeGateway, YtDlpGateway};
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
    // Both directories must exist before SQLite or yt-dlp touch them; a fresh
    // install has neither.
    for dir in [&data_dir, &cache_dir] {
        if let Err(err) = std::fs::create_dir_all(dir) {
            tracing::warn!(?err, path = %dir.display(), "não foi possível criar diretório");
        }
    }

    let (command_tx, command_rx) = mpsc::channel();
    let (event_tx, event_rx) = mpsc::channel();

    let db_path = data_dir.join("library.db");
    thread::Builder::new()
        .name("controller".into())
        .spawn(move || Controller::new(&db_path, event_tx, cache_dir).run(&command_rx))
        .expect("spawn controller");

    let audio: Box<dyn AudioControl> = match RodioAudio::new() {
        Ok(audio) => Box::new(audio),
        Err(err) => {
            tracing::warn!(%err, "áudio indisponível");
            Box::new(UnavailableAudio::new(err.to_string()))
        }
    };

    // The icon is compiled in: the binary must show the same mark in the
    // taskbar and alt-tab menu after being copied elsewhere.
    let viewport = eframe::egui::ViewportBuilder::default()
        .with_inner_size([1280.0, 800.0])
        .with_min_inner_size([960.0, 640.0])
        .with_title("RustSound");
    let viewport =
        if let Ok(icon) = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")) {
            viewport.with_icon(icon)
        } else {
            tracing::warn!("ícone da janela indisponível");
            viewport
        };
    let options = eframe::NativeOptions {
        viewport,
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
/// This is the only place that touches SQLite, matching ADR-0004. Every
/// command answers with exactly one event so the UI can track pending work.
struct Controller {
    gateway: Result<YtDlpGateway, YouTubeError>,
    innertube: InnertubeSearch,
    db: Option<Database>,
    events: mpsc::Sender<Event>,
    cache_dir: PathBuf,
}

impl Controller {
    fn new(db_path: &Path, events: mpsc::Sender<Event>, cache_dir: PathBuf) -> Self {
        let gateway = YtDlpGateway::discover().map(|gateway| {
            // Escape hatch for YouTube's bot check; documented in README.
            if let Some(path) = std::env::var_os("RUSTSOUND_COOKIES") {
                gateway.with_cookies(path)
            } else if let Some(browser) = std::env::var_os("RUSTSOUND_COOKIES_FROM_BROWSER") {
                gateway.with_cookies_from_browser(browser.to_string_lossy().into_owned())
            } else {
                gateway
            }
        });
        if let Err(err) = &gateway {
            tracing::warn!(%err, "fonte do YouTube indisponível");
        }
        let db = match Database::open(db_path) {
            Ok(db) => Some(db),
            Err(err) => {
                tracing::error!(%err, "banco indisponível");
                None
            }
        };
        Self {
            gateway,
            innertube: InnertubeSearch::new(),
            db,
            events,
            cache_dir,
        }
    }

    fn run(mut self, commands: &mpsc::Receiver<Command>) {
        while let Ok(command) = commands.recv() {
            self.handle(command);
        }
    }

    fn handle(&mut self, command: Command) {
        match command {
            Command::Search { query, limit } => self.search(query, limit),
            Command::PreparePlayback { track } => self.prepare_playback(track),
            Command::LoadSession => self.load_session(),
            Command::SaveSession {
                queue,
                current,
                volume,
            } => self.save_session(queue, current, volume),
            Command::LoadPlaylists => self.send_playlists(),
            Command::CreatePlaylist { name } => self.create_playlist(&name),
            Command::AddToPlaylist {
                playlist_id,
                video_id,
            } => self.add_to_playlist(playlist_id, &video_id),
            Command::PlayPlaylist { playlist_id } => self.play_playlist(playlist_id),
        }
    }

    fn search(&mut self, query: String, limit: usize) {
        // InnerTube first: pure Rust, no external process. yt-dlp is the
        // fallback only on error; an empty answer is a valid answer and must
        // not cost another 60 s of process time. Both errors are preserved.
        if query.trim().is_empty() {
            let _ = self.events.send(Event::SearchResults {
                query,
                tracks: Vec::new(),
            });
            return;
        }
        // An empty InnerTube answer may mean "no results" or "the schema
        // changed", so it also falls back to yt-dlp (paying its latency); a
        // second empty answer is then treated as genuinely empty.
        let result = match self.innertube.search(&query, limit) {
            Ok(tracks) if !tracks.is_empty() => Ok(tracks),
            Ok(empty) => match &self.gateway {
                Ok(gateway) => gateway.search(&query, limit).or(Ok(empty)),
                // A valid empty answer is better than a misleading "tool
                // not found".
                Err(_) => Ok(empty),
            },
            Err(inner) => match &self.gateway {
                Ok(gateway) => gateway.search(&query, limit).map_err(|outer| {
                    // Keep the actionable yt-dlp variant; log the other cause.
                    tracing::warn!(%inner, %outer, "busca falhou nas duas fontes");
                    outer
                }),
                Err(discover) => {
                    tracing::warn!(%inner, %discover, "InnerTube falhou e yt-dlp indisponível");
                    Err(YouTubeError::ToolNotFound)
                }
            },
        };
        match result {
            Ok(tracks) => {
                if let Some(db) = &mut self.db {
                    for track in &tracks {
                        if let Err(err) = db.upsert_track(track) {
                            tracing::warn!(%err, "falha ao salvar faixa");
                        }
                    }
                }
                self.send(Event::SearchResults { query, tracks });
            }
            Err(err) => self.fail("Pesquisa", &err.to_string()),
        }
    }

    fn prepare_playback(&mut self, track: Track) {
        if let Err(err) = cache::evict_cache(&self.cache_dir, cache::CACHE_LIMIT_BYTES) {
            tracing::warn!(%err, "falha ao aplicar o limite do cache");
        }
        let result = match &self.gateway {
            Ok(gateway) => gateway.download_audio(&track.video_id, &self.cache_dir),
            Err(_) => Err(YouTubeError::ToolNotFound),
        };
        match result {
            Ok(path) => {
                if let Some(db) = &mut self.db {
                    let _ = db.record_play(&track.video_id);
                }
                self.send(Event::PlaybackReady { track, path });
            }
            Err(err) => self.fail(&format!("Reproduzir “{}”", track.title), &err.to_string()),
        }
    }

    fn load_session(&self) {
        match self.db.as_ref().map(Database::load_session) {
            Some(Ok(session)) => {
                let (tracks, current_index, volume) =
                    restore_queue(self.db.as_ref(), session.as_ref());
                self.send(Event::SessionRestored {
                    tracks,
                    current_index,
                    volume,
                });
            }
            Some(Err(err)) => self.fail("Restaurar sessão", &err.to_string()),
            None => self.send(Event::SessionRestored {
                tracks: Vec::new(),
                current_index: None,
                volume: DEFAULT_VOLUME,
            }),
        }
    }

    fn save_session(&mut self, queue: Vec<VideoId>, current: Option<VideoId>, volume: f32) {
        let result = match &mut self.db {
            Some(db) => db.save_session(&SessionState {
                queue,
                current,
                volume,
            }),
            None => Ok(()),
        };
        match result {
            Ok(()) => self.send(Event::SessionSaved),
            Err(err) => self.fail("Salvar sessão", &err.to_string()),
        }
    }

    fn send_playlists(&self) {
        let playlists = match &self.db {
            Some(db) => db.playlists(),
            None => Ok(Vec::new()),
        };
        match playlists {
            Ok(playlists) => self.send(Event::Playlists { playlists }),
            Err(err) => self.fail("Listar playlists", &err.to_string()),
        }
    }

    fn create_playlist(&mut self, name: &str) {
        let result = match &mut self.db {
            Some(db) => db.create_playlist(name).map(|_| ()),
            None => Ok(()),
        };
        match result {
            Ok(()) => self.send_playlists(),
            Err(err) => self.fail("Criar playlist", &err.to_string()),
        }
    }

    fn add_to_playlist(&mut self, playlist_id: i64, video_id: &VideoId) {
        let result = match &mut self.db {
            Some(db) => db.add_to_playlist(playlist_id, video_id),
            None => Ok(()),
        };
        match result {
            Ok(()) => self.send_playlists(),
            Err(err) => self.fail("Adicionar à playlist", &err.to_string()),
        }
    }

    fn play_playlist(&self, playlist_id: i64) {
        let loaded = match &self.db {
            Some(db) => db.playlist_tracks(playlist_id).map(|tracks| {
                let name = db
                    .playlists()
                    .ok()
                    .and_then(|all| {
                        all.into_iter()
                            .find(|playlist| playlist.id == playlist_id)
                            .map(|playlist| playlist.name)
                    })
                    .unwrap_or_else(|| "Playlist".into());
                (name, tracks)
            }),
            None => Ok((String::from("Playlist"), Vec::new())),
        };
        match loaded {
            Ok((name, tracks)) => self.send(Event::PlaylistLoaded { name, tracks }),
            Err(err) => self.fail("Tocar playlist", &err.to_string()),
        }
    }

    fn send(&self, event: Event) {
        let _ = self.events.send(event);
    }

    fn fail(&self, context: &str, message: &str) {
        self.send(Event::Failed {
            context: context.to_owned(),
            message: message.to_owned(),
        });
    }
}

/// Rebuilds the saved queue from the library, dropping tracks that no longer
/// exist. Returns the tracks, the cursor index and the volume.
fn restore_queue(
    db: Option<&Database>,
    session: Option<&SessionState>,
) -> (Vec<Track>, Option<usize>, f32) {
    let Some(session) = session else {
        return (Vec::new(), None, DEFAULT_VOLUME);
    };
    let mut tracks = Vec::with_capacity(session.queue.len());
    for video_id in &session.queue {
        match db.map(|db| db.track(video_id)) {
            Some(Ok(Some(track))) => tracks.push(track),
            Some(Ok(None)) | None => {}
            Some(Err(err)) => tracing::warn!(%err, "falha ao restaurar faixa"),
        }
    }
    let current_index = session
        .current
        .as_ref()
        .and_then(|current| tracks.iter().position(|track| &track.video_id == current));
    (tracks, current_index, session.volume)
}
