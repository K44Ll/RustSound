---
type: handoff
tema: arquitetura-e-modulos
subagente: documentador-01
data: 2026-12-16
status: concluido
tags: [rustsound, handoff, arquitetura, modulos, android]
---

# Handoff 01 — Arquitetura e módulos

> Escopo: leitura do repositório real em `/workspaces/RustSound` (código, `Cargo.toml`, ADRs e docs do vault).
> Nenhum código foi alterado. Onde não houve execução de build, teste ou dispositivo, isso é dito explicitamente.
> Fontes internas consultadas estão listadas no fim.

## 0. Resumo executivo

- O produto desktop é um workspace Cargo com **6 crates** (`core`, `youtube`, `db`, `audio`, `ui`, `app`) e uma **única thread controladora** dona de SQLite + YouTube. A UI egui roda na thread principal e é a única dona do motor de áudio no desktop.
- O port Android é uma **casca Flutter** (`mobile/app`) sobre um crate Rust adicional, `rustsound-mobile`, exposto por **flutter_rust_bridge 2.13**. Hoje o reuso é `rustsound-core` + a busca/resolução InnerTube de `rustsound-youtube`.
- Não existe o crate `rustsound-platform` no workspace atual, apesar de ele ser citado como planejado no `AGENTS.md`.
- No mobile, o áudio é do Dart (`just_audio` + `audio_service`), não do Rust. O Rust resolve metadados e URL de stream.
- A extração do YouTube é o ponto mais frágil: no desktop, resolução/download dependem de `yt-dlp` externo; no Android, `yt-dlp` não é usado e a resolução é InnerTube pura, sem PO token nem decifra de assinatura.
- **Não verificado nesta rodada** (ambiente sem SDK/NDK/Flutter/dispositivo): build Android, APK, reprodução em background, MediaSession em aparelho real, resolução de stream no Android.

---

## 1. Visão do sistema

RustSound é um player de música que obtém conteúdo do YouTube. Há duas superfícies de produto:

| Superfície | Stack | Estado |
|---|---|---|
| Desktop (Windows 10/11 alvo; Linux para dev/teste) | Rust + egui/eframe 0.38 | Implementado (walking skeleton / alpha) |
| Android | Flutter (Dart) + núcleo Rust via FFI | Esqueleto funcional de busca; reprodução ainda embrionária |

Princípio central: **a UI não acessa banco, áudio ou rede diretamente**. No desktop ela emite `Command` e consome `Event`; o áudio é a exceção controlada, via a porta `AudioControl`. No mobile, a fronteira é a API FRB de `rustsound-mobile`.

```mermaid
graph TD
    subgraph Desktop
        APP[rustsound-app<br/>composição + Controller]
        UI[rustsound-ui<br/>egui]
        AUD[rustsound-audio<br/>rodio/cpal]
        YT[rustsound-youtube<br/>yt-dlp + InnerTube]
        DB[rustsound-db<br/>SQLite/FTS5]
    end
    subgraph Android
        FL[Flutter app<br/>just_audio + audio_service]
        MOB[rustsound-mobile<br/>FFI flutter_rust_bridge]
    end
    CORE[rustsound-core<br/>domínio puro]

    APP --> UI
    APP --> AUD
    APP --> YT
    APP --> DB
    UI --> CORE
    AUD --> CORE
    YT --> CORE
    DB --> CORE
    MOB --> CORE
    MOB --> YT
    FL <-->|FFI gerada| MOB
```

---

## 2. Papel de cada crate

### 2.1 `rustsound-core` — domínio puro

- **Finalidade:** vocabulário compartilhado por todos: `Track`, `VideoId`, fila, comandos, eventos e a porta `AudioControl`. Sem I/O, sem egui, sem SQLite, sem YouTube, sem SO.
- **Tipos/traits públicos** (`src/lib.rs`):
  - `model::VideoId` (invariante: 11 caracteres `[A-Za-z0-9_-]`), `model::Track`, `model::PlaylistSummary`.
  - `queue::Queue`, `queue::Repeat`.
  - `command::Command`, `command::Event`.
  - `control::AudioControl`.
  - `error::CoreError`.
  - `DEFAULT_VOLUME = 0.8`.
- **Entradas/saídas:** funções puras sobre valores; `Command`/`Event` são os contratos entre UI e controlador.
- **Erros:** `CoreError::InvalidVideoId`. `VideoId::parse` é o único construtor válido; serde usa `try_from`, então JSON malformado também é rejeitado.
- **Testes:** unitários em `model.rs` (id válido, curto, path traversal/espaço, roundtrip serde, duração formatada) e `queue.rs` (fila vazia, avanço, repeat all/one, play-next, remoção antes/da atual, select fora dos limites, clear upcoming).
- **Limitações:**
  - `Queue` não implementa shuffle (documentado no próprio código como adiado).
  - Não há comandos de seek, mute, shuffle ou MediaSession; `AudioControl` cobre apenas play de arquivo, pause/resume/stop, volume, `is_finished` e `position`.
  - O ADR-0005 cita a porta `MediaSession` na UI; ela **não existe** no código atual.

