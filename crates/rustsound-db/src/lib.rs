//! Local persistence for RustSound.
//!
//! SQLite is the source of truth for the music library, playlists, history and
//! session state. The connection is owned by exactly one thread in the running
//! application; this crate only exposes the synchronous operations.

use std::path::Path;

use rusqlite::{Connection, OptionalExtension, params};
use rustsound_core::{PlaylistSummary, Track, VideoId};
use thiserror::Error;

const MIGRATION_0001: &str = include_str!("../migrations/0001_init.sql");
const MIGRATION_0002: &str = include_str!("../migrations/0002_session.sql");
const SCHEMA_VERSION: i64 = 2;

#[derive(Debug, Error)]
pub enum DbError {
    #[error("erro de banco: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("versão de esquema desconhecida: {0} (esperado até {1})")]
    UnsupportedSchema(i64, i64),
    #[error("vídeo inválido: {0}")]
    InvalidVideo(String),
}

/// Playback state persisted between runs.
#[derive(Debug, Clone, PartialEq)]
pub struct SessionState {
    /// Video ids of the queue, in order.
    pub queue: Vec<VideoId>,
    /// The track the cursor pointed at, if any.
    pub current: Option<VideoId>,
    pub volume: f32,
}

/// A single SQLite connection with the RustSound schema.
pub struct Database {
    conn: Connection,
}

impl Database {
    /// Opens (or creates) the database and applies migrations.
    ///
    /// # Errors
    /// Fails on I/O errors or when the schema is newer than this binary.
    pub fn open(path: &Path) -> Result<Self, DbError> {
        let conn = Connection::open(path)?;
        Self::from_connection(conn)
    }

    /// In-memory database, used by tests.
    ///
    /// # Errors
    /// Fails if SQLite cannot initialise the schema.
    pub fn open_in_memory() -> Result<Self, DbError> {
        Self::from_connection(Connection::open_in_memory()?)
    }

    fn from_connection(conn: Connection) -> Result<Self, DbError> {
        // busy_timeout first: switching to WAL can need a lock.
        conn.pragma_update(None, "busy_timeout", 5_000)?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        conn.pragma_update(None, "trusted_schema", "OFF")?;
        let mut db = Self { conn };
        db.migrate()?;
        Ok(db)
    }

