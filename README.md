# RustSound

Um player de música desktop nativo em Rust, leve e com interface própria. A música vem do YouTube; o app não usa conta Google, nuvem de biblioteca, Electron, Chromium ou WebView.

## Estado

Walking skeleton em desenvolvimento. O que já existe:

- workspace Cargo com fronteiras entre domínio, YouTube, banco, áudio e UI;
- domínio puro (`rustsound-core`): `Track`, `VideoId` validado, fila de reprodução, comandos e eventos;
- fonte YouTube (`rustsound-youtube`): porta `YouTubeGateway`, adaptador `yt-dlp` e busca InnerTube pura em Rust;
- persistência (`rustsound-db`): SQLite com FTS5, playlists, histórico e migrações;
- áudio (`rustsound-audio`): reprodução via `rodio`/`cpal`, escondida atrás de `AudioControl`;
- UI (`rustsound-ui`): janela egui com busca, lista de resultados e transporte.

Ainda não há: empacotamento Windows, integração SMTC/bandeja, letras, EQ, download permanente ou conta.

## Requisitos

- Rust stable (edição 2024).
- **yt-dlp** disponível no `PATH`, em `bin/` ao lado do executável, ou apontado por `RUSTSOUND_YTDLP`.
- No Linux (desenvolvimento): `libasound2-dev`, `libxkbcommon-dev`, `libwayland-dev`, `libgl1-mesa-dev`, `libudev-dev`.

No Windows, o áudio usa WASAPI via `cpal`. O suporte a Windows 10 é requisito do produto; Windows 11 é o alvo primário de teste.

## Compilar e testar

```sh
cargo check --workspace --all-targets
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p rustsound-app
```

## Arquitetura

```text
rustsound-app        composição, threads, ciclo de vida
├── rustsound-ui     egui; só comandos/eventos e AudioControl
├── rustsound-audio  adaptador rodio/cpal atrás de AudioControl
├── rustsound-youtube porta YouTubeGateway + adaptador yt-dlp
├── rustsound-db     SQLite (uma conexão, uma thread)
└── rustsound-core   domínio puro, sem I/O
```

O controlador da aplicação é a única thread que toca o SQLite e a fonte YouTube. A UI nunca bloqueia: ela envia comandos, drena eventos e pede repaint enquanto há trabalho pendente.

## YouTube e yt-dlp

A extração é feita por um processo externo (`yt-dlp`), com argumentos passados em vetor, nunca por shell. Isso deixa a superfície de injeção pequena e permite trocar o extrator sem tocar na UI. A decisão e os riscos estão em `knowledge/vault/09 - Decisões/ADRs/ADR-0011 - Fonte de música YouTube.md`.

Para baixar o binário oficial em `bin/` (não versionado):

```sh
scripts/fetch-ytdlp.sh
```

No Windows:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\fetch-ytdlp.ps1
```

Em desenvolvimento, aponte `RUSTSOUND_YTDLP` para o binário baixado. O teste ao vivo (rede + `yt-dlp`) é ignorado por padrão:

```sh
RUSTSOUND_YTDLP=bin/yt-dlp cargo test -p rustsound-youtube --test live -- --ignored --nocapture
```
A busca também pode ser feita sem processo externo, por `InnertubeSearch` (`rustsound-youtube/src/innertube.rs`): um POST JSON em `youtubei/v1/search` com timeout explícito e user agent de navegador, cujo parser aceita `videoRenderer` e `musicResponsiveListItemRenderer`. Essa API é separada de propósito: resolver URL de áudio e baixar continuam exclusivamente via `yt-dlp`.

> Os Termos de Serviço do YouTube restringem download fora do que a plataforma oferece. Este projeto registra o risco; revisão jurídica é recomendada antes de distribuição pública.

## Licença

Apache License 2.0. Veja [LICENSE](LICENSE).
