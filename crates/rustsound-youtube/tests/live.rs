//! Live end-to-end checks against the real YouTube using a real `yt-dlp`.
//!
//! They are `#[ignore]`d because they need network access and the extractor
//! binary. Set `RUSTSOUND_YTDLP` to the binary and run:
//!
//! ```sh
//! RUSTSOUND_YTDLP=/caminho/para/yt-dlp \
//!   cargo test -p rustsound-youtube --test live -- --ignored --nocapture
//! ```

use rustsound_core::VideoId;
use rustsound_youtube::{YouTubeGateway, YtDlpGateway};

#[test]
#[ignore = "requer rede e yt-dlp; defina RUSTSOUND_YTDLP"]
fn search_and_resolve_public_video() {
    if std::env::var_os("RUSTSOUND_YTDLP").is_none() {
        eprintln!("RUSTSOUND_YTDLP não definido; pulando teste ao vivo");
        return;
    }
    let gateway = YtDlpGateway::discover().expect("yt-dlp disponível");

    let tracks = gateway.search("me at the zoo", 3).expect("busca");
    assert!(!tracks.is_empty(), "a busca não retornou resultados");

    // "Me at the zoo": primeiro vídeo público do YouTube, curto.
    let video = VideoId::parse("jNQXAC9IVRw").expect("id válido");
    let stream = gateway.resolve_stream(&video).expect("stream resolvido");
    assert!(
        stream.url.starts_with("http"),
        "URL inesperada: {}",
        stream.url
    );
}
