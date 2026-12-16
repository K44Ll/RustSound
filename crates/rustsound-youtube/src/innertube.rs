//! Pure-Rust YouTube search through the public InnerTube endpoint.
//!
//! [`InnertubeSearch`] performs discovery only: it POSTs a search query to
//! YouTube's InnerTube API and parses the JSON answer into [`Track`]s, without
//! spawning any external process.
//!
//! Resolving a stream URL and downloading audio still go through the
//! [`YtDlpGateway`](crate::ytdlp::YtDlpGateway) adapter. InnerTube search
//! responses are not a stable playback contract, while `yt-dlp` tracks the
//! changes YouTube makes to extraction; the two adapters are independent on
//! purpose.

use std::{collections::HashSet, fmt, time::Duration};

use rustsound_core::{Track, VideoId};

use crate::gateway::StreamUrl;
use serde_json::Value;
use ureq::Agent;

use crate::gateway::YouTubeError;

/// InnerTube search endpoint (the same one the YouTube web client uses).
pub const SEARCH_ENDPOINT: &str = "https://www.youtube.com/youtubei/v1/search";

/// Player endpoint used to resolve an audio stream URL.
pub const PLAYER_ENDPOINT: &str = "https://www.youtube.com/youtubei/v1/player";

/// Web client version sent in the request context.
pub const CLIENT_VERSION: &str = "2.20250101.00.00";

/// Hard cap on how many tracks a single search may return.
pub const MAX_RESULTS: usize = 50;

const DEFAULT_TIMEOUT: Duration = Duration::from_secs(20);

/// Maximum InnerTube response accepted, to bound memory on hostile input.
const MAX_BODY_BYTES: u64 = 8 * 1024 * 1024;

const USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 \
     (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

/// Blocking InnerTube search client.
///
/// The client owns a [`ureq::Agent`] with an explicit global timeout and a
/// browser user agent. It only searches; use the `yt-dlp` adapter to resolve or
/// download audio.
#[derive(Clone)]
pub struct InnertubeSearch {
    agent: Agent,
}

impl InnertubeSearch {
    /// Builds a client with the default 20 s timeout.
    #[must_use]
    pub fn new() -> Self {
        Self::with_timeout(DEFAULT_TIMEOUT)
    }

    /// Builds a client with an explicit global timeout.
    #[must_use]
    pub fn with_timeout(timeout: Duration) -> Self {
        let agent = Agent::config_builder()
            .timeout_global(Some(timeout))
            .user_agent(USER_AGENT)
            .build()
            .new_agent();
        Self { agent }
    }

    /// Searches YouTube for `query`, returning at most `limit` tracks.
    ///
    /// `limit` is clamped to `1..=`[`MAX_RESULTS`]. Results whose video id is
    /// missing or invalid are skipped.
    ///
    /// # Errors
    ///
    /// Returns [`YouTubeError::Network`] when the request fails (DNS, TLS,
    /// timeout or a non-success HTTP status) and [`YouTubeError::InvalidOutput`]
    /// when the response body is not valid JSON.
    pub fn search(&self, query: &str, limit: usize) -> Result<Vec<Track>, YouTubeError> {
        let query = query.trim();
        if query.is_empty() {
            return Ok(Vec::new());
        }
        let limit = limit.clamp(1, MAX_RESULTS);
        let response = self
            .agent
            .post(SEARCH_ENDPOINT)
            .header("Content-Type", "application/json")
            .header("Accept", "application/json")
            .send(request_body(query))
            .map_err(map_transport_error)?;
        // A hostile or broken endpoint must not be able to exhaust memory.
        let mut body = response.into_body();
        let text = body
            .with_config()
            .limit(MAX_BODY_BYTES)
            .read_to_string()
            .map_err(|err| YouTubeError::Network(err.to_string()))?;
        parse_search_response(&text, limit)
    }

    /// Resolves a direct audio stream URL through the InnerTube player.
    ///
    /// # Errors
    /// Returns [`YouTubeError`] when the video is unplayable, the response is
    /// unusable, or only ciphered URLs (requiring signature deciphering) exist.
    pub fn resolve_audio_stream(&self, video_id: &VideoId) -> Result<StreamUrl, YouTubeError> {
        let body = serde_json::json!({
            "context": { "client": {
                "clientName": "ANDROID",
                "clientVersion": "19.44.38",
                "androidSdkVersion": 34,
                "hl": "pt",
                "gl": "BR"
            }},
            "videoId": video_id.as_str(),
            "contentCheckOk": true,
            "racyCheckOk": true
        });
        let response = self
            .agent
            .post(PLAYER_ENDPOINT)
            .header("Content-Type", "application/json")
            .header("Accept", "application/json")
            .send(body.to_string())
            .map_err(map_transport_error)?;
        let mut response_body = response.into_body();
        let text = response_body
            .with_config()
            .limit(MAX_BODY_BYTES)
            .read_to_string()
            .map_err(|err| YouTubeError::Network(err.to_string()))?;
        parse_player_response(&text)
    }
}

/// Accepts only http(s) URLs whose host belongs to YouTube/Google Video.
///
/// The URL is handed to a native player, so the scheme alone is not enough:
/// an arbitrary host could redirect the media request elsewhere.
fn is_trusted_media_url(url: &str) -> bool {
    let Some((scheme, rest)) = url.split_once("://") else {
        return false;
    };
    if scheme != "https" && scheme != "http" {
        return false;
    }
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let host = authority.rsplit('@').next().unwrap_or(authority);
    let host = host.split(':').next().unwrap_or(host).to_ascii_lowercase();
    host == "googlevideo.com"
        || host.ends_with(".googlevideo.com")
        || host == "youtube.com"
        || host.ends_with(".youtube.com")
}

/// MIME types the current decoder stack can actually play.
///
/// Opus/WebM is deliberately excluded: selecting it by bitrate would hand the
/// player an undecodable stream.
fn is_decodable_audio(mime: &str) -> bool {
    let base = mime.split(';').next().unwrap_or_default().trim();
    matches!(
        base,
        "audio/mp4"
            | "audio/mpeg"
            | "audio/aac"
            | "audio/flac"
            | "audio/ogg"
            | "audio/wav"
            | "audio/x-wav"
    )
}

/// Extracts the best direct audio stream from a player response.
///
/// Formats that only expose \`signatureCipher\` are skipped: deciphering is not
/// implemented, and pretending otherwise would hand the player an unusable URL.
///
/// # Errors
/// Returns [`YouTubeError::Unavailable`] for unplayable videos and
/// [`YouTubeError::InvalidOutput`] when no direct audio format exists.
pub fn parse_player_response(json: &str) -> Result<StreamUrl, YouTubeError> {
    let root: Value = serde_json::from_str(json)
        .map_err(|err| YouTubeError::InvalidOutput(format!("JSON inválido: {err}")))?;
    let status = root
        .pointer("/playabilityStatus/status")
        .and_then(Value::as_str)
        .unwrap_or("OK");
    if status != "OK" {
        let reason = root
            .pointer("/playabilityStatus/reason")
            .and_then(Value::as_str)
            .unwrap_or(status);
        return Err(YouTubeError::Unavailable(reason.to_owned()));
    }
    let formats = root
        .pointer("/streamingData/adaptiveFormats")
        .and_then(Value::as_array)
        .ok_or_else(|| YouTubeError::InvalidOutput("sem adaptiveFormats".into()))?;
    let best = formats
        .iter()
        .filter(|format| {
            format
                .get("mimeType")
                .and_then(Value::as_str)
                .is_some_and(is_decodable_audio)
        })
        .filter(|format| format.get("url").and_then(Value::as_str).is_some())
        .max_by_key(|format| format.get("bitrate").and_then(Value::as_u64).unwrap_or(0))
        .ok_or_else(|| {
            YouTubeError::Unavailable("nenhum stream de áudio direto disponível".into())
        })?;
    let url = best
        .get("url")
        .and_then(Value::as_str)
        .ok_or_else(|| YouTubeError::InvalidOutput("formato sem url".into()))?;
    if !is_trusted_media_url(url) {
        return Err(YouTubeError::InvalidOutput(
            "URL de áudio fora dos hosts/esquemas permitidos".into(),
        ));
    }
    let mime = best
        .get("mimeType")
        .and_then(Value::as_str)
        .unwrap_or("audio/unknown")
        .split(';')
        .next()
        .unwrap_or("audio/unknown")
        .to_owned();
    Ok(StreamUrl {
        url: url.to_owned(),
        mime: Some(mime),
    })
}

impl Default for InnertubeSearch {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Debug for InnertubeSearch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("InnertubeSearch").finish_non_exhaustive()
    }
}