### 2.2 `rustsound-youtube` — fonte de música

- **Finalidade:** porta `YouTubeGateway` + dois adaptadores independentes: `YtDlpGateway` (processo externo) e `InnertubeSearch` (HTTP puro em Rust).
- **API pública** (`src/lib.rs`):
  - `gateway::{YouTubeGateway, YouTubeError, StreamUrl}`.
  - `innertube::{InnertubeSearch, parse_duration, parse_search_response}` (e `parse_player_response`, `SEARCH_ENDPOINT`, `PLAYER_ENDPOINT`, `CLIENT_VERSION`, `MAX_RESULTS`).
  - `ytdlp::{YtDlpGateway, CommandRunner, CommandOutput, ProcessRunner}` (e `locate_ytdlp`, `parse_search_json`).
- **Entradas/saídas:**
  - `search(query, limit) -> Result<Vec<Track>, YouTubeError>`.
  - `resolve_stream(&VideoId) -> Result<StreamUrl, YouTubeError>`.
  - `download_audio(&VideoId, cache_dir) -> Result<PathBuf, YouTubeError>`.
- **Erros (`YouTubeError`):** `ToolNotFound`, `NoResults`, `Unavailable`, `Network`, `InvalidOutput`, `Process`, `UnsupportedFormat`; mensagens em português voltadas ao usuário.
- **Testes:**
  - Unitários em `ytdlp.rs` (parse de busca, rejeição de payload inválido, query como argumento único, cache por id, flags de hardening, rejeição de Opus/WebM, classificação de timeout/indisponível, cookies).
  - Unitários em `innertube.rs` (corpo da requisição, `parse_duration` com overflow seguro).
  - Integração offline: `tests/innertube.rs` (fixture `tests/fixtures/innertube_search.json`), `tests/player.rs` (seleção de bitrate, vídeo indisponível, ciphered-only, Opus com URL direta, URL não-http, JSON inválido).
  - `tests/live.rs`: `#[ignore]`, exige rede + `RUSTSOUND_YTDLP`.
- **Limitações:**
  - `yt-dlp` é dependência externa e não versionada; o modelo de processo não roda nativamente no Android.
  - `InnertubeSearch` usa `clientVersion` de 2025-01-01 (contexto WEB) e `CLIENT_VERSION` WEB; pode estar defasado.
  - Não há PO token, BotGuard ou decifra de assinatura/n-token. Formatos só com `signatureCipher` são descartados.
  - O parser de player rejeita Opus/WebM por padrão (`is_decodable_audio`), decisão conservadora para o stack desktop; no Android o ExoPlayer saberia tocar Opus.
  - `resolve_stream` existe nos dois adaptadores, mas **o desktop não o usa**: o caminho de reprodução do desktop é `download_audio` + tocar arquivo.
  - Timeouts: busca/resolução 60 s, download 900 s; saída capturada limitada a 1 MiB por pipe.
  - Cookies opcionais (`RUSTSOUND_COOKIES`, `RUSTSOUND_COOKIES_FROM_BROWSER`) são o escape hatch para o “sign in to confirm you're not a bot”.

### 2.3 `rustsound-db` — persistência

- **Finalidade:** SQLite local (biblioteca, playlists, histórico, sessão). Uma conexão síncrona; o uso por uma única thread é garantido pela composição, não pelo tipo.
- **API pública:**
  - `Database::{open, open_in_memory, upsert_track, search, record_play, create_playlist, add_to_playlist, playlist_tracks, track_count, track, playlists, save_session, load_session}`.
  - `SessionState { queue, current, volume }`.
  - `DbError { Sqlite, UnsupportedSchema, InvalidVideo }`.
  - `fts_query(input) -> Option<String>` (sanitiza entrada FTS5).
