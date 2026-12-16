//! Player-response parsing, offline.

use rustsound_youtube::innertube::parse_player_response;

#[test]
fn picks_the_highest_bitrate_audio_format() {
    let json = r#"{
        "playabilityStatus": {"status": "OK"},
        "streamingData": {"adaptiveFormats": [
            {"mimeType": "video/mp4; codecs=\"avc1\"", "bitrate": 900000, "url": "https://rr1.googlevideo.com/v"},
            {"mimeType": "audio/mp4; codecs=\"mp4a.40.2\"", "bitrate": 128000, "url": "https://rr1.googlevideo.com/a-low"},
            {"mimeType": "audio/mp4; codecs=\"mp4a.40.2\"", "bitrate": 256000, "url": "https://rr1.googlevideo.com/a-high"},
            {"mimeType": "audio/webm; codecs=\"opus\"", "bitrate": 160000, "signatureCipher": "s=..."}
        ]}
    }"#;
    let stream = parse_player_response(json).unwrap();
    assert_eq!(stream.url, "https://rr1.googlevideo.com/a-high");
    assert_eq!(stream.mime.as_deref(), Some("audio/mp4"));
}

#[test]
fn unplayable_video_reports_the_reason() {
    let json = r#"{"playabilityStatus": {"status": "LOGIN_REQUIRED", "reason": "Sign in to confirm you're not a bot"}}"#;
    let err = parse_player_response(json).unwrap_err();
    assert!(err.to_string().contains("Sign in"), "{err}");
}

#[test]
fn ciphered_only_response_is_not_silently_accepted() {
    let json = r#"{"playabilityStatus": {"status": "OK"}, "streamingData": {"adaptiveFormats": [
        {"mimeType": "audio/webm; codecs=\"opus\"", "bitrate": 160000, "signatureCipher": "s=..."}
    ]}}"#;
    assert!(parse_player_response(json).is_err());
}

#[test]
fn opus_with_a_direct_url_is_not_selected() {
    let json = r#"{"playabilityStatus": {"status": "OK"}, "streamingData": {"adaptiveFormats": [
        {"mimeType": "audio/webm; codecs=\"opus\"", "bitrate": 999999, "url": "https://rr1.googlevideo.com/opus"},
        {"mimeType": "audio/mp4; codecs=\"mp4a.40.2\"", "bitrate": 128000, "url": "https://rr1.googlevideo.com/aac"}
    ]}}"#;
    let stream = parse_player_response(json).unwrap();
    assert_eq!(stream.url, "https://rr1.googlevideo.com/aac");
}

#[test]
fn non_http_urls_are_rejected() {
    let json = r#"{"playabilityStatus": {"status": "OK"}, "streamingData": {"adaptiveFormats": [
        {"mimeType": "audio/mp4", "bitrate": 128000, "url": "javascript:alert(1)"}
    ]}}"#;
    assert!(parse_player_response(json).is_err());
}

#[test]
fn malformed_json_is_an_output_error() {
    assert!(parse_player_response("not json").is_err());
}
