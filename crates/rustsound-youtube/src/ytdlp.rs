use std::{
    env,
    io::Read,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::mpsc,
    time::{Duration, Instant},
};

use rustsound_core::{Track, VideoId};
use serde_json::Value;

use crate::gateway::{StreamUrl, YouTubeError, YouTubeGateway};

/// Result of running an external command, reduced to what the adapter needs.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CommandOutput {
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
}

/// Abstraction over process execution so the adapter is testable without the
/// real `yt-dlp` binary.
pub trait CommandRunner: Send + Sync {
    /// # Errors
    /// Returns [`YouTubeError::ToolNotFound`] when the program cannot be spawned,
    /// or [`YouTubeError::Network`] when `timeout` expires.
    fn run(
        &self,
        program: &Path,
        args: &[String],
        timeout: Duration,
    ) -> Result<CommandOutput, YouTubeError>;
}

/// Runs real child processes, without a shell.
///
/// Arguments are passed as a vector, so a query can never be interpreted as a
/// shell command.
#[derive(Debug, Default, Clone, Copy)]
pub struct ProcessRunner;

const POLL_INTERVAL: Duration = Duration::from_millis(25);

/// Cap on captured stdout/stderr: yt-dlp output is metadata-sized, and a
/// hostile or runaway process must not exhaust memory.
const MAX_CAPTURED_OUTPUT: u64 = 1024 * 1024;

/// Metadata operations must fail fast; a full audio download may take longer.
const SEARCH_TIMEOUT: Duration = Duration::from_secs(60);
const RESOLVE_TIMEOUT: Duration = Duration::from_secs(60);
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(900);

impl CommandRunner for ProcessRunner {
    fn run(
        &self,
        program: &Path,
        args: &[String],
        timeout: Duration,
    ) -> Result<CommandOutput, YouTubeError> {
        let mut command = Command::new(program);
        command
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            // Never flash a console window for the extractor.
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            command.creation_flags(CREATE_NO_WINDOW);
        }
        let mut child = command.spawn().map_err(|err| match err.kind() {
            std::io::ErrorKind::NotFound => YouTubeError::ToolNotFound,
            _ => YouTubeError::Process(err.to_string()),
        })?;

        // Drain both pipes on their own threads. Waiting for exit first would
        // deadlock as soon as yt-dlp fills a pipe buffer. Results come back
        // through channels so collection also has a deadline: a grandchild
        // holding the pipe must never block us.
        let (stdout_tx, stdout_rx) = mpsc::channel();
        let (stderr_tx, stderr_rx) = mpsc::channel();
        if let Some(pipe) = child.stdout.take() {
            std::thread::spawn(move || {
                let mut buffer = Vec::new();
                let _ = pipe.take(MAX_CAPTURED_OUTPUT).read_to_end(&mut buffer);
                let _ = stdout_tx.send(buffer);
            });
        }
        if let Some(pipe) = child.stderr.take() {
            std::thread::spawn(move || {
                let mut buffer = Vec::new();
                let _ = pipe.take(MAX_CAPTURED_OUTPUT).read_to_end(&mut buffer);
                let _ = stderr_tx.send(buffer);
            });
        }

        let start = Instant::now();
        let status = loop {
            if let Some(status) = child
                .try_wait()
                .map_err(|err| YouTubeError::Process(err.to_string()))?
            {
                break status;
            }
            if start.elapsed() >= timeout {
                let _ = child.kill();
                let _ = child.wait();
                // Do not join the readers here: a grandchild process can keep
                // the pipe open and joining would hang past the deadline.
                return Err(YouTubeError::Network(format!(
                    "yt-dlp excedeu {} s",
                    timeout.as_secs()
                )));
            }
            std::thread::sleep(POLL_INTERVAL);
        };

        // Generous: a slow reader must not be mistaken for an empty output.
        let drain_deadline = Duration::from_secs(10);
        let stdout = stdout_rx.recv_timeout(drain_deadline).unwrap_or_default();
        let stderr = stderr_rx.recv_timeout(drain_deadline).unwrap_or_default();
        Ok(CommandOutput {
            success: status.success(),
            stdout: String::from_utf8_lossy(&stdout).into_owned(),
            stderr: String::from_utf8_lossy(&stderr).into_owned(),
        })
    }
}