- **Entradas/saídas:** caminho do arquivo (`open`) ou memória (testes); leitura/escrita síncrona; `search` usa FTS5 com prefixo e remoção de diacríticos.
- **Erros:** erros do rusqlite propagados; esquema mais novo que o binário → `UnsupportedSchema`; `video_id` inválido → `InvalidVideo`.
- **Esquema:**
  - `0001_init.sql`: `tracks` (video_id único), `playlists` (nome único), `playlist_items` (ordem + unicidade por track), `history`, `settings`, tabela virtual `tracks_fts` (FTS5, `unicode61 remove_diacritics 2`) e gatilhos de sincronização.
  - `0002_session.sql`: `session` (linha única `id=1`, volume, current_video_id) e `session_queue` (posição como PK, mesmo vídeo pode repetir).
  - Migrações aplicadas sob transação `IMMEDIATE`, com `user_version` (`SCHEMA_VERSION = 2`).
  - PRAGMAs: `busy_timeout=5000`, `journal_mode=WAL`, `foreign_keys=ON`, `trusted_schema=OFF`.
- **Testes:** unitários no próprio `lib.rs`: migrações idempotentes e upgrade v1→v2, upsert idempotente, busca com prefixo/diacríticos, entrada FTS hostil, ordem e duplicatas de playlist, histórico exigindo faixa conhecida, roundtrip de sessão (inclusive vazia e substituição), contagem de faixas em playlists.
- **Limitações:** não há operações de remover faixa/playlist, reordenar, consultar histórico ou usar `settings`. O mobile não usa este crate hoje.

### 2.4 `rustsound-audio` — adaptador de áudio desktop

- **Finalidade:** implementar `AudioControl` com `rodio` sobre `cpal` (WASAPI no Windows, backend de plataforma no Linux) e decodificação Symphonia.
- **API pública:** `RodioAudio::{new}`; `AudioError::Device`; implementação de `AudioControl`.
- **Entradas/saídas:** `play_file(&Path)` abre arquivo local, decodifica, faz fade-in de 40 ms e toca; `pause/resume/stop/set_volume/is_finished/position`.
- **Erros:** falha ao abrir o dispositivo → `AudioError`; falha ao abrir/decodificar arquivo → `Result<(), String>` com mensagem amigável.
- **Testes:** nenhum teste automatizado no crate; há `examples/decode.rs`.
- **Limitações:** só toca arquivo local (não URL/stream), sem fila, seek, gapless, MediaSession, foco de áudio, notificação ou integração Bluetooth. `set_volume` limita a `0.0..=1.5`. O objeto `RodioAudio` vive na thread da UI; as threads internas são do rodio/cpal.

### 2.5 `rustsound-ui` — front-end egui

- **Finalidade:** janela egui/eframe; envia `Command`, drena `Event`, desenha busca, resultados, playlists e transporte, e dirige um `Box<dyn AudioControl>`.
- **API pública:** `RustSoundApp::{new, pending, status, tracks, now_playing, is_playing}`; `UnavailableAudio` (fallback sem dispositivo); `impl eframe::App`.
- **Entradas/saídas:** `Sender<Command>`/`Receiver<Event>` e `Box<dyn AudioControl>`; nenhum acesso a banco ou rede.
- **Erros:** não há tipo de erro próprio; falhas chegam como `Event::Failed` e são exibidas em `status`. Falha ao abrir áudio mantém a faixa anterior tocando.
- **Testes:** integração com `egui_kittest` em `tests/search.rs` (estado vazio, botão de busca, Enter, renderização de resultados) e `tests/playback.rs` (PlaybackReady chama o áudio e mostra “tocando agora”, `Failed` não interrompe áudio, UI sobrevive à falha). Suporte em `tests/support/mod.rs`.
- **Limitações:**
  - Sem barra de progresso/seek, sem shuffle, sem remoção de itens da fila, sem progresso de download.
  - O auto-avanço depende do frame loop (`is_finished` + `queue.advance`), com repaint a cada 200 ms enquanto toca ou há comando pendente.
  - O tema é aplicado manualmente em `apply_spacing`/`apply_palette`; usa `eframe::App::ui` (API do eframe 0.38), não `update`.

### 2.6 `rustsound-app` — composição e controlador

- **Finalidade:** binário desktop (`RustSound`, target de binário declarado no Cargo.toml), raiz de composição e thread controladora.
- **API pública:** nenhuma (binário); módulo privado `cache` com `evict_cache(dir, max_bytes)` e `CACHE_LIMIT_BYTES = 512 MiB`.
- **Entradas/saídas:** `main` cria diretórios (`ProjectDirs`), canais, thread `controller`, áudio e roda `eframe::run_native`. O `Controller` recebe `Command` e emite exatamente um `Event` por comando.
- **Erros:** `main -> eframe::Result`; erros de banco/YouTube são logados via `tracing` e devolvidos à UI como `Event::Failed`.
- **Testes:** unitários de `cache.rs` (diretório ausente, limite exato, evição do mais antigo, limite zero, subdiretórios preservados). Não há testes automatizados do `Controller`.
- **Limitações:**
  - `ProjectDirs` retorna `None` no Android; o `main.rs` desktop não é reutilizável no Android como está (o mobile nem o usa).
  - O controlador é encerrado pelo fim do processo; não há protocolo explícito de shutdown além da thread terminar quando o canal fecha.
  - A evicção do cache é síncrona e ocorre antes de cada download.

