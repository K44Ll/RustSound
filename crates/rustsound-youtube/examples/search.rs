//! Tries both search paths against the real YouTube.
//!
//! ```sh
//! RUSTSOUND_YTDLP=bin/yt-dlp cargo run -p rustsound-youtube --example search -- "daft punk"
//! ```

use rustsound_youtube::{InnertubeSearch, YouTubeGateway, YtDlpGateway};

fn main() {
    let query = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "daft punk".to_owned());
    let limit = 5;

    println!("== InnerTube (Rust puro) ==");
    match InnertubeSearch::new().search(&query, limit) {
        Ok(tracks) => print_tracks(&tracks),
        Err(err) => println!("erro: {err}"),
    }

    println!("\n== yt-dlp ==");
    match YtDlpGateway::discover().and_then(|gateway| gateway.search(&query, limit)) {
        Ok(tracks) => print_tracks(&tracks),
        Err(err) => println!("erro: {err}"),
    }
}

fn print_tracks(tracks: &[rustsound_core::Track]) {
    if tracks.is_empty() {
        println!("(nenhum resultado)");
    }
    for track in tracks {
        let duration = track.duration_label().unwrap_or_else(|| "--:--".into());
        println!(
            "{}  {duration:>7}  {} — {}",
            track.video_id, track.title, track.artist
        );
    }
}