/// `yt-dlp` adapter.
///
/// `yt-dlp` is an external, actively maintained extractor. Bundling a known
/// version on Windows (or requiring it on PATH) is more robust than a pure-Rust
/// extractor that silently rots when YouTube changes.
#[derive(Debug, Clone)]
pub struct YtDlpGateway<R = ProcessRunner> {
    binary: PathBuf,
    runner: R,
    cookies: Option<PathBuf>,
    cookies_from_browser: Option<String>,
}

impl YtDlpGateway<ProcessRunner> {
    /// Uses `RUSTSOUND_YTDLP` when set, otherwise looks for `yt-dlp` next to
    /// the executable and on `PATH`.
    ///
    /// # Errors
    /// Returns [`YouTubeError::ToolNotFound`] when no binary is found.
    pub fn discover() -> Result<Self, YouTubeError> {
        let binary = locate_ytdlp()?;
        Ok(Self {
            binary,
            runner: ProcessRunner,
            cookies: None,
            cookies_from_browser: None,
        })
    }
}

impl<R: CommandRunner> YtDlpGateway<R> {
    #[must_use]
    pub fn new(binary: impl Into<PathBuf>, runner: R) -> Self {
        Self {
            binary: binary.into(),
            runner,
            cookies: None,
            cookies_from_browser: None,
        }
    }

    /// Uses a Netscape cookie file. This is the escape hatch when YouTube
    /// demands a sign-in ("confirm you're not a bot").
    #[must_use]
    pub fn with_cookies(mut self, path: impl Into<PathBuf>) -> Self {
        self.cookies = Some(path.into());
        self
    }

    /// Reads cookies from an installed browser (`chrome`, `firefox`, ...).
    #[must_use]
    pub fn with_cookies_from_browser(mut self, browser: impl Into<String>) -> Self {
        self.cookies_from_browser = Some(browser.into());
        self
    }

    fn cookie_args(&self) -> Vec<String> {
        if let Some(path) = &self.cookies {
            vec!["--cookies".into(), path.to_string_lossy().into_owned()]
        } else if let Some(browser) = &self.cookies_from_browser {
            vec!["--cookies-from-browser".into(), browser.clone()]
        } else {
            Vec::new()
        }
    }

    fn run(&self, args: &[String], timeout: Duration) -> Result<CommandOutput, YouTubeError> {
        let mut args_with_cookies = self.cookie_args();
        args_with_cookies.extend_from_slice(args);
        let output = self.runner.run(&self.binary, &args_with_cookies, timeout)?;
        if output.success {
            Ok(output)
        } else {
            Err(classify_failure(&output.stderr))
        }
    }
}

fn classify_failure(stderr: &str) -> YouTubeError {
    let lower = stderr.to_lowercase();
    if lower.contains("unable to download webpage")
        || lower.contains("network")
        || lower.contains("timeout")
        || lower.contains("timed out")
        || lower.contains("connection")
    {
        YouTubeError::Network(stderr.trim().to_owned())
    } else if lower.contains("video unavailable")
        || lower.contains("not available")
        || lower.contains("private video")
    {
        YouTubeError::Unavailable(stderr.trim().to_owned())
    } else {
        YouTubeError::Process(stderr.trim().to_owned())
    }
}

impl<R: CommandRunner> YouTubeGateway for YtDlpGateway<R> {
    fn search(&self, query: &str, limit: usize) -> Result<Vec<Track>, YouTubeError> {
        let limit = limit.clamp(1, 50);
        let output = self.run(
            &[
                "--flat-playlist".into(),
                "--dump-single-json".into(),
                "--no-warnings".into(),
                "--no-progress".into(),
                "--socket-timeout".into(),
                "15".into(),
                "--playlist-end".into(),
                limit.to_string(),
                format!("ytsearch{limit}:{query}"),
            ],
            SEARCH_TIMEOUT,
        )?;
        parse_search_json(&output.stdout)
    }

    fn resolve_stream(&self, video_id: &VideoId) -> Result<StreamUrl, YouTubeError> {
        let output = self.run(
            &[
                "-g".into(),
                "-f".into(),
                "bestaudio[ext=m4a]/bestaudio".into(),
                "--no-playlist".into(),
                "--no-warnings".into(),
                "--no-progress".into(),
                "--socket-timeout".into(),
                "15".into(),
                watch_url(video_id),
            ],
            RESOLVE_TIMEOUT,
        )?;
        let url = output
            .stdout
            .lines()
            .map(str::trim)
            .find(|line| line.starts_with("http"))
            .ok_or_else(|| YouTubeError::InvalidOutput("nenhuma URL de áudio".into()))?;
        let Some(mime) = mime_from_url(url) else {
            return Err(YouTubeError::UnsupportedFormat(
                "URL sem mime; não é possível garantir um formato decodificável".into(),
            ));
        };
        if mime.starts_with("audio/webm") {
            return Err(YouTubeError::UnsupportedFormat(format!(
                "Opus/WebM ({mime})"
            )));
        }
        Ok(StreamUrl {
            url: url.to_owned(),
            mime: Some(mime),
        })
    }