### 2.7 `rustsound-mobile` — núcleo Rust do Android

- **Finalidade:** superfície FFI para o app Flutter. É membro do workspace (`mobile/rustsound-mobile`), com `crate-type = ["cdylib", "lib"]`.
- **API pública** (`src/api.rs`, único módulo escaneado pelo codegen):
  - `MobileTrack { video_id, title, artist, duration_secs, thumbnail_url }`.
  - `MobileStream { url, mime }`.
  - `search(query, limit: u32) -> Result<Vec<MobileTrack>, String>`.
  - `resolve_stream(video_id: &str) -> Result<MobileStream, String>`.
  - `format_duration(total_secs: u64) -> String`.
  - `InnertubeSearch` compartilhado por processo em `OnceLock`.
- **Entradas/saídas:** strings e vetores simples (sem genéricos/lifetimes), espelhados em Dart por `flutter_rust_bridge_codegen` (`mobile/flutter_rust_bridge.yaml`).
- **Erros:** `Result<_, String>` vira exceção Dart; não há `panic!` no caminho normal.
- **Testes:** dois unitários em `api.rs` (formatação de duração; conversão `Track` → `MobileTrack`).
- **Limitações:**
  - Não usa `rustsound-db` (sem playlists, sessão ou histórico no mobile).
  - Não usa `rustsound-audio`; o áudio é Dart.
  - Não há download de áudio nem fila no núcleo mobile.
  - A resolução usa o cliente ANDROID do InnerTube e descarta formatos só com `signatureCipher`; sem PO token, a URL pode ser limitada ou falhar.
  - A URL de mídia é vinculada ao cliente/User-Agent e expira; o app Flutter a entrega direto ao `just_audio`.

### 2.8 `rustsound-platform` (citado no `AGENTS.md`)

**Não existe no workspace atual.** O `Cargo.toml` lista apenas os 6 crates desktop + `mobile/rustsound-mobile`. A integração Windows descrita no `AGENTS.md` (“branch agent/win, a integrar”) é **planejada**, não presente neste checkout. Não foi possível verificar aquela branch.

---

## 3. Regra de dependências

Regra efetiva observada nos `Cargo.toml`:

- `rustsound-core` não depende de nenhum crate do workspace (apenas `serde` e `thiserror`).
- `youtube`, `db`, `audio` e `ui` dependem **somente de `core`** (mais bibliotecas externas específicas).
- `rustsound-app` é a raiz de composição e depende de `ui`, `audio`, `db`, `youtube` e `core`.
- `rustsound-mobile` depende de `core` e `youtube` (mais `serde` e `flutter_rust_bridge`).
- Não há dependência entre `ui`, `audio`, `db` e `youtube` irmãos. O `Cargo.toml` do workspace centraliza versões em `[workspace.dependencies]`.

Isso corresponde ao ADR-0005 (`app → ui · audio · library → db · platform · core`), com a diferença de que `platform` ainda não existe e `youtube` é um crate separado de `library/db`.

Configuração do workspace:

- `resolver = "3"`, `edition = "2024"`, `rust-version = "1.89"`, licença Apache-2.0.
- Lints: `unsafe_code = "deny"`; clippy `all` + `pedantic` como warnings, `doc_markdown` permitido.
- Exceção de `unsafe`: código gerado do FRB em `rustsound-mobile/src/frb_generated.rs`, anotado com `#[allow(unsafe_code, ...)]` no `lib.rs`.

---

## 4. Fluxos

### 4.1 Inicialização (desktop)

```mermaid
sequenceDiagram
    participant M as main (thread principal)
    participant C as Controller (thread "controller")
    participant D as SQLite
    participant U as RustSoundApp (egui)
    participant A as RodioAudio

    M->>M: tracing_subscriber::fmt + EnvFilter
    M->>M: ProjectDirs → data_local_dir / cache/audio, create_dir_all
    M->>C: spawn Controller::new(db_path, event_tx, cache_dir).run(command_rx)
    M->>A: RodioAudio::new() (ou UnavailableAudio em caso de erro)
    M->>U: eframe::run_native → RustSoundApp::new(command_tx, event_rx, audio)
    U->>A: set_volume(DEFAULT_VOLUME)
    U->>C: Command::LoadSession
    U->>C: Command::LoadPlaylists
    C->>D: load_session() / playlists()
    D-->>C: SessionState / Vec<PlaylistSummary>
    C-->>U: Event::SessionRestored / Event::Playlists
```

