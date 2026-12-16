//! Playback and failure tests: audio adapter calls and resilient rendering.

mod support;

use std::path::PathBuf;

use egui_kittest::kittest::Queryable;
use rustsound_core::{Command, Event};

use support::{AudioCall, test_app};

#[test]
fn playback_ready_plays_the_file_and_shows_now_playing() {
    let mut app = test_app();
    let song = support::track("ccccccccccc", "Minha Canção");
    let path = PathBuf::from("/tmp/opencode/fixtures/minha-cancao.opus");

    app.events
        .send(Event::PlaybackReady {
            track: song.clone(),
            path: path.clone(),
        })
        .unwrap();
    app.harness.step();

    assert_eq!(app.audio.played_files(), vec![path.clone()]);
    // The app applies its initial volume at startup, then plays the file.
    assert_eq!(
        app.audio.calls(),
        vec![AudioCall::SetVolume(0.8), AudioCall::PlayFile(path)]
    );
    assert_eq!(app.harness.state().now_playing(), Some(&song));
    assert!(app.harness.state().is_playing());

    let transport_label = format!("{} — {}", song.title, song.artist);
    assert!(
        app.harness
            .query_all_by_label(&transport_label)
            .next()
            .is_some(),
        "the transport should show {transport_label:?}"
    );
}

#[test]
fn failed_event_does_not_stop_audio_that_is_playing() {
    let mut app = test_app();
    let song = support::track("ddddddddddd", "Tocando");
    app.events
        .send(Event::PlaybackReady {
            track: song.clone(),
            path: PathBuf::from("/tmp/opencode/fixtures/tocando.m4a"),
        })
        .unwrap();
    app.harness.step();
    assert!(app.harness.state().is_playing());

    app.events
        .send(Event::Failed {
            context: "Busca".into(),
            message: "sem rede".into(),
        })
        .unwrap();
    app.harness.step();

    assert!(
        app.harness.state().is_playing(),
        "a failed search must not stop audio"
    );
    assert_eq!(app.harness.state().now_playing(), Some(&song));
}

#[test]
fn failed_event_shows_the_message_and_keeps_the_ui_alive() {
    let mut app = test_app();
    // Startup sends session/playlist commands; drain them so the assertion
    // below observes only the failure.
    while app.commands.try_recv().is_ok() {}
    let pending_before = app.harness.state().pending();

    app.events
        .send(Event::Failed {
            context: "Busca".into(),
            message: "sem rede".into(),
        })
        .unwrap();
    app.harness.step();

    assert_eq!(app.harness.state().status(), "Busca: sem rede");
    assert_eq!(app.harness.state().pending(), pending_before - 1);
    assert!(!app.harness.state().is_playing());
    assert!(
        app.harness
            .query_all_by_label_contains("Busca: sem rede")
            .next()
            .is_some(),
        "the failure should be visible"
    );

    // The app survived the failure: a new search still reaches the controller.
    app.type_query("depois da falha");
    app.harness.get_by_label("Buscar").click_accesskit();
    app.harness.step();
    assert!(
        matches!(
            app.next_command(),
            Command::Search { query, .. } if query == "depois da falha"
        ),
        "the UI should still accept input after a failure"
    );
}