    fn download_audio(
        &self,
        video_id: &VideoId,
        cache_dir: &Path,
    ) -> Result<PathBuf, YouTubeError> {
        if let Some(cached) = cached_audio(cache_dir, video_id) {
            return ensure_supported(cached);
        }
        let template = cache_dir.join("%(id)s.%(ext)s");
        let output = match self.run(
            &[
                "-f".into(),
                "bestaudio[ext=m4a]/bestaudio".into(),
                "--no-playlist".into(),
                "--no-warnings".into(),
                "--no-progress".into(),
                "--socket-timeout".into(),
                "15".into(),
                "-o".into(),
                template.to_string_lossy().into_owned(),
                "--print".into(),
                "after_move:filepath".into(),
                watch_url(video_id),
            ],
            DOWNLOAD_TIMEOUT,
        ) {
            Ok(output) => output,
            Err(err) => {
                cleanup_partial(cache_dir, video_id);
                return Err(err);
            }
        };
        let path = output
            .stdout
            .lines()
            .map(str::trim)
            .rfind(|line| !line.is_empty())
            .map(PathBuf::from)
            .ok_or_else(|| YouTubeError::InvalidOutput("yt-dlp não informou o arquivo".into()))?;
        if !path.is_file() {
            return Err(YouTubeError::InvalidOutput(format!(
                "arquivo esperado não existe: {}",
                path.display()
            )));
        }
        ensure_supported(path)
    }
}

/// The current decoder stack handles MP4/AAC, MP3, FLAC, Vorbis and WAV, but
/// not Opus. Fail early with an actionable message instead of handing an
/// undecodable file to the player.
fn ensure_supported(path: PathBuf) -> Result<PathBuf, YouTubeError> {
    let extension = path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if extension == "webm" || extension == "opus" {
        return Err(YouTubeError::UnsupportedFormat(format!(
            "Opus/WebM ({})",
            path.display()
        )));
    }
    Ok(path)
}

/// Removes incomplete downloads left by a killed `yt-dlp`.
fn cleanup_partial(cache_dir: &Path, video_id: &VideoId) {
    let Ok(entries) = std::fs::read_dir(cache_dir) else {
        return;
    };
    let prefix = format!("{video_id}.");
    for entry in entries.flatten() {
        let path = entry.path();
        // yt-dlp writes "id.ext.part": the stem is "id.ext", so match the full
        // file name instead of the stem.
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_default();
        let is_partial = path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("part"));
        if name.starts_with(&prefix) && is_partial {
            let _ = std::fs::remove_file(path);
        }
    }
}

/// Returns an already downloaded file for `video_id`, whatever its extension.
///
/// `yt-dlp` names cached files `%(id)s.%(ext)s`, so the id is matched against
/// the file stem. Incomplete `.part` files are ignored.
fn cached_audio(cache_dir: &Path, video_id: &VideoId) -> Option<PathBuf> {
    let mut cached: Vec<PathBuf> = std::fs::read_dir(cache_dir)
        .ok()?
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_file())
        .filter(|path| path.file_stem().and_then(|stem| stem.to_str()) == Some(video_id.as_str()))
        .filter(|path| {
            let extension = path
                .extension()
                .and_then(|ext| ext.to_str())
                .unwrap_or_default()
                .to_ascii_lowercase();
            matches!(
                extension.as_str(),
                "m4a" | "mp3" | "flac" | "ogg" | "wav" | "opus" | "webm"
            )
        })
        // A zero-byte file is a crashed download, never playable audio.
        .filter(|path| path.metadata().is_ok_and(|meta| meta.len() > 0))
        .collect();
    cached.sort();
    cached.into_iter().next()
}