Observação: a thread controladora é criada antes da UI e vive até o canal de comandos fechar (fim do processo). O áudio é criado na thread principal e entregue à UI.

### 4.2 Encerramento (desktop)

- `RustSoundApp::on_exit` roda no fechamento da janela.
- Se a fila e `now_playing` estiverem vazios, **nada é salvo** (não sobrescreve a sessão anterior).
- Caso contrário, monta `queue` com os `video_id` da fila, garante que a faixa atual esteja nela e envia `Command::SaveSession { queue, current, volume }`.
- Espera até 2 s por `Event::SessionSaved` (lê eventos com `recv_timeout`), porque a thread controladora morreria junto com o processo.
- `Database::save_session` substitui a linha de `session` e recria `session_queue` por inteiro numa transação.

### 4.3 Busca

```mermaid
sequenceDiagram
    participant U as UI
    participant C as Controller
    participant I as InnertubeSearch
    participant Y as YtDlpGateway
    participant D as SQLite

    U->>C: Search { query, limit: 25 }
    alt query vazia
        C-->>U: SearchResults { query, tracks: [] }
    else
        C->>I: search(query, limit)
        alt InnerTube retorna faixas
            I-->>C: Vec<Track>
        else InnerTube vazio
            C->>Y: search(query, limit) (fallback)
            alt yt-dlp ok
                Y-->>C: Vec<Track>
            else yt-dlp falha ou indisponível
                C-->>C: mantém resposta vazia do InnerTube
            end
        else InnerTube com erro
            C->>Y: search(query, limit)
            alt yt-dlp ok
                Y-->>C: Vec<Track>
            else yt-dlp falha
                Y-->>C: YouTubeError (erro do yt-dlp vence)
            else yt-dlp indisponível
                C-->>C: YouTubeError::ToolNotFound
            end
        end
        C->>D: upsert_track para cada faixa
        C-->>U: SearchResults { query, tracks }
    end
```

- Limite da UI desktop: 25. O `InnertubeSearch` limita a 1..=50.
- A política é “InnerTube primeiro; yt-dlp como fallback”. Uma resposta vazia pode significar “sem resultados” ou “schema mudou”, por isso ela também cai no fallback.
- As faixas retornadas são gravadas na biblioteca local (upsert por `video_id`).
- Na UI, `SearchResults` substitui a fila (`queue.set_items`) e a lista exibida.

### 4.4 Resolução de stream e preparação de reprodução

Há dois caminhos distintos:

| Contexto | Chamada | Implementação |
|---|---|---|
| Desktop (real) | `download_audio` | `YtDlpGateway` baixa o melhor áudio para o cache e devolve arquivo local |
| Mobile (real) | `InnertubeSearch::resolve_audio_stream` | POST em `/youtubei/v1/player` com cliente ANDROID; devolve URL direta |
| Disponível mas não usado pelo desktop | `resolve_stream` | `YtDlpGateway` (`-g`) ou `InnertubeSearch` |

Fluxo desktop de preparação:

```mermaid
sequenceDiagram
    participant U as UI
    participant C as Controller
    participant Y as YtDlpGateway
    participant D as SQLite
    participant A as RodioAudio

    U->>C: PreparePlayback { track }
    C->>C: evict_cache(cache_dir, 512 MiB)
    C->>Y: download_audio(video_id, cache_dir)
    alt arquivo já em cache
        Y-->>C: PathBuf existente
    else download
        Y->>Y: yt-dlp -f bestaudio[ext=m4a]/bestaudio ...
        Y-->>C: PathBuf impresso por after_move:filepath
    end
    C->>D: record_play(video_id) (erro ignorado)
    C-->>U: PlaybackReady { track, path }
    U->>A: play_file(path)
```

- `download_audio` reutiliza arquivo em cache cujo *stem* seja o `video_id` (extensões `m4a|mp3|flac|ogg|wav|opus|webm`, tamanho > 0), sem invocar o yt-dlp.
- Se o download falhar, arquivos `.part` daquele id são removidos.
- Extensões `webm`/`opus` são rejeitadas com `UnsupportedFormat`.
- A UI garante **uma preparação por vez** (`preparing`), descartando cliques concorrentes.

### 4.5 Reprodução