fn map_transport_error(err: ureq::Error) -> YouTubeError {
    match err {
        ureq::Error::StatusCode(code) => YouTubeError::Network(format!("HTTP {code}")),
        other => YouTubeError::Network(other.to_string()),
    }
}

/// Builds the JSON body sent to InnerTube.
fn request_body(query: &str) -> String {
    serde_json::json!({
        "context": {
            "client": {
                "clientName": "WEB",
                "clientVersion": CLIENT_VERSION,
                "hl": "pt",
                "gl": "BR",
            }
        },
        "query": query,
    })
    .to_string()
}

/// Parses an InnerTube search response into tracks.
///
/// Both `videoRenderer` (YouTube) and `musicResponsiveListItemRenderer`
/// (YouTube Music) entries are accepted anywhere in the tree. Entries with a
/// missing or invalid video id are skipped, duplicates are removed keeping the
/// first occurrence, and traversal stops after `limit` tracks.
///
/// # Errors
///
/// Returns [`YouTubeError::InvalidOutput`] when `json` is not valid JSON.
pub fn parse_search_response(json: &str, limit: usize) -> Result<Vec<Track>, YouTubeError> {
    let root: Value = serde_json::from_str(json)
        .map_err(|err| YouTubeError::InvalidOutput(format!("JSON inválido: {err}")))?;
    let limit = limit.clamp(1, MAX_RESULTS);

    let mut tracks = Vec::new();
    let mut seen = HashSet::new();
    let mut stack = vec![&root];
    while let Some(node) = stack.pop() {
        if tracks.len() >= limit {
            break;
        }
        match node {
            Value::Object(map) => {
                let parsed = [
                    map.get("videoRenderer").and_then(parse_video_renderer),
                    map.get("musicResponsiveListItemRenderer")
                        .and_then(parse_music_renderer),
                ];
                for track in parsed.into_iter().flatten() {
                    if seen.insert(track.video_id.clone()) {
                        tracks.push(track);
                        if tracks.len() >= limit {
                            break;
                        }
                    }
                }
                // Push children in reverse so the stack visits them in
                // document order.
                for child in map.values().rev() {
                    stack.push(child);
                }
            }
            Value::Array(items) => {
                for item in items.iter().rev() {
                    stack.push(item);
                }
            }
            _ => {}
        }
    }
    Ok(tracks)
}

fn parse_video_renderer(value: &Value) -> Option<Track> {
    let map = value.as_object()?;
    let video_id = VideoId::parse(map.get("videoId")?.as_str()?).ok()?;
    let title = text_of(map.get("title"))
        .filter(|text| !text.is_empty())
        .unwrap_or_else(|| "Sem título".to_owned());
    let artist = text_of(map.get("ownerText"))
        .or_else(|| text_of(map.get("shortBylineText")))
        .filter(|text| !text.is_empty())
        .unwrap_or_else(|| "Artista desconhecido".to_owned());
    let duration_secs = map
        .get("lengthText")
        .and_then(|value| text_of(Some(value)))
        .and_then(|text| parse_duration(&text));
    let thumbnail_url = map
        .get("thumbnail")
        .and_then(thumbnail_of)
        .or_else(|| Some(default_thumbnail(&video_id)));

    Some(Track {
        video_id,
        title,
        artist,
        album: None,
        duration_secs,
        thumbnail_url,
    })
}

fn parse_music_renderer(value: &Value) -> Option<Track> {
    let map = value.as_object()?;
    let flex = map.get("flexColumns").and_then(Value::as_array);
    let title = flex
        .and_then(|columns| columns.first())
        .and_then(flex_column_text)
        .filter(|text| !text.is_empty())
        .unwrap_or_else(|| "Sem título".to_owned());
    let artist = flex
        .and_then(|columns| columns.get(1))
        .and_then(flex_column_text)
        .filter(|text| !text.is_empty())
        .unwrap_or_else(|| "Artista desconhecido".to_owned());
    let duration_secs = map
        .get("fixedColumns")
        .and_then(Value::as_array)
        .and_then(|columns| columns.first())
        .and_then(fixed_column_text)
        .and_then(|text| parse_duration(&text));

    let raw_id = map
        .get("playlistItemData")
        .and_then(|data| data.get("videoId"))
        .and_then(Value::as_str)
        .or_else(|| {
            flex.and_then(|columns| columns.first())
                .and_then(watch_video_id)
        })?;
    let video_id = VideoId::parse(raw_id).ok()?;

    let thumbnail_url = map
        .get("thumbnail")
        .and_then(|thumbnail| thumbnail.get("musicThumbnailRenderer"))
        .and_then(|renderer| renderer.get("thumbnail"))
        .and_then(thumbnail_of)
        .or_else(|| Some(default_thumbnail(&video_id)));

    Some(Track {
        video_id,
        title,
        artist,
        album: None,
        duration_secs,
        thumbnail_url,
    })
}