/// Extracts the `mime=` query parameter of a googlevideo URL, if present.
fn mime_from_url(url: &str) -> Option<String> {
    let (_, query) = url.split_once('?')?;
    query.split('&').find_map(|pair| {
        let value = pair.strip_prefix("mime=")?;
        Some(
            value
                .replace("%2F", "/")
                .replace("%2f", "/")
                .to_ascii_lowercase(),
        )
    })
}

fn watch_url(video_id: &VideoId) -> String {
    format!("https://www.youtube.com/watch?v={video_id}")
}

/// Resolves the extractor binary without invoking a shell.
///
/// # Errors
/// Returns [`YouTubeError::ToolNotFound`] when nothing is found.
pub fn locate_ytdlp() -> Result<PathBuf, YouTubeError> {
    if let Some(explicit) = env::var_os("RUSTSOUND_YTDLP") {
        let path = PathBuf::from(explicit);
        if path.is_file() {
            return Ok(path);
        }
        // A relative path set by the user should also work when the process
        // runs from another working directory (tests, shortcuts, CI).
        if path.is_relative()
            && let Ok(current) = env::current_exe()
            && let Some(dir) = current.parent()
        {
            let candidate = dir.join(&path);
            if candidate.is_file() {
                return Ok(candidate);
            }
        }
    }

    let exe_name = if cfg!(windows) {
        "yt-dlp.exe"
    } else {
        "yt-dlp"
    };
    if let Ok(current) = env::current_exe()
        && let Some(dir) = current.parent()
    {
        for candidate in [dir.join(exe_name), dir.join("bin").join(exe_name)] {
            if candidate.is_file() {
                return Ok(candidate);
            }
        }
    }

    if let Some(paths) = env::var_os("PATH") {
        for dir in env::split_paths(&paths) {
            let candidate = dir.join(exe_name);
            if candidate.is_file() {
                return Ok(candidate);
            }
        }
    }

    Err(YouTubeError::ToolNotFound)
}