- O motor (`RodioAudio`) pertence à `RustSoundApp`, logo roda na thread da UI (as threads de áudio são internas do rodio/cpal).
- `Event::PlaybackReady` → `play_file`; em sucesso, `now_playing`/`playing` são atualizados; em erro, a faixa anterior continua.
- Transporte: Tocar/Pausar (`pause`/`resume`), Parar (`stop`, limpa `now_playing`), Próxima (`queue.advance` + prepara), volume (slider 0..=1, aplicado via `set_volume`).
- Auto-avanço: no frame loop, se `playing && !preparing && audio.is_finished()`, chama `queue.advance()` e prepara a próxima.
- Repaint: `request_repaint_after(200 ms)` enquanto há comando pendente ou reprodução ativa.
- O callback de áudio real é interno do rodio; o código do projeto na thread da UI não aloca no callback (regra do `AGENTS.md`).

### 4.6 Fila

`Queue` é uma máquina de estados pura:

```mermaid
stateDiagram-v2
    [*] --> Vazia
    Vazia --> Ativa: set_items / push_back / play_next
    Ativa --> Ativa: select / remove / play_next
    Ativa --> Ativa: advance com Repeat::One
    Ativa --> Ativa: advance com próxima faixa
    Ativa --> Ativa: advance no fim com Repeat::All (volta ao 0)
    Ativa --> Vazia: advance no fim com Repeat::Off
```

- Operações: `set_items`, `select`, `play_next`, `push_back`, `advance`, `previous`, `remove`, `clear_upcoming`, `set_repeat`.
- `remove` mantém o cursor na mesma faixa quando possível; remover a atual avança dentro dos limites.
- Não há shuffle nem histórico na fila.

### 4.7 Playlists

```mermaid
sequenceDiagram
    participant U as UI
    participant C as Controller
    participant D as SQLite

    U->>C: CreatePlaylist { name }
    C->>D: create_playlist(name)
    C->>D: playlists()
    C-->>U: Playlists { ... }
    U->>C: AddToPlaylist { playlist_id, video_id }
    C->>D: add_to_playlist (exige track já na biblioteca)
    C->>D: playlists()
    C-->>U: Playlists { ... }
    U->>C: PlayPlaylist { playlist_id }
    C->>D: playlist_tracks(id) + playlists()
    C-->>U: PlaylistLoaded { name, tracks }
    U->>U: queue.set_items(tracks) e prepara a primeira
```

- Criar/adicionar respondem com um novo `Event::Playlists` (contagem atualizada), não com um evento específico.
- `add_to_playlist` exige que a faixa exista em `tracks`; se não existir, `DbError::InvalidVideo`.
- A UI só habilita “Adicionar atual” se houver playlist selecionada e faixa atual.
- Playlist vazia → status “está vazia”; não inicia reprodução.

### 4.8 Persistência

- Local: `ProjectDirs::data_local_dir()/library.db` no desktop, SQLite em WAL.
- Migrações embutidas no binário via `include_str!`, aplicadas na abertura com versão em `user_version`.
- Dados persistidos: biblioteca de faixas, playlists e itens, histórico de reprodução, sessão (fila, faixa atual, volume).
- A sessão restaurada só devolve faixas que ainda existem na biblioteca; ids obsoletos são descartados sem invalidar a sessão inteira.
- Configurações (`settings`) existem no esquema, mas não há API usando-as.
- No mobile **não há persistência Rust**; o Flutter não usa `rustsound-db` hoje. O `sqflite` aparece nos artefatos de build do Flutter, mas não há uso de banco no código Dart lido.

### 4.9 Comunicação Rust ↔ Flutter

```mermaid
sequenceDiagram
    participant D as Dart (main.dart)
    participant R as RustLib (FRB)
    participant API as rustsound-mobile::api
    participant I as InnertubeSearch
    participant P as just_audio / AudioPlayer

    D->>R: await RustLib.init()
    D->>D: AudioService.init(builder: RustSoundAudioHandler.new, config...)
    D->>D: runApp(RustSoundApp(backend: RustBackend(), audioHandler: ...))
    D->>R: search(query, limit: 20)
    R->>API: search
    API->>I: search
    I-->>API: Vec<Track>
    API-->>R: Vec<MobileTrack>
    R-->>D: List<MobileTrack>
    D->>R: resolveStream(videoId)
    R->>API: resolve_stream
    API->>I: resolve_audio_stream
    I-->>API: StreamUrl
    API-->>R: MobileStream
    R-->>D: MobileStream
    D->>P: setUrl(url) / play()
```

- Contrato pequeno e plano: `MobileTrack`, `MobileStream`, `search`, `resolve_stream`, `format_duration`.
- Código gerado: `mobile/rustsound-mobile/src/frb_generated.rs` e `mobile/app/lib/src/rust/{api.dart, frb_generated*.dart}`. `flutter_rust_bridge.yaml` aponta `rust_input: crate::api`, `rust_root: rustsound-mobile/`, `dart_output: app/lib/src/rust`.
- O app usa `RustBackend`; `DemoBackend` permanece como implementação local para testes de widget e desenvolvimento sem FFI.
- Não há streams/eventos FRB em uso: as chamadas são `Future` pontuais.

