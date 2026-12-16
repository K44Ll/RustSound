-- Playback session persisted between runs.

CREATE TABLE session (
    id               INTEGER PRIMARY KEY CHECK (id = 1),
    volume           REAL NOT NULL,
    current_video_id TEXT,
    updated_at       INTEGER NOT NULL DEFAULT (unixepoch())
);

-- Queue order is the primary key; the same video may legitimately repeat.
CREATE TABLE session_queue (
    position INTEGER PRIMARY KEY,
    video_id TEXT NOT NULL
);
