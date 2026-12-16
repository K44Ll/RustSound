//! Offline tests for the InnerTube response parser.
//!
//! The fixture is a trimmed search response: no test performs network I/O.

use rustsound_youtube::{YouTubeError, innertube::MAX_RESULTS, parse_search_response};

const FIXTURE: &str = include_str!("fixtures/innertube_search.json");

#[test]
fn parses_video_and_music_renderers_in_document_order() {
    let tracks = parse_search_response(FIXTURE, MAX_RESULTS).unwrap();
    let ids: Vec<&str> = tracks.iter().map(|t| t.video_id.as_str()).collect();
    assert_eq!(
        ids,
        ["dQw4w9WgXcQ", "9bZkp7q19f0", "aaaaaaaaaaa", "musicVid001"]
    );
}

#[test]
fn extracts_title_artist_duration_and_thumbnail() {
    let tracks = parse_search_response(FIXTURE, MAX_RESULTS).unwrap();
    let first = &tracks[0];
    assert_eq!(first.title, "Never Gonna Give You Up");
    assert_eq!(first.artist, "Rick Astley");
    assert_eq!(first.duration_secs, Some(3 * 60 + 33));
    assert_eq!(
        first.thumbnail_url.as_deref(),
        Some("https://i.ytimg.com/vi/dQw4w9WgXcQ/hqdefault.jpg")
    );
    assert_eq!(first.album, None);
}

#[test]
fn removes_duplicates_keeping_the_first() {
    let tracks = parse_search_response(FIXTURE, MAX_RESULTS).unwrap();
    let repeated = tracks
        .iter()
        .filter(|track| track.video_id.as_str() == "dQw4w9WgXcQ")
        .count();
    assert_eq!(repeated, 1);
    assert_eq!(tracks[0].title, "Never Gonna Give You Up");
}

#[test]
fn skips_invalid_ids_and_falls_back_on_hostile_fields() {
    let tracks = parse_search_response(FIXTURE, MAX_RESULTS).unwrap();
    assert!(tracks.iter().all(|t| t.video_id.as_str() != "short"));

    let hostile = tracks
        .iter()
        .find(|t| t.video_id.as_str() == "aaaaaaaaaaa")
        .unwrap();
    assert_eq!(hostile.title, "Hostile fields");
    assert_eq!(hostile.artist, "Fallback Artist");
    assert_eq!(hostile.duration_secs, None);
    assert_eq!(
        hostile.thumbnail_url.as_deref(),
        Some("https://img.example/ok.jpg")
    );
}

#[test]
fn uses_youtube_thumbnail_when_absent() {
    let tracks = parse_search_response(FIXTURE, MAX_RESULTS).unwrap();
    let gangnam = tracks
        .iter()
        .find(|t| t.video_id.as_str() == "9bZkp7q19f0")
        .unwrap();
    assert_eq!(
        gangnam.thumbnail_url.as_deref(),
        Some("https://i.ytimg.com/vi/9bZkp7q19f0/mqdefault.jpg")
    );
}

#[test]
fn parses_music_responsive_list_item() {
    let tracks = parse_search_response(FIXTURE, MAX_RESULTS).unwrap();
    let music = tracks
        .iter()
        .find(|t| t.video_id.as_str() == "musicVid001")
        .unwrap();
    assert_eq!(music.title, "One More Time");
    assert_eq!(music.artist, "Daft Punk");
    assert_eq!(music.duration_secs, Some(5 * 60 + 20));
    assert_eq!(
        music.thumbnail_url.as_deref(),
        Some("https://lh3.googleusercontent.com/cover.jpg")
    );
}

#[test]
fn honors_the_result_limit() {
    let tracks = parse_search_response(FIXTURE, 2).unwrap();
    assert_eq!(tracks.len(), 2);
    // Zero is clamped to one rather than returning everything or nothing.
    let tracks = parse_search_response(FIXTURE, 0).unwrap();
    assert_eq!(tracks.len(), 1);
}

#[test]
fn empty_payload_is_not_an_error() {
    assert_eq!(
        parse_search_response("{}", MAX_RESULTS).unwrap(),
        Vec::new()
    );
    assert_eq!(
        parse_search_response(r#"{"contents": null}"#, MAX_RESULTS).unwrap(),
        Vec::new()
    );
}

#[test]
fn malformed_json_is_reported() {
    assert!(matches!(
        parse_search_response("not json", MAX_RESULTS),
        Err(YouTubeError::InvalidOutput(_))
    ));
    assert!(matches!(
        parse_search_response("", MAX_RESULTS),
        Err(YouTubeError::InvalidOutput(_))
    ));
}

#[test]
fn hostile_shapes_do_not_panic() {
    let payloads = [
        r#"{"videoRenderer": 42}"#,
        r#"{"videoRenderer": {"videoId": 123, "title": []}}"#,
        r#"{"videoRenderer": {"videoId": "dQw4w9WgXcQ", "title": {"runs": "nope"}}}"#,
        r#"{"musicResponsiveListItemRenderer": {"flexColumns": "nope"}}"#,
        r#"{"musicResponsiveListItemRenderer": {"flexColumns": [{"musicResponsiveListItemFlexColumnRenderer": {"text": {"runs": [{"navigationEndpoint": {"watchEndpoint": {"videoId": 7}}}]}}}]}}"#,
        r#"{"videoRenderer": {"videoId": "dQw4w9WgXcQ", "lengthText": {"simpleText": "99999999999999999999:59:59"}}}"#,
        r#"{"videoRenderer": {"videoId": "dQw4w9WgXcQ", "thumbnail": {"thumbnails": [{"url": null}]}}}"#,
        r#"[[[[[[[[[[{"videoRenderer": null}]]]]]]]]]]"#,
    ];
    for payload in payloads {
        let tracks = parse_search_response(payload, MAX_RESULTS).unwrap();
        assert!(tracks.len() <= 1, "unexpected tracks for {payload}");
    }
}

#[test]
fn deeply_nested_json_does_not_overflow() {
    let depth = 10_000;
    let payload = format!("{}{}", "[".repeat(depth), "]".repeat(depth));
    // serde_json rejects it (recursion limit) instead of overflowing the stack.
    assert!(parse_search_response(&payload, MAX_RESULTS).is_err());
}