---

## 5. Desktop vs Android: o que é compartilhado e o que é específico

| Componente | Desktop | Android | Compartilhado? |
|---|---|---|---|
| Domínio (`core`) | Sim | Sim (via `rustsound-mobile`) | **Sim** |
| Busca YouTube | InnerTube + fallback yt-dlp | Só InnerTube | Parser/porta sim; adaptador yt-dlp não |
| Resolução de stream | yt-dlp (download) | InnerTube player (URL) | Porta sim; implementação não |
| Download/cache de áudio | Sim (`rustsound-app/cache.rs` + yt-dlp) | Não | Não |
| SQLite/playlists/sessão | Sim | Não (hoje) | Crate é reutilizável; não está plugado |
| Áudio | `rodio`/`cpal` na UI | `just_audio`/ExoPlayer no Dart | Porta `AudioControl` não é usada no Android |
| UI | egui/eframe | Flutter/Material | Não |
| Fila | `Queue` na UI Rust | Sem fila no núcleo mobile; lista simples no Flutter | Crate sim, uso não |
| Background/MediaSession | Não implementado | `audio_service` (integração parcial) | Não |
| Diretórios | `directories::ProjectDirs` | Android gerencia; o `main.rs` desktop não roda | Não |
| FFI | n/a | flutter_rust_bridge | Só mobile |

---

## 6. Ciclo de vida no Android

### 6.1 Áudio (`audio_service` + `just_audio`)

```mermaid
sequenceDiagram
    participant OS as Android
    participant MA as MainActivity (AudioServiceActivity)
    participant AS as AudioService (foreground)
    participant H as RustSoundAudioHandler
    participant P as just_audio AudioPlayer
    participant UI as Flutter HomeScreen

    OS->>MA: abre o app
    MA->>AS: AudioServiceActivity compartilha o engine Flutter
    AS->>H: builder RustSoundAudioHandler.new
    H->>P: cria AudioPlayer
    P-->>H: playbackEventStream
    H-->>AS: playbackState.add(...)
    AS-->>OS: notificação MediaStyle + MediaSession
    UI->>P: resolveStream → setUrl / play / pause
    OS-->>AS: botões de mídia, foco de áudio, tela bloqueada
    AS->>H: play / pause / seek / stop
    H->>P: play / pause / seek / stop
```

- `MainActivity` estende `AudioServiceActivity` (comentário no código: necessário para o serviço compartilhar o engine Flutter).
- Manifesto declara `INTERNET`, `FOREGROUND_SERVICE`, `FOREGROUND_SERVICE_MEDIA_PLAYBACK`, `WAKE_LOCK`; o serviço `com.ryanheise.audioservice.AudioService` com `foregroundServiceType="mediaPlayback"`; e `MediaButtonReceiver`.
- `RustSoundAudioHandler extends BaseAudioHandler with SeekHandler`: publica `PlaybackState` (controles anterior/play-pause/próxima, `seek`, estado de processamento mapeado de `just_audio`, posição e buffer), e implementa `play`, `pause`, `seek`, `stop`.
- A `HomeScreen` usa `audioHandler.player` quando existe; em testes de widget cria um `AudioPlayer` local preguiçosamente para não tocar em canais de plataforma.
- **Limitações/estado real:** os botões de “anterior/próxima” na UI Flutter têm `onPressed: () {}` (não fazem nada) e o handler não implementa `skipToNext/skipToPrevious`. Não há fila no Flutter. O áudio de demonstração é `assets/tone.wav` quando o backend não devolve URL.
- **Não verificado:** funcionamento em aparelho real, notificação, foco de áudio, Bluetooth, retomada após morte do processo. O vault registra que a integração de background ainda não estava validada (`Port Android - Estado 2026-12-16.md`), embora o código já inicialize o `audio_service`.

### 6.2 UI

- Flutter é dono do ciclo de vida da Activity; `MainActivity` usa `AudioServiceActivity` e o manifesto trata `configChanges` (rotação, teclado, tamanho de tela etc.), evitando recriação por configuração.
- `_HomeScreenState` guarda a query, resultados, faixa atual, flags de busca/reprodução e status; `dispose` libera o `TextEditingController` e o player local.
- Em caso de falha de busca ou de resolução, o estado “buscando” é encerrado e a mensagem fica visível.
- Não há restauração de estado da UI nem persistência de sessão no lado Flutter.

---

## 7. Estado: implementado, planejado e não verificado