    fn migrate(&mut self) -> Result<(), DbError> {
        // IMMEDIATE takes the write lock before the version is read, so two
        // processes starting at once cannot both decide to run migration 1.
        let tx = self
            .conn
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let version: i64 = tx.pragma_query_value(None, "user_version", |row| row.get(0))?;
        if version > SCHEMA_VERSION {
            return Err(DbError::UnsupportedSchema(version, SCHEMA_VERSION));
        }
        if version < SCHEMA_VERSION {
            if version < 1 {
                tx.execute_batch(MIGRATION_0001)?;
            }
            if version < 2 {
                tx.execute_batch(MIGRATION_0002)?;
            }
            tx.pragma_update(None, "user_version", SCHEMA_VERSION)?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Inserts or updates a track, returning its row id.
    ///
    /// # Errors
    /// Fails on SQL errors (for example a malformed FTS index).
    pub fn upsert_track(&mut self, track: &Track) -> Result<i64, DbError> {
        let id = self.conn.query_row(
            "INSERT INTO tracks (video_id, title, artist, album, duration_secs, thumbnail_url)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(video_id) DO UPDATE SET
                title = excluded.title,
                artist = excluded.artist,
                album = excluded.album,
                duration_secs = excluded.duration_secs,
                thumbnail_url = excluded.thumbnail_url
             RETURNING id",
            params![
                track.video_id.as_str(),
                &track.title,
                &track.artist,
                track.album.as_deref(),
                track.duration_secs.and_then(|d| i64::try_from(d).ok()),
                track.thumbnail_url.as_deref(),
            ],
            |row| row.get(0),
        )?;
        Ok(id)
    }

    /// Full-text search over title, artist and album.
    ///
    /// # Errors
    /// Fails on SQL errors.
    pub fn search(&self, query: &str, limit: usize) -> Result<Vec<Track>, DbError> {
        let Some(match_expr) = fts_query(query) else {
            return Ok(Vec::new());
        };
        let mut stmt = self.conn.prepare(
            "SELECT t.video_id, t.title, t.artist, t.album, t.duration_secs, t.thumbnail_url
             FROM tracks_fts f JOIN tracks t ON t.id = f.rowid
             WHERE tracks_fts MATCH ?1
             ORDER BY rank
             LIMIT ?2",
        )?;
        let limit = i64::try_from(limit).unwrap_or(i64::MAX);
        let rows = stmt.query_map(params![match_expr, limit], row_to_track)?;
        collect_tracks(rows)
    }

    /// Records a playback in the history table.
    ///
    /// # Errors
    /// Fails when the track is not in the library.
    pub fn record_play(&mut self, video_id: &VideoId) -> Result<(), DbError> {
        let track_id: i64 = self
            .conn
            .query_row(
                "SELECT id FROM tracks WHERE video_id = ?1",
                params![video_id.as_str()],
                |row| row.get(0),
            )
            .optional()?
            .ok_or_else(|| DbError::InvalidVideo(video_id.to_string()))?;
        self.conn.execute(
            "INSERT INTO history (track_id) VALUES (?1)",
            params![track_id],
        )?;
        Ok(())
    }

    /// Creates a playlist and returns its id.
    ///
    /// # Errors
    /// Fails on duplicate names or SQL errors.
    pub fn create_playlist(&mut self, name: &str) -> Result<i64, DbError> {
        self.conn
            .execute("INSERT INTO playlists (name) VALUES (?1)", params![name])?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Appends a track to the end of a playlist.
    ///
    /// # Errors
    /// Fails on SQL errors or duplicate track in the same playlist.
    pub fn add_to_playlist(&mut self, playlist_id: i64, video_id: &VideoId) -> Result<(), DbError> {
        let track_id: i64 = self
            .conn
            .query_row(
                "SELECT id FROM tracks WHERE video_id = ?1",
                params![video_id.as_str()],
                |row| row.get(0),
            )
            .optional()?
            .ok_or_else(|| DbError::InvalidVideo(video_id.to_string()))?;
        let position: i64 = self.conn.query_row(
            "SELECT COALESCE(MAX(position) + 1, 0) FROM playlist_items WHERE playlist_id = ?1",
            params![playlist_id],
            |row| row.get(0),
        )?;
        self.conn.execute(
            "INSERT INTO playlist_items (playlist_id, track_id, position) VALUES (?1, ?2, ?3)",
            params![playlist_id, track_id, position],
        )?;
        Ok(())
    }

    /// Tracks of a playlist in stored order.
    ///
    /// # Errors
    /// Fails on SQL errors.
    pub fn playlist_tracks(&self, playlist_id: i64) -> Result<Vec<Track>, DbError> {
        let mut stmt = self.conn.prepare(
            "SELECT t.video_id, t.title, t.artist, t.album, t.duration_secs, t.thumbnail_url
             FROM playlist_items pi JOIN tracks t ON t.id = pi.track_id
             WHERE pi.playlist_id = ?1
             ORDER BY pi.position",
        )?;
        let rows = stmt.query_map(params![playlist_id], row_to_track)?;
        collect_tracks(rows)
    }

    /// Number of tracks in the library.
    ///
    /// # Errors
    /// Fails on SQL errors.
    pub fn track_count(&self) -> Result<i64, DbError> {
        Ok(self
            .conn
            .query_row("SELECT COUNT(*) FROM tracks", [], |row| row.get(0))?)
    }

    /// A library track by video id, when it exists.
    ///
    /// # Errors
    /// Fails on SQL errors.
    pub fn track(&self, video_id: &VideoId) -> Result<Option<Track>, DbError> {
        self.conn
            .query_row(
                "SELECT video_id, title, artist, album, duration_secs, thumbnail_url
                 FROM tracks WHERE video_id = ?1",
                params![video_id.as_str()],
                row_to_track,
            )
            .optional()
            .map_err(Into::into)
    }

    /// Playlists with their track counts, ordered by name.
    ///
    /// # Errors
    /// Fails on SQL errors.
    pub fn playlists(&self) -> Result<Vec<PlaylistSummary>, DbError> {
        let mut stmt = self.conn.prepare(
            "SELECT p.id, p.name, COUNT(pi.track_id)
             FROM playlists p LEFT JOIN playlist_items pi ON pi.playlist_id = p.id
             GROUP BY p.id, p.name
             ORDER BY p.name",
        )?;
        let rows = stmt.query_map([], |row| {
            let count: i64 = row.get(2)?;
            Ok(PlaylistSummary {
                id: row.get(0)?,
                name: row.get(1)?,
                track_count: usize::try_from(count).unwrap_or(0),
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    /// Replaces the stored session with `session`.
    ///
    /// # Errors
    /// Fails on SQL errors.
    pub fn save_session(&mut self, session: &SessionState) -> Result<(), DbError> {
        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT INTO session (id, volume, current_video_id) VALUES (1, ?1, ?2)
             ON CONFLICT(id) DO UPDATE SET
                volume = excluded.volume,
                current_video_id = excluded.current_video_id,
                updated_at = unixepoch()",
            params![
                f64::from(session.volume),
                session.current.as_ref().map(VideoId::as_str)
            ],
        )?;
        tx.execute("DELETE FROM session_queue", [])?;
        {
            let mut insert =
                tx.prepare("INSERT INTO session_queue (position, video_id) VALUES (?1, ?2)")?;
            for (position, video_id) in session.queue.iter().enumerate() {
                let position = i64::try_from(position).unwrap_or(i64::MAX);
                insert.execute(params![position, video_id.as_str()])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// The stored session, if one was saved.
    ///
    /// # Errors
    /// Fails on SQL errors or when stored video ids are no longer valid.
    pub fn load_session(&self) -> Result<Option<SessionState>, DbError> {
        let row = self
            .conn
            .query_row(
                "SELECT volume, current_video_id FROM session WHERE id = 1",
                [],
                |row| Ok((row.get::<_, f64>(0)?, row.get::<_, Option<String>>(1)?)),
            )
            .optional()?;
        let Some((volume, current)) = row else {
            return Ok(None);
        };
        let mut stmt = self
            .conn
            .prepare("SELECT video_id FROM session_queue ORDER BY position")?;
        let stored = stmt.query_map([], |row| row.get::<_, String>(0))?;
        let mut queue = Vec::new();
        for video_id in stored {
            // One stale id must not make the whole session unrecoverable.
            if let Ok(video_id) = parse_video_id(&video_id?) {
                queue.push(video_id);
            }
        }
        Ok(Some(SessionState {
            queue,
            current: current.and_then(|video_id| parse_video_id(&video_id).ok()),
            volume: volume_to_f32(volume),
        }))
    }
}

fn parse_video_id(value: &str) -> Result<VideoId, DbError> {
    VideoId::parse(value).map_err(|_| DbError::InvalidVideo(value.to_owned()))
}

// SQLite stores REAL as f64; the UI volume is a small f32.
#[allow(clippy::cast_possible_truncation)]
fn volume_to_f32(value: f64) -> f32 {
    value.clamp(0.0, 1.5) as f32
}

/// Collects tracks, skipping only rows whose stored `video_id` is corrupt.
///
/// Any other SQLite error (I/O, malformed database, broken FTS index) is
/// propagated: silently hiding it would turn corruption into "no results".
fn collect_tracks(
    rows: impl Iterator<Item = rusqlite::Result<Track>>,
) -> Result<Vec<Track>, DbError> {
    let mut tracks = Vec::new();
    for row in rows {
        match row {
            Ok(track) => tracks.push(track),
            Err(rusqlite::Error::FromSqlConversionFailure(..)) => {}
            Err(err) => return Err(err.into()),
        }
    }
    Ok(tracks)
}

fn row_to_track(row: &rusqlite::Row<'_>) -> rusqlite::Result<Track> {
    let video_id: String = row.get(0)?;
    let duration: Option<i64> = row.get(4)?;
    Ok(Track {
        video_id: VideoId::parse(video_id).map_err(|err| {
            rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(err))
        })?,
        title: row.get(1)?,
        artist: row.get(2)?,
        album: row.get(3)?,
        duration_secs: duration.and_then(|d| u64::try_from(d).ok()),
        thumbnail_url: row.get(5)?,
    })
}

/// Builds a safe FTS5 MATCH expression from arbitrary user input.
///
/// Every alphanumeric term is quoted and turned into a prefix query, so input
/// such as `foo" OR bar` can never change the query structure. Returns `None`
/// when there are no usable terms.
#[must_use]
pub fn fts_query(input: &str) -> Option<String> {
    let terms: Vec<String> = input
        .split(|c: char| !c.is_alphanumeric())
        .filter(|term| !term.is_empty())
        .map(|term| format!("\"{term}\"*"))
        .collect();
    if terms.is_empty() {
        None
    } else {
        Some(terms.join(" AND "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track(id: &str, title: &str, artist: &str) -> Track {
        let mut t = Track::new(VideoId::parse(id).unwrap(), title, artist);
        t.album = Some("Álbum".into());
        t.duration_secs = Some(200);
        t
    }

    #[test]
    fn migrations_are_idempotent() {
        let db = Database::open_in_memory().unwrap();
        drop(db);
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("library.db");
        Database::open(&path).unwrap();
        Database::open(&path).unwrap();
    }

    #[test]
    fn upsert_is_idempotent_by_video_id() {
        let mut db = Database::open_in_memory().unwrap();
        let a = db
            .upsert_track(&track("aaaaaaaaaaa", "Song", "Artist"))
            .unwrap();
        let b = db
            .upsert_track(&track("aaaaaaaaaaa", "Song 2", "Artist"))
            .unwrap();
        assert_eq!(a, b);
        assert_eq!(db.track_count().unwrap(), 1);
    }

    #[test]
    fn search_matches_prefix_and_diacritics() {
        let mut db = Database::open_in_memory().unwrap();
        db.upsert_track(&track("aaaaaaaaaaa", "Coração Selvagem", "Banda X"))
            .unwrap();
        db.upsert_track(&track("bbbbbbbbbbb", "Other Song", "Banda Y"))
            .unwrap();
        assert_eq!(db.search("corac", 10).unwrap().len(), 1);
        assert_eq!(db.search("banda", 10).unwrap().len(), 2);
        assert_eq!(db.search("xyz", 10).unwrap().len(), 0);
    }

    #[test]
    fn hostile_fts_input_is_neutralised() {
        assert_eq!(
            fts_query("foo\" OR bar"),
            Some("\"foo\"* AND \"OR\"* AND \"bar\"*".into())
        );
        assert_eq!(fts_query("   "), None);
        assert_eq!(fts_query("!!! ---"), None);
        let db = Database::open_in_memory().unwrap();
        assert!(db.search("foo\" OR bar", 10).is_ok());
    }

    #[test]
    fn playlists_keep_order_and_reject_duplicates() {
        let mut db = Database::open_in_memory().unwrap();
        let a = db.upsert_track(&track("aaaaaaaaaaa", "A", "X")).unwrap();
        let b = db.upsert_track(&track("bbbbbbbbbbb", "B", "X")).unwrap();
        assert!(a < b);
        let playlist = db.create_playlist("Favoritas").unwrap();
        db.add_to_playlist(playlist, &VideoId::parse("bbbbbbbbbbb").unwrap())
            .unwrap();
        db.add_to_playlist(playlist, &VideoId::parse("aaaaaaaaaaa").unwrap())
            .unwrap();
        let tracks = db.playlist_tracks(playlist).unwrap();
        assert_eq!(tracks[0].video_id.as_str(), "bbbbbbbbbbb");
        assert_eq!(tracks[1].video_id.as_str(), "aaaaaaaaaaa");
        assert!(
            db.add_to_playlist(playlist, &VideoId::parse("aaaaaaaaaaa").unwrap())
                .is_err()
        );
    }

    #[test]
    fn history_requires_a_known_track() {
        let mut db = Database::open_in_memory().unwrap();
        let id = VideoId::parse("aaaaaaaaaaa").unwrap();
        assert!(db.record_play(&id).is_err());
        db.upsert_track(&track("aaaaaaaaaaa", "A", "X")).unwrap();
        db.record_play(&id).unwrap();
    }

    fn session(ids: &[&str], current: Option<&str>, volume: f32) -> SessionState {
        SessionState {
            queue: ids.iter().map(|id| VideoId::parse(*id).unwrap()).collect(),
            current: current.map(|id| VideoId::parse(id).unwrap()),
            volume,
        }
    }

    #[test]
    fn session_roundtrips() {
        let mut db = Database::open_in_memory().unwrap();
        assert_eq!(db.load_session().unwrap(), None);

        let saved = session(
            &["aaaaaaaaaaa", "bbbbbbbbbbb", "aaaaaaaaaaa"],
            Some("bbbbbbbbbbb"),
            0.35,
        );
        db.save_session(&saved).unwrap();
        assert_eq!(db.load_session().unwrap(), Some(saved));
    }

    #[test]
    fn session_is_replaced_not_appended() {
        let mut db = Database::open_in_memory().unwrap();
        db.save_session(&session(&["aaaaaaaaaaa", "bbbbbbbbbbb"], None, 0.5))
            .unwrap();
        let newer = session(&["ccccccccccc"], Some("ccccccccccc"), 0.9);
        db.save_session(&newer).unwrap();
        assert_eq!(db.load_session().unwrap(), Some(newer));
    }

    #[test]
    fn empty_session_roundtrips() {
        let mut db = Database::open_in_memory().unwrap();
        let empty = session(&[], None, 0.8);
        db.save_session(&empty).unwrap();
        assert_eq!(db.load_session().unwrap(), Some(empty));
    }

    #[test]
    fn upgrades_a_schema_v1_database() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("library.db");
        {
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch(MIGRATION_0001).unwrap();
            conn.pragma_update(None, "user_version", 1).unwrap();
        }
        let mut db = Database::open(&path).unwrap();
        let saved = session(&["aaaaaaaaaaa"], Some("aaaaaaaaaaa"), 0.5);
        db.save_session(&saved).unwrap();
        assert_eq!(db.load_session().unwrap(), Some(saved));
    }

    #[test]
    fn playlists_report_track_counts() {
        let mut db = Database::open_in_memory().unwrap();
        db.upsert_track(&track("aaaaaaaaaaa", "A", "X")).unwrap();
        db.upsert_track(&track("bbbbbbbbbbb", "B", "X")).unwrap();
        let empty = db.create_playlist("Vazia").unwrap();
        let full = db.create_playlist("Cheia").unwrap();
        db.add_to_playlist(full, &VideoId::parse("aaaaaaaaaaa").unwrap())
            .unwrap();
        db.add_to_playlist(full, &VideoId::parse("bbbbbbbbbbb").unwrap())
            .unwrap();
        let playlists = db.playlists().unwrap();
        assert_eq!(playlists.len(), 2);
        assert_eq!(playlists[0].name, "Cheia");
        assert_eq!(playlists[0].track_count, 2);
        assert_eq!(playlists[1].id, empty);
        assert_eq!(playlists[1].track_count, 0);
        assert_eq!(
            db.track(&VideoId::parse("aaaaaaaaaaa").unwrap())
                .unwrap()
                .unwrap()
                .title,
            "A"
        );
        assert!(
            db.track(&VideoId::parse("ccccccccccc").unwrap())
                .unwrap()
                .is_none()
        );
    }
}
