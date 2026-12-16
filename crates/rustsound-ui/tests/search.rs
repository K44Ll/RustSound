//! Search flow tests: empty state, command dispatch and result rendering.

mod support;

use egui_kittest::kittest::Queryable;
use rustsound_core::{Command, Event};

use support::test_app;

#[test]
fn empty_state_shows_the_initial_message() {
    let app = test_app();

    assert_eq!(
        app.harness.state().status(),
        "Pesquise no YouTube para começar."
    );
    assert!(
        app.harness
            .query_all_by_label("Pesquise no YouTube para começar.")
            .next()
            .is_some(),
        "the initial message should be rendered"
    );
    assert!(
        app.harness
            .query_all_by_label("Nada tocando")
            .next()
            .is_some(),
        "the transport should start idle"
    );
}

#[test]
fn search_button_sends_a_search_command_and_marks_the_ui_pending() {
    let mut app = test_app();
    app.drain_commands();
    app.type_query("daft punk");

    // The search field asks for the full width, so the button is laid out just
    // past the viewport; activate it through its accessibility action, which
    // still runs the same button handler.
    app.harness.get_by_label("Buscar").click_accesskit();
    app.harness.step();

    assert!(
        app.harness.state().pending() > 0,
        "a sent command stays pending until an event answers it"
    );
    match app.next_command() {
        Command::Search { query, limit } => {
            assert_eq!(query, "daft punk");
            assert_eq!(limit, 25);
        }
        other => panic!("expected Search, got {other:?}"),
    }
}

#[test]
fn enter_key_sends_a_search_command() {
    let mut app = test_app();
    app.drain_commands();
    app.type_query("jazz");

    app.harness.key_press(egui::Key::Enter);
    app.harness.step();

    assert!(app.harness.state().pending() > 0);
    match app.next_command() {
        Command::Search { query, limit } => {
            assert_eq!(query, "jazz");
            assert_eq!(limit, 25);
        }
        other => panic!("expected Search, got {other:?}"),
    }
}

#[test]
fn search_results_are_listed() {
    let mut app = test_app();
    app.drain_commands();
    let pending_before = app.harness.state().pending();
    let tracks = vec![
        support::track("aaaaaaaaaaa", "Primeira"),
        support::track("bbbbbbbbbbb", "Segunda"),
    ];

    app.events
        .send(Event::SearchResults {
            query: "rock".into(),
            tracks: tracks.clone(),
        })
        .unwrap();
    app.harness.step();

    assert_eq!(app.harness.state().tracks(), tracks.as_slice());
    assert_eq!(
        app.harness.state().pending(),
        pending_before - 1,
        "the answer clears one pending request"
    );
    for track in &tracks {
        assert!(
            app.harness
                .query_all_by_label_contains(&track.title)
                .next()
                .is_some(),
            "{} should be listed",
            track.title
        );
    }
}
