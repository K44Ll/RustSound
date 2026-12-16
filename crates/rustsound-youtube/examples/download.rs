//! Downloads one track through the gateway and prints the cached file.
//!
//! ```sh
//! RUSTSOUND_YTDLP=bin/yt-dlp cargo run -p rustsound-youtube --example download -- dQw4w9WgXcQ
//! ```

use std::path::PathBuf;

use rustsound_core::VideoId;
use rustsound_youtube::{YouTubeGateway, YtDlpGateway};

fn main() {
    let raw = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "dQw4w9WgXcQ".to_owned());
    let id = VideoId::parse(raw).expect("video id inválido");
    let cache = std::env::var_os("RUSTSOUND_CACHE")
        .map_or_else(|| PathBuf::from("bin/cache"), PathBuf::from);
    std::fs::create_dir_all(&cache).expect("criar cache");

    let gateway = YtDlpGateway::discover().expect("yt-dlp não encontrado");
    let path = gateway
        .download_audio(&id, &cache)
        .expect("download falhou");
    println!("{}", path.display());
}