### Implementado (verificado por leitura do código)

- Domínio puro, fila e contratos `Command`/`Event`/`AudioControl`.
- SQLite com migrações, FTS5, playlists, histórico e sessão.
- Busca InnerTube e fallback yt-dlp no desktop.
- Download/cache de áudio e reprodução local no desktop.
- UI egui com busca, resultados, playlists, transporte, volume, navegação por teclado e persistência no exit.
- Controlador em thread única.
- API FRB mobile de busca, resolução de stream e formatação de duração.
- Casca Flutter com busca, lista, transporte básico e `audio_service` inicializado.

### Planejado / mencionado em documentos, mas ausente no código

- Crate `rustsound-platform` e integração Windows (SMTC/bandeja) — citada no `AGENTS.md`, não existe no workspace.
- Shuffle, seek, equalizador, letras, download permanente, conta.
- PO token/BotGuard, decifra de assinatura/n-token, múltiplos clientes de fallback.
- Fila, playlists e sessão no mobile; áudio Rust no Android (fase 2).
- Integração completa de MediaSession/background no Android.
- Testes de contrato/CI Android.

### Não pôde ser verificado nesta rodada

- Compilação e execução do app Android, do APK e das `.so` (sem SDK/NDK/Flutter/dispositivo no ambiente desta sessão; há artefatos de build no checkout, mas não foram produzidos nem validados aqui).
- Reprodução real de YouTube no Android (URL, expiração, 403, PO token).
- Background audio, notificação, Bluetooth, foco de áudio e ciclo de vida em aparelho real.
- Desempenho, memória e consumo de bateria (nenhum número foi medido).
- Os APKs citados no vault e no `AGENTS.md` (o estado mais recente fala em releases até `v1.0.5`, com APK Android debug-signed e 74 testes no workspace desktop) não foram inspecionados nem executados aqui; esses números são **relatos dos documentos**, não medições desta rodada.

---

## 8. Pontos de atenção para quem continuar

1. **Duas UIs, um núcleo:** desktop egui e mobile Flutter. Mudanças em `rustsound-core` e no parser InnerTube beneficiam ambos; mudanças em `rustsound-ui`/`rustsound-app` são só desktop.
2. **Opus:** o gateway desktop rejeita Opus/WebM, mas o Android (ExoPlayer) toca. A política deveria ser por plataforma.
3. **`resolve_stream` não é usado no desktop:** o desktop baixa arquivo. O mobile usa resolução InnerTube.
4. **`ProjectDirs` no Android:** o `main.rs` desktop não é portável; o mobile não o usa, mas qualquer tentativa de rodar eframe no Android tropeça nisso.
5. **Uma conexão SQLite, uma thread:** qualquer uso do `rustsound-db` no mobile deve passar por um controlador dedicado, não pela UI Dart.
6. **Estado do vault pode estar à frente/atrás do código:** o doc de estado diz que a ponte foi exercitada apenas com falha e que background não está integrado; o código já expõe `resolve_stream` e inicializa `audio_service`. Trate o código como fonte de verdade.
7. **Regra de trabalho:** em worktrees diferentes, use `CARGO_TARGET_DIR=/tmp/opencode/target-<agente>` para não disputar `target/`.

---

## 9. Fontes internas consultadas

- `/workspaces/RustSound/Cargo.toml`, `AGENTS.md`, `README.md`, `rust-toolchain.toml`.
- `crates/rustsound-core/src/{lib,model,command,control,error,queue}.rs`.
- `crates/rustsound-youtube/src/{lib,gateway,innertube,ytdlp}.rs` e `tests/`.
- `crates/rustsound-db/src/lib.rs` e `migrations/`.
- `crates/rustsound-audio/src/lib.rs`.
- `crates/rustsound-ui/src/lib.rs` e `tests/`.
- `crates/rustsound-app/src/{main,cache}.rs`.
- `mobile/rustsound-mobile/src/{lib,api}.rs`, `mobile/flutter_rust_bridge.yaml`.
- `mobile/app/lib/{main,audio_handler}.dart`, `mobile/app/lib/src/rust/api.dart`, `mobile/app/pubspec.yaml`, `mobile/app/android/app/src/main/AndroidManifest.xml`, `MainActivity.kt`, `mobile/app/test/widget_test.dart`.
- `mobile/README.md`, `mobile/docs/01-arquitetura.md`, `mobile/docs/02-youtube-audio.md`, `mobile/build-rust-android.sh`.
- ADRs `ADR-0004 - Concorrência`, `ADR-0005 - Arquitetura modular`; `03 - Arquitetura/Comunicação Interna`; `10 - Pesquisa/Port Android - Estado 2026-12-16`.