fn flex_column_text(column: &Value) -> Option<String> {
    text_of(
        column
            .get("musicResponsiveListItemFlexColumnRenderer")?
            .get("text"),
    )
}

fn fixed_column_text(column: &Value) -> Option<String> {
    text_of(
        column
            .get("musicResponsiveListItemFixedColumnRenderer")?
            .get("text"),
    )
}

fn watch_video_id(column: &Value) -> Option<&str> {
    let runs = column
        .get("musicResponsiveListItemFlexColumnRenderer")?
        .get("text")?
        .get("runs")?
        .as_array()?;
    runs.iter().find_map(|run| {
        run.get("navigationEndpoint")?
            .get("watchEndpoint")?
            .get("videoId")?
            .as_str()
    })
}

/// Extracts the first non-empty text from `{ simpleText }` or `{ runs: [...] }`.
fn text_of(value: Option<&Value>) -> Option<String> {
    let value = value?;
    if let Some(text) = value.get("simpleText").and_then(Value::as_str) {
        return Some(text.to_owned());
    }
    let runs = value.get("runs")?.as_array()?;
    // Highlighted search results split the title into several runs; joining
    // them avoids truncating "Artist - Song" to its first fragment.
    let text: String = runs
        .iter()
        .filter_map(|run| run.get("text").and_then(Value::as_str))
        .collect();
    (!text.is_empty()).then_some(text)
}

fn thumbnail_of(value: &Value) -> Option<String> {
    value
        .get("thumbnails")?
        .as_array()?
        .iter()
        .rev()
        .find_map(|thumbnail| {
            thumbnail
                .get("url")
                .and_then(Value::as_str)
                .filter(|url| url.starts_with("https://") || url.starts_with("http://"))
        })
        .map(ToOwned::to_owned)
}

fn default_thumbnail(video_id: &VideoId) -> String {
    format!("https://i.ytimg.com/vi/{video_id}/mqdefault.jpg")
}

/// Parses a YouTube duration label (`m:ss` or `h:mm:ss`) into seconds.
///
/// Returns `None` for anything that is not a sequence of colon-separated
/// digits, and never panics on overflow (each step is checked).
#[must_use]
pub fn parse_duration(text: &str) -> Option<u64> {
    let mut total: u64 = 0;
    let mut parts = 0_usize;
    for part in text.trim().split(':') {
        let part = part.trim();
        if part.is_empty() || !part.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        let value: u64 = part.parse().ok()?;
        total = total.checked_mul(60)?.checked_add(value)?;
        parts += 1;
    }
    (parts > 0).then_some(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_body_carries_context_and_query() {
        let body: Value = serde_json::from_str(&request_body("daft punk")).unwrap();
        assert_eq!(body["query"], "daft punk");
        assert_eq!(body["context"]["client"]["clientName"], "WEB");
        assert_eq!(body["context"]["client"]["clientVersion"], CLIENT_VERSION);
        assert_eq!(body["context"]["client"]["hl"], "pt");
        assert_eq!(body["context"]["client"]["gl"], "BR");
    }

    #[test]
    fn duration_accepts_minutes_and_hours() {
        assert_eq!(parse_duration("3:45"), Some(225));
        assert_eq!(parse_duration("1:02:03"), Some(3723));
        assert_eq!(parse_duration(" 0:07 "), Some(7));
    }

    #[test]
    fn duration_rejects_garbage_and_overflow() {
        assert_eq!(parse_duration(""), None);
        assert_eq!(parse_duration("Live"), None);
        assert_eq!(parse_duration("1:2a"), None);
        assert_eq!(parse_duration("::"), None);
        assert_eq!(
            parse_duration("18446744073709551615:0"),
            None,
            "overflow must not panic"
        );
    }
}