/// Parses the JSON emitted by `yt-dlp --flat-playlist --dump-single-json`.
///
/// Entries without a valid id are skipped: a malformed item must not abort the
/// whole result list.
///
/// # Errors
/// Returns [`YouTubeError::InvalidOutput`] if the payload is not a JSON object.
pub fn parse_search_json(json: &str) -> Result<Vec<Track>, YouTubeError> {
    let root: Value = serde_json::from_str(json)
        .map_err(|err| YouTubeError::InvalidOutput(format!("JSON inválido: {err}")))?;
    let entries = root
        .get("entries")
        .and_then(Value::as_array)
        .ok_or_else(|| YouTubeError::InvalidOutput("campo 'entries' ausente".into()))?;

    let mut tracks = Vec::with_capacity(entries.len());
    for entry in entries {
        let Some(id) = entry.get("id").and_then(Value::as_str) else {
            continue;
        };
        let Ok(video_id) = VideoId::parse(id) else {
            continue;
        };
        let title = entry
            .get("title")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .unwrap_or("Sem título")
            .to_owned();
        let artist = entry
            .get("artist")
            .or_else(|| entry.get("uploader"))
            .or_else(|| entry.get("channel"))
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .unwrap_or("Artista desconhecido")
            .to_owned();
        let album = entry
            .get("album")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned);
        let duration_secs = entry
            .get("duration")
            .and_then(Value::as_f64)
            .filter(|d| d.is_finite() && *d >= 0.0)
            .and_then(|d| std::time::Duration::try_from_secs_f64(d).ok())
            .map(|d| d.as_secs());
        let thumbnail_url = entry
            .get("thumbnails")
            .and_then(Value::as_array)
            .and_then(|list| list.last())
            .and_then(|t| t.get("url"))
            .and_then(Value::as_str)
            .map(ToOwned::to_owned)
            .or_else(|| Some(format!("https://i.ytimg.com/vi/{video_id}/mqdefault.jpg")));

        tracks.push(Track {
            video_id,
            title,
            artist,
            album,
            duration_secs,
            thumbnail_url,
        });
    }
    Ok(tracks)
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;

    #[derive(Default)]
    struct FakeRunner {
        calls: Mutex<Vec<Vec<String>>>,
        output: CommandOutput,
    }

    impl CommandRunner for std::sync::Arc<FakeRunner> {
        fn run(
            &self,
            _program: &Path,
            args: &[String],
            _timeout: Duration,
        ) -> Result<CommandOutput, YouTubeError> {
            self.calls.lock().unwrap().push(args.to_vec());
            Ok(self.output.clone())
        }
    }

    fn gateway(output: CommandOutput) -> YtDlpGateway<std::sync::Arc<FakeRunner>> {
        let runner = std::sync::Arc::new(FakeRunner {
            output,
            ..FakeRunner::default()
        });
        YtDlpGateway::new("/fake/yt-dlp", runner)
    }

    #[test]
    fn parses_search_results_and_skips_invalid_entries() {
        let json = r#"{
            "entries": [
                {"id":"dQw4w9WgXcQ","title":"Song","uploader":"Artist","duration":213.7,
                 "thumbnails":[{"url":"https://img/1.jpg"},{"url":"https://img/2.jpg"}]},
                {"id":"short","title":"Bad"},
                {"id":"aaaaaaaaaaa","title":"","duration":-1}
            ]
        }"#;
        let tracks = parse_search_json(json).unwrap();
        assert_eq!(tracks.len(), 2);
        assert_eq!(tracks[0].video_id.as_str(), "dQw4w9WgXcQ");
        assert_eq!(tracks[0].artist, "Artist");
        assert_eq!(tracks[0].duration_secs, Some(213));
        assert_eq!(
            tracks[0].thumbnail_url.as_deref(),
            Some("https://img/2.jpg")
        );
        assert_eq!(tracks[1].title, "Sem título");
        assert_eq!(tracks[1].artist, "Artista desconhecido");
        assert_eq!(tracks[1].duration_secs, None);
    }

    #[test]
    fn rejects_payload_without_entries() {
        assert!(matches!(
            parse_search_json("{}"),
            Err(YouTubeError::InvalidOutput(_))
        ));
        assert!(matches!(
            parse_search_json("not json"),
            Err(YouTubeError::InvalidOutput(_))
        ));
    }

    #[test]
    fn search_passes_the_query_as_one_argument() {
        let output = CommandOutput {
            success: true,
            stdout: r#"{"entries":[]}"#.into(),
            stderr: String::new(),
        };
        let gw = gateway(output);
        gw.search("lo-fi; rm -rf /", 5).unwrap();
        let calls = gw.runner.calls.lock().unwrap();
        assert!(calls[0].contains(&"ytsearch5:lo-fi; rm -rf /".to_string()));
        assert!(!calls[0].iter().any(|a| a == "sh" || a == "-c"));
    }

    #[test]
    fn download_returns_the_reported_file() {
        let cache = tempfile::tempdir().unwrap();
        let out = tempfile::tempdir().unwrap();
        let file = out.path().join("dQw4w9WgXcQ.m4a");
        std::fs::write(&file, b"fake").unwrap();
        let output = CommandOutput {
            success: true,
            stdout: format!("\n{}\n", file.display()),
            stderr: String::new(),
        };
        let gw = gateway(output);
        let id = VideoId::parse("dQw4w9WgXcQ").unwrap();
        assert_eq!(gw.download_audio(&id, cache.path()).unwrap(), file);
    }

    #[test]
    fn download_reuses_cached_file_without_invoking_ytdlp() {
        let dir = tempfile::tempdir().unwrap();
        let cached = dir.path().join("dQw4w9WgXcQ.m4a");
        std::fs::write(&cached, b"cached audio").unwrap();
        let gw = gateway(CommandOutput::default());
        let id = VideoId::parse("dQw4w9WgXcQ").unwrap();

        assert_eq!(gw.download_audio(&id, dir.path()).unwrap(), cached);
        assert!(gw.runner.calls.lock().unwrap().is_empty());
    }

    #[test]
    fn download_ignores_cache_of_another_video() {
        let cache = tempfile::tempdir().unwrap();
        std::fs::write(cache.path().join("aaaaaaaaaaa.m4a"), b"other").unwrap();
        let out = tempfile::tempdir().unwrap();
        let file = out.path().join("dQw4w9WgXcQ.m4a");
        std::fs::write(&file, b"fake").unwrap();
        let output = CommandOutput {
            success: true,
            stdout: format!("{}\n", file.display()),
            stderr: String::new(),
        };
        let gw = gateway(output);
        let id = VideoId::parse("dQw4w9WgXcQ").unwrap();

        assert_eq!(gw.download_audio(&id, cache.path()).unwrap(), file);
        assert_eq!(gw.runner.calls.lock().unwrap().len(), 1);
    }

    #[test]
    fn download_passes_hardening_flags() {
        let cache = tempfile::tempdir().unwrap();
        let out = tempfile::tempdir().unwrap();
        let file = out.path().join("dQw4w9WgXcQ.m4a");
        std::fs::write(&file, b"fake").unwrap();
        let output = CommandOutput {
            success: true,
            stdout: format!("{}\n", file.display()),
            stderr: String::new(),
        };
        let gw = gateway(output);
        let id = VideoId::parse("dQw4w9WgXcQ").unwrap();
        gw.download_audio(&id, cache.path()).unwrap();

        let calls = gw.runner.calls.lock().unwrap();
        let args = &calls[0];
        for flag in ["--socket-timeout", "--no-progress", "--no-playlist"] {
            assert!(args.iter().any(|arg| arg == flag), "faltou {flag}");
        }
        assert!(args.iter().any(|arg| arg == "15"));
    }

    #[test]
    fn resolve_rejects_opus_webm_streams() {
        let output = CommandOutput {
            success: true,
            stdout: "https://rr2.googlevideo.com/videoplayback?itag=251&mime=audio%2Fwebm&x=1\n"
                .into(),
            stderr: String::new(),
        };
        let gw = gateway(output);
        let id = VideoId::parse("dQw4w9WgXcQ").unwrap();
        assert!(matches!(
            gw.resolve_stream(&id),
            Err(YouTubeError::UnsupportedFormat(_))
        ));
    }

    #[test]
    fn resolve_rejects_urls_without_mime() {
        let output = CommandOutput {
            success: true,
            stdout: "https://rr2.googlevideo.com/videoplayback?itag=140\n".into(),
            stderr: String::new(),
        };
        let gw = gateway(output);
        let id = VideoId::parse("dQw4w9WgXcQ").unwrap();
        assert!(matches!(
            gw.resolve_stream(&id),
            Err(YouTubeError::UnsupportedFormat(_))
        ));
    }

    #[test]
    fn resolve_accepts_mp4_aac_streams() {
        let output = CommandOutput {
            success: true,
            stdout: "https://rr2.googlevideo.com/videoplayback?itag=140&mime=audio%2Fmp4&x=1\n"
                .into(),
            stderr: String::new(),
        };
        let gw = gateway(output);
        let id = VideoId::parse("dQw4w9WgXcQ").unwrap();
        let stream = gw.resolve_stream(&id).unwrap();
        assert_eq!(stream.mime.as_deref(), Some("audio/mp4"));
    }

    #[test]
    fn timeout_is_classified_as_network() {
        let output = CommandOutput {
            success: false,
            stdout: String::new(),
            stderr: "ERROR: socket timeout while reading from YouTube".into(),
        };
        let gw = gateway(output);
        let id = VideoId::parse("dQw4w9WgXcQ").unwrap();
        assert!(matches!(
            gw.resolve_stream(&id),
            Err(YouTubeError::Network(_))
        ));
    }

    #[test]
    fn cookies_are_forwarded_to_ytdlp() {
        let output = CommandOutput {
            success: true,
            stdout: r#"{"entries":[]}"#.into(),
            stderr: String::new(),
        };
        let gw = gateway(output).with_cookies("/tmp/cookies.txt");
        gw.search("x", 1).unwrap();
        let calls = gw.runner.calls.lock().unwrap();
        assert!(
            calls[0]
                .windows(2)
                .any(|pair| pair == ["--cookies", "/tmp/cookies.txt"])
        );
    }

    #[test]
    fn opus_only_download_is_rejected_with_a_clear_error() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("dQw4w9WgXcQ.webm");
        std::fs::write(&file, b"fake").unwrap();
        let output = CommandOutput {
            success: true,
            stdout: format!("{}\n", file.display()),
            stderr: String::new(),
        };
        let gw = gateway(output);
        let id = VideoId::parse("dQw4w9WgXcQ").unwrap();
        assert!(matches!(
            gw.download_audio(&id, dir.path()),
            Err(YouTubeError::UnsupportedFormat(_))
        ));
    }

    #[test]
    fn failed_run_is_classified() {
        let output = CommandOutput {
            success: false,
            stdout: String::new(),
            stderr: "ERROR: Video unavailable".into(),
        };
        let gw = gateway(output);
        let id = VideoId::parse("dQw4w9WgXcQ").unwrap();
        assert!(matches!(
            gw.resolve_stream(&id),
            Err(YouTubeError::Unavailable(_))
        ));
    }
}
