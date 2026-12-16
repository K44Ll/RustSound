---
type: handoff
agente: "03 - Documentador"
data: 2026-12-16
tags:
  - rustsound
  - handoff
  - audio
  - banco
---

# 03 - Áudio e Banco

Handoff de leitura. Código não foi alterado; este é o único arquivo escrito.

## Escopo e método

Arquivos inspecionados:

- `crates/rustsound-audio/src/lib.rs`, `crates/rustsound-audio/Cargo.toml`, `crates/rustsound-audio/examples/decode.rs`
- `crates/rustsound-db/src/lib.rs`, `crates/rustsound-db/migrations/0001_init.sql`, `0002_session.sql`, `crates/rustsound-db/Cargo.toml`
- Integração: `crates/rustsound-app/src/main.rs`, `crates/rustsound-app/src/cache.rs`, `crates/rustsound-ui/src/lib.rs`, `crates/rustsound-core/src/{control,queue,command}.rs`
- Resolução de stream: `crates/rustsound-youtube/src/{ytdlp,innertube,gateway}.rs`
- Mobile: `mobile/app/lib/{main,audio_handler}.dart`, `mobile/app/pubspec.yaml`, `mobile/app/android/app/src/main/AndroidManifest.xml`, `mobile/app/android/app/build.gradle.kts`, `mobile/rustsound-mobile/src/api.rs`
- ADRs `0002`, `0003`, `0004`, `0007`, `0008` e notas do vault citadas ao longo do texto.

Convenção: cada afirmação vem do código lido ou de uma nota do vault citada. Onde não há código, escrevo **não implementado** - não é suposição sobre intenção. Achados de revisão anteriores são citados pelo ID (`A-01`, `R2-A-02`, ...) em vez de repetidos como se fossem novos.

---

# ÁUDIO - DESKTOP (Rust)

## 1. Camadas e contrato

`AudioControl` (`crates/rustsound-core/src/control.rs:7-22`) é a superfície que a UI conhece:

| Método | Contrato |
|---|---|
| `play_file(&Path) -> Result<(), String>` | Para o que estiver tocando e inicia o arquivo |
| `pause()` / `resume()` / `stop()` | Controle de transporte |
| `set_volume(f32)` | Ganho |
| `is_finished() -> bool` | Fim da reprodução |
| `position() -> Duration` | Posição atual |

O trait **não tem** `seek`, `duration`, `next/previous`, nem stream de eventos. A fila não é responsabilidade do motor: fica em `rustsound-core::Queue`, controlada pela UI.

Implementações:

- `RodioAudio` (`crates/rustsound-audio/src/lib.rs:24-27`) - adaptador real.
- `UnavailableAudio` (`crates/rustsound-ui/src/lib.rs:29-38`) - usado quando não há saída de áudio; devolve erro no `play_file` e mantém a UI funcional.

## 2. Backend e bibliotecas

- `rodio 0.23` com a feature `symphonia-all` (`Cargo.toml:30`); `cpal` vem transitivamente.
- Decoder: Symphonia via rodio.
- Saída: dispositivo padrão do sistema. O doc comment do crate cita WASAPI no Windows (`rustsound-audio/src/lib.rs:3`). No Linux, a build exige ALSA (`libasound2-dev`, AGENTS.md).
- `RodioAudio::new()` abre o sink padrão e conecta um `Player` (`lib.rs:34-41`). É chamado em `main` antes de `eframe::run_native` (`rustsound-app/src/main.rs:51-57`).
- O struct documenta que dispositivo e player vivem na **thread da UI** (`lib.rs:20-27`). A thread de callback do cpal pertence ao rodio/cpal.

ADR-0002 (proposta) decidia construir o motor sobre cpal + Symphonia + Rubato e **não** usar rodio como núcleo. A implementação atual usa rodio como núcleo; a divergência está registrada em `A-12` (Round 1). O ADR continua com estado `proposta`.

## 3. Reprodução

`play_file` (`rustsound-audio/src/lib.rs:45-59`):

1. `File::open(path)` - erro vira mensagem `não foi possível abrir <path>`.
2. `Decoder::try_from(BufReader::new(file))` - erro vira `formato de áudio não suportado`.
3. `if !self.player.empty() { self.player.clear(); }` - evita `clear()` quando não há nada na fila.
4. `player.append(rodio::Source::fade_in(decoder, 40 ms))`.
5. `player.play()`.

Detalhes:

- **Fade-in de 40 ms** antes de tocar (`lib.rs:54-56`). Não há fade-out antes de trocar, parar ou pausar (`R2-A-02`).
- **`clear()` bloqueia**: o próprio comentário diz que `clear()` espera a thread de áudio. O guard `empty()` evita o bloqueio só quando não há som; com faixa tocando, o botão Parar e a troca de faixa ainda podem bloquear a thread da UI (`A-01`, ainda aberto na revisão Round 4/5).
- **Decodificação no caminho do callback**: `append(decoder)` entrega o decoder ao mixer do rodio, avaliado no callback do cpal. É a violação da regra 5 do AGENTS.md registrada em `R2-S-02` e `A-11`; a decisão do ADR-0002 existe por causa disso.
- **Sem seek**: `position()` existe, mas a UI nunca o usa (`A-07`/`F-03`). Não há barra de progresso nem duração.
- **Fim de faixa**: `is_finished()` é `player.empty()` (`lib.rs:79-81`). A UI consulta a cada frame com repaint de 200 ms enquanto `playing` (`rustsound-ui/src/lib.rs:608-617`) e avança a fila automaticamente (`advance()` + `play(next)`).
- **Falha ao abrir a próxima faixa**: o decoder novo é criado antes do `clear()`. Se falhar, a faixa anterior continua tocando; a UI mantém o estado anterior e mostra o erro (`rustsound-ui/src/lib.rs:186-191`). Como a UI já chamou `queue.advance()` antes de `play(next)` (`:384-390`), o cursor da fila pode ficar à frente de `now_playing` nesse erro.
- **Posição obsoleta**: `position()` lê `Player::get_pos`; após fim natural/stop com fila vazia o valor da faixa anterior permanece (`R2-A-04`). Hoje não afeta a UI porque nada o consome.
- **`Decoder::try_from(BufReader<File>)`** perde `byte_len`, o que piora duração/seek confiáveis (`A-16`).

Volume:

- `set_volume` faz `clamp(0.0, 1.5)` (`lib.rs:75-77`).
- A UI usa slider `0.0..=1.0` (`rustsound-ui/src/lib.rs:399-403`) e limita a sessão restaurada a `0..1` (`:219`).
- Ganho linear, sem rampa/curva perceptual (`A-06`). O valor restaurado do banco não filtra NaN/Inf (`R2-S-03`): `clamp` propaga NaN.

## 4. Fila e transporte

A fila é `rustsound_core::Queue` (`crates/rustsound-core/src/queue.rs`), uma máquina de estados pura (`items`, cursor `current`, `repeat`).

Usado pela UI:

- `set_items` ao receber resultados de busca ou playlist.
- `select` ao restaurar a sessão.
- `current`, `items`, `is_empty`, `len`.
- `advance` no botão Próxima e no fim automático da faixa.

Implementado no core mas **não usado pela UI**: `repeat`/`set_repeat` (`Off`, `All`, `One`), `previous`, `play_next`, `push_back`, `remove`, `clear_upcoming`. Não há botão de repetir, aleatório, anterior, remover da fila ou "tocar em seguida". Shuffle nem existe: o comentário em `queue.rs:14-17` diz que será adicionado depois.

Transporte da UI (`rustsound-ui/src/lib.rs:352-409`):

- Tocar/Pausar: se `playing`, chama `audio.pause()`; se não, e `is_finished()`, re-prepara a faixa atual; senão `audio.resume()`.
- Parar: `audio.stop()`, limpa `playing`, `preparing` e `now_playing`.
- Próxima: só habilitado com fila não vazia e sem preparação em andamento.
- Não há botão Anterior nem slider de posição.
- A UI faz polling: enquanto `playing`, `request_repaint_after(200 ms)` (`:608-611`).

## 5. Concorrência, recursos e integração com o SO

Mapa de threads do desktop:

| Thread | Responsabilidade | Evidência |
|---|---|---|
| UI (eframe) | egui, `RodioAudio` (play/pause/stop/volume), fila | `main.rs:59-71`, `audio/lib.rs:20-27` |
| Controller | Uma `Database`, gateway YouTube, downloads, cache | `main.rs:46-49`, `:78-121` |
| Callback cpal (rodio) | Consome amostras do mixer | `audio/lib.rs:3-6`, ADR-0002 |
| yt-dlp | Processo externo por busca/download | `rustsound-youtube/src/ytdlp.rs` |

- Comunicação UI ↔ controller por dois `mpsc::channel` (`Command` / `Event`, `main.rs:42-43`). A UI nunca toca SQLite nem yt-dlp.
- `yt-dlp` roda com timeout e limpeza de arquivo parcial em caso de erro (`ytdlp.rs:296-318`, `cleanup_partial`).
- Cache de áudio em disco: `cache_dir/audio`, limite de **512 MiB**, evicção por mtime antes de cada download (`rustsound-app/src/cache.rs:12-61`, chamada em `main.rs:193`). Sem TTL e sem limite por arquivo.
- O download é **completo antes de tocar** (`main.rs:192-209`): o desktop não faz streaming; recebe `Event::PlaybackReady { track, path }` e só então a UI chama `play_file`.
- Recuperação: falha de banco desliga a persistência mas o app continua (`main.rs:101-107`); falha de áudio na inicialização cai em `UnavailableAudio`; falha de download vira `Event::Failed` com contexto.

Integrações de SO no desktop **não implementadas neste workspace**: bandeja, SMTC/media keys, atalhos globais, instância única. ADR-0007 as propõe (souvlaki/tray-icon/global-hotkey/mutex), mas não há `rustsound-platform` entre os membros do workspace (`Cargo.toml:3-11`) - o AGENTS.md diz que essa integração está na branch `agent/win`, a integrar. Fechar a janela encerra o app e salva a sessão (`on_exit`, `rustsound-ui/src/lib.rs:646-692`).

## 6. Formatos suportados (desktop)

O conjunto declarado nos comentários do projeto (`ytdlp.rs:337-339`): **MP4/AAC, MP3, FLAC, Vorbis e WAV**.

- A feature `symphonia-all` habilita mais decoders/containers do que essa lista (ALAC, ADPCM, CAF, MKV, OGG, ...), conforme `S-01` (Round 1). O conjunto efetivo é maior que a allowlist declarada.
- **Opus/WebM não suportados** pelo Symphonia 0.6 (ADR-0002: "Opus/HE-AAC fora do MVP"; `Formatos Suportados.md`). O `ensure_supported` rejeita extensões `webm` e `opus` com erro acionável (`ytdlp.rs:340-353`).
- HE-AAC também fica fora (ADR-0002).
- A licença de AAC/M4A segue como questão aberta (`C-06` na consolidação do vault; ADR-0002/0008 não a resolvem).

Caminho de aquisição no desktop:

- `yt-dlp -f "bestaudio[ext=m4a]/bestaudio"` para baixar (`ytdlp.rs:297-312`).
- Se o vídeo só tiver Opus/WebM, o fallback baixa WebM, `ensure_supported` recusa e o arquivo **fica no cache**. Toda tentativa futura curto-circuita no cache e falha de novo (`YT-16`, `R3-YT-04`).
- `YtDlpGateway::resolve_stream` existe (`ytdlp.rs:251-286`) mas **não é usado pelo app desktop**, que sempre baixa em vez de resolver URL.

## 7. Problemas conhecidos do áudio desktop (consolidado)

| ID | Severidade | Resumo | Estado |
|---|---|---|---|
| `A-01` | alto | `Player::clear()` pode bloquear a thread da UI | aberto |
| `A-05` | médio | Sem detecção/recuperação de dispositivo perdido ou hot-plug | aberto |
| `A-06` | médio | Volume em degrau, linear, faixa UI (0..1) ≠ motor (0..1.5) | aberto |
| `A-07`/`F-03` | médio | Sem seek nem barra de progresso; `position()` sem uso | aberto |
| `A-11`/`A-12` | médio | rodio como núcleo e decode no callback contrariam ADR-0002 | aberto/débito |
| `A-16` | baixo | `BufReader` perde `byte_len` | aberto |
| `R2-A-02` | baixo | Sem fade-out em troca/stop/pause | aberto |
| `R2-A-04` | baixo | `position()` obsoleto fora da reprodução | aberto |
| `R2-S-03` | baixo | Volume do banco aceita NaN/Inf | aberto |
| `YT-16`/`R3-YT-04` | médio | Cache envenenado por WebM/Opus rejeitado | aberto |

Testes: `rustsound-audio` **não tem testes unitários**; só o exemplo `decode.rs`, que decodifica um arquivo local sem abrir dispositivo. O cache do app tem 6 testes (`cache.rs:63-133`).

---

# ÁUDIO - ANDROID (Flutter)

## 8. Arquitetura

O Android não usa `rustsound-audio` nem rodio. O Rust mobile (`mobile/rustsound-mobile`) só expõe busca e resolução de URL via flutter_rust_bridge; a reprodução é feita em Dart pelas bibliotecas `just_audio` e `audio_service` (`pubspec.yaml:38-40`).

```text
Flutter (Dart) ── just_audio ──> player nativo do Android
      │
      └── audio_service ──> foreground service + notificação/lock screen
Rust (cdylib) ── flutter_rust_bridge ──> search() / resolve_stream()
```

- `RustLib.init()` é aguardado antes de tudo (`main.dart:67-68`).
- `AudioService.init(builder: RustSoundAudioHandler.new, ...)` cria o handler de background antes de `runApp` (`main.dart:69-77`), com canal de notificação `dev.rustsound.audio`, nome `RustSound` e notificação contínua (`ongoing: true`).
- A `HomeScreen` usa o **mesmo** `AudioPlayer` do handler (`main.dart:150-151`); o player local só existe para testes de widget sem platform channels (`:147-148`).

## 9. Reprodução e resolução de stream

- `RustBackend.resolveStream` chama `rust_api.resolveStream` e devolve só `stream.url`, descartando `mime` (`main.dart:81-100`; FFI em `mobile/rustsound-mobile/src/api.rs:52-73`).
- `resolve_stream` no Rust usa `InnertubeSearch::resolve_audio_stream` (`innertube.rs:109-136`): POST no endpoint player com client Android, escolhe o maior bitrate entre `adaptiveFormats` cujo mime seja "decodificável" e tenha `url`, e valida host/esquema (`googlevideo.com`, `youtube.com`, https/http).
- Formatos cifrados (`signatureCipher`) são ignorados; não há decifração de assinatura.
- `is_decodable_audio` (`innertube.rs:163-175`) aceita `audio/mp4`, `audio/mpeg`, `audio/aac`, `audio/flac`, `audio/ogg`, `audio/wav`, `audio/x-wav`; exclui WebM/Opus de propósito. **`audio/ogg` pode ser Opus** - é o furo registrado em `R5-FN-03` e `R5-YT-01`.
- A URL do googlevideo expira. Não há renovação, retry nem tratamento de expiração no código: `_togglePlay` resolve uma vez e chama `setUrl`.
- No desktop a resolução é outra: `resolve_stream` do yt-dlp não é usado; baixa-se o arquivo. No mobile não há download nem cache: o player consome a URL direta.

Play (`main.dart:160-184`):

1. Se `_current == null`, retorna.
2. Se já tocando, `pause()` e `_playing = false`.
3. Senão resolve a URL; se `null` (backend demo), usa o asset `assets/tone.wav`; senão `setUrl(url)`.
4. `play()` e `_playing = true`.
5. Erro: `_status = 'Falha ao resolver o stream: ...'` e a exceção não é propagada.

Consequência observável: pausar e mandar tocar de novo **re-resolve e faz `setUrl`**, o que recarrega a faixa do início em vez de apenas retomar - a UI não chama `handler.play()` no caminho de retomada.

## 10. Background, notificação e controles

`RustSoundAudioHandler` (`audio_handler.dart`):

- Escuta `playbackEventStream` e publica `PlaybackState` (`:7-9`, `:15-36`).
- Controles publicados: anterior, play **ou** pause conforme `_player.playing`, próximo; ação de sistema `seek`; índices compactos `[0,1,2]`.
- Mapeia `ProcessingState` → `AudioProcessingState`; publica posição, buffer e velocidade.
- Implementa `play`, `pause`, `seek`, `stop` (`:38-51`). **Não** implementa `skipToNext`/`skipToPrevious`, embora anuncie os botões.
- **Não** publica `MediaItem` (título, artista, arte, duração) nem `queueIndex`. A notificação/lock screen recebe o estado do transporte, mas o projeto não fornece metadados da faixa.
- A UI não observa o estado do player: `_playing` só muda dentro de `_togglePlay`. Pausar pelo fone/notificação deixa o botão da UI dessincronizado.
- Os botões anterior/próximo da própria UI são `onPressed: () {}` (no-op, `main.dart:279-284`).
- `just_audio` no Android é um wrapper sobre o player nativo do plugin (ExoPlayer/media3) - comportamento da biblioteca, não configurado neste repositório.

Foreground/background (`AndroidManifest.xml:2-51`):

- Permissões: `INTERNET`, `FOREGROUND_SERVICE`, `FOREGROUND_SERVICE_MEDIA_PLAYBACK`, `WAKE_LOCK`.
- Serviço `com.ryanheise.audioservice.AudioService` com `foregroundServiceType="mediaPlayback"` e intent filter `MediaBrowserService`.
- Receiver `MediaButtonReceiver` para `MEDIA_BUTTON`.
- Não há `POST_NOTIFICATIONS` no manifest. Notificações de mídia são isentas no Android 13+, mas isso **não foi verificado em dispositivo** neste repositório.

Foco de áudio, ducking e interrupções (ligação, headset) **não são configurados no projeto**; valem os padrões de `just_audio`/`audio_service`. Nada disso tem teste neste repositório.

## 11. Limitações e conhecidos do mobile

- Sem fila: toca uma faixa por vez; sem próximo/anterior/repetir/aleatório.
- Sem barra de progresso, seek na UI, volume ou equalização.
- Sem metadados na notificação (`MediaItem` ausente).
- Sem cache/offline e sem retry de URL expirada.
- Sem tratamento explícito de foco/interrupções no projeto.
- Opus em Ogg pode escapar da allowlist (`R5-FN-03`).
- Seletor de skip da notificação não implementado no handler (seção 10).
- Release APK é assinado com chave de debug (`android/app/build.gradle.kts:32-38`).
- Testes: dois widget tests com `DemoBackend` (`test/widget_test.dart`); nenhum teste do handler de áudio.

---

# BANCO DE DADOS (SQLite)

## 12. Stack e propriedade

- `rusqlite 0.44` com feature `bundled` (SQLite compilado do fonte) - `Cargo.toml:29`.
- Uma única conexão `rusqlite::Connection` dentro de `Database` (`rustsound-db/src/lib.rs:38-40`), criada e usada apenas pela thread `controller` no app (`main.rs:46-49`, `:101-107`). A UI nunca acessa o banco.
- Arquivo: `ProjectDirs::from("dev", "RustSound", "RustSound").data_local_dir()/library.db`; o diretório é criado no `main` (`main.rs:29-40`, `:45`).
- A crate é síncrona; não há async, pool nem múltiplas conexões.
- ADR-0003 (proposta) escolhe SQLite via rusqlite para biblioteca/playlists/histórico, TOML para configuração e cache de capas em disco. **TOML de configuração e cache de capas não existem neste workspace**; o cache implementado é só o de áudio, em disco (`rustsound-app/src/cache.rs`).

## 13. Configuração da conexão

Em `from_connection` (`lib.rs:60-69`), nesta ordem:

1. `busy_timeout = 5000` ms (comentado: antes do WAL, porque trocar de journal pode exigir lock).
2. `journal_mode = WAL`.
3. `foreign_keys = ON`.
4. `trusted_schema = OFF`.
5. `migrate()`.

O banco em memória (`open_in_memory`) usa o mesmo caminho, para testes.

## 14. Schema completo (versão 2)

### 14.1 `tracks` (0001)

| Coluna | Tipo | Restrições |
|---|---|---|
| `id` | INTEGER | PK |
| `video_id` | TEXT | NOT NULL, UNIQUE (id do YouTube) |
| `title` | TEXT | NOT NULL |
| `artist` | TEXT | NOT NULL |
| `album` | TEXT | |
| `duration_secs` | INTEGER | |
| `thumbnail_url` | TEXT | |
| `added_at` | INTEGER | NOT NULL, default `unixepoch()` |

### 14.2 `playlists` (0001)

| Coluna | Tipo | Restrições |
|---|---|---|
| `id` | INTEGER | PK |
| `name` | TEXT | NOT NULL, UNIQUE |
| `created_at` | INTEGER | NOT NULL, default `unixepoch()` |

### 14.3 `playlist_items` (0001) - N:N

| Coluna | Tipo | Restrições |
|---|---|---|
| `playlist_id` | INTEGER | NOT NULL, FK → `playlists(id)` ON DELETE CASCADE |
| `track_id` | INTEGER | NOT NULL, FK → `tracks(id)` ON DELETE CASCADE |
| `position` | INTEGER | NOT NULL |

- PK composta `(playlist_id, position)`.
- UNIQUE `(playlist_id, track_id)`: a mesma faixa não entra duas vezes na mesma playlist.

### 14.4 `history` (0001)

| Coluna | Tipo | Restrições |
|---|---|---|
| `id` | INTEGER | PK |
| `track_id` | INTEGER | NOT NULL, FK → `tracks(id)` ON DELETE CASCADE |
| `played_at` | INTEGER | NOT NULL, default `unixepoch()` |

Índice `history_played_at ON history(played_at DESC)`.

### 14.5 `settings` (0001)

| Coluna | Tipo | Restrições |
|---|---|---|
| `key` | TEXT | PK |
| `value` | TEXT | NOT NULL |

**Sem nenhum código que leia ou escreva esta tabela** (grep só encontra a migração).

### 14.6 `tracks_fts` (0001) - FTS5

```sql
CREATE VIRTUAL TABLE tracks_fts USING fts5(
    title, artist, album,
    content = 'tracks',
    content_rowid = 'id',
    tokenize = 'unicode61 remove_diacritics 2'
);
```

- Índice externo (`content='tracks'`), chave `rowid = tracks.id`.
- Tokenizer `unicode61` com remoção de diacríticos nível 2: `corac` encontra `Coração` (teste `search_matches_prefix_and_diacritics`).
- Triggers `tracks_ai` (insert), `tracks_ad` (delete) e `tracks_au` (update) mantêm o índice sincronizado (`0001_init.sql:50-65`).

### 14.7 `session` (0002)

| Coluna | Tipo | Restrições |
|---|---|---|
| `id` | INTEGER | PK, `CHECK (id = 1)` - linha única |
| `volume` | REAL | NOT NULL |
| `current_video_id` | TEXT | |
| `updated_at` | INTEGER | NOT NULL, default `unixepoch()` |

### 14.8 `session_queue` (0002)

| Coluna | Tipo | Restrições |
|---|---|---|
| `position` | INTEGER | PK |
| `video_id` | TEXT | NOT NULL |

Comentário da migração: a ordem é a PK e o mesmo vídeo pode repetir. **Não há FK** para `tracks`: a fila guarda strings de `video_id` e pode conter ids que não existem mais na biblioteca.

## 15. Diagrama ER

```mermaid
erDiagram
    TRACKS {
        INTEGER id PK
        TEXT video_id UK
        TEXT title
        TEXT artist
        TEXT album
        INTEGER duration_secs
        TEXT thumbnail_url
        INTEGER added_at
    }
    PLAYLISTS {
        INTEGER id PK
        TEXT name UK
        INTEGER created_at
    }
    PLAYLIST_ITEMS {
        INTEGER playlist_id PK, FK
        INTEGER track_id FK
        INTEGER position PK
    }
    HISTORY {
        INTEGER id PK
        INTEGER track_id FK
        INTEGER played_at
    }
    SETTINGS {
        TEXT key PK
        TEXT value
    }
    TRACKS_FTS {
        INTEGER rowid
        TEXT title
        TEXT artist
        TEXT album
    }
    SESSION {
        INTEGER id PK
        REAL volume
        TEXT current_video_id
        INTEGER updated_at
    }
    SESSION_QUEUE {
        INTEGER position PK
        TEXT video_id
    }

    TRACKS ||--o{ PLAYLIST_ITEMS : "track_id"
    PLAYLISTS ||--o{ PLAYLIST_ITEMS : "playlist_id"
    TRACKS ||--o{ HISTORY : "track_id"
    TRACKS ||--o{ TRACKS_FTS : "content=tracks, rowid=id"
```

Notas do diagrama:

- As relações `PLAYLIST_ITEMS` e `HISTORY` são FKs reais com `ON DELETE CASCADE`.
- `TRACKS_FTS` não é uma tabela comum nem tem FK: é uma tabela virtual FTS5 de conteúdo externo, sincronizada por triggers.
- `SESSION` e `SESSION_QUEUE` não têm relação declarada entre si nem com `TRACKS`; a ligação é lógica (o app resolve cada `video_id` em `tracks` ao restaurar).

## 16. Índices e chaves implícitas

- `tracks.video_id` UNIQUE.
- `playlists.name` UNIQUE.
- `playlist_items` PK `(playlist_id, position)` e UNIQUE `(playlist_id, track_id)`.
- `session.id` PK com CHECK de linha única.
- `session_queue.position` PK.
- Índice explícito `history_played_at (played_at DESC)`.
- Tabelas shadow do FTS5 (`tracks_fts_data`, `tracks_fts_idx`, `tracks_fts_docsize`, `tracks_fts_config`) são criadas pelo SQLite.

## 17. Migrações e versionamento

- Migrações embutidas em tempo de compilação: `include_str!("../migrations/0001_init.sql")` e `0002_session.sql` (`lib.rs:13-14`).
- Versão corrente: `SCHEMA_VERSION = 2` (`lib.rs:15`), gravada em `PRAGMA user_version`.
- `migrate` (`lib.rs:71-92`):
  - Transação `IMMEDIATE`: pega o lock de escrita **antes** de ler a versão, para dois processos não rodarem a migração 1 ao mesmo tempo.
  - Lê `user_version`.
  - Se `version > 2`: `DbError::UnsupportedSchema(version, 2)` - binário antigo não abre banco novo.
  - Se `version < 2`: aplica 0001 quando `version < 1`, aplica 0002 quando `version < 2`, depois grava `user_version = 2`.
  - Commit.
- Upgrade v1 → v2 coberto pelo teste `upgrades_a_schema_v1_database` (`lib.rs:516-529`).
- Abertura repetida é idempotente (`migrations_are_idempotent`, `:400-408`).
- Não há backup automático antes da migração, nem `PRAGMA integrity_check` no código. A transação garante que uma migração falha não deixa schema pela metade.
- Não há migração 3 nem mecanismo de downgrade.

Compatibilidade do app: se `Database::open` falha (schema novo demais, arquivo corrompido, permissão), o `Controller` loga e segue com `db = None` (`main.rs:101-107`). A UI continua funcionando, mas sem persistência; as operações de banco respondem sucesso vazio ou erro de sessão conforme o caso.

## 18. Sessão e restauração

`SessionState` (`lib.rs:28-35`): `queue: Vec<VideoId>`, `current: Option<VideoId>`, `volume: f32`.

Gravação (`save_session`, `lib.rs:266-290`):

- Uma transação.
- UPSERT na linha `session` id 1 (volume, current, `updated_at = unixepoch()`).
- `DELETE FROM session_queue` e reinserção completa com `position` sequencial.
- Substitui, nunca acumula (teste `session_is_replaced_not_appended`).
- Fila vazia é válida e faz roundtrip (teste `empty_session_roundtrips`).

Leitura (`load_session`, `lib.rs:296-324`):

- Sem linha em `session` → `None`.
- Lê `session_queue ORDER BY position`.
- Cada `video_id` é validado com `VideoId::parse`; ids inválidos são **descartados** para não tornar a sessão inteira irrecuperável (comentário `:314`).
- `current` inválido vira `None`.
- Volume `f64` → `f32` com `clamp(0.0, 1.5)` (`:331-335`).

No app (`main.rs:211-229`, `:313-335`): `load_session` reconstrói a fila consultando `db.track(video_id)` para cada id; faixas que sumiram da biblioteca são descartadas; `current_index` é a posição do `current` na lista reconstruída. A UI restaura fila, cursor e volume (`rustsound-ui/src/lib.rs:214-232`).

No fim do app (`on_exit`, `rustsound-ui/src/lib.rs:646-692`): não salva se fila e `now_playing` estão vazios; senão envia `SaveSession` e espera até 2 s pelo `SessionSaved`. O comentário justifica: a thread do controller morreria com o processo.

## 19. Operações expostas pela crate

| Método | Uso |
|---|---|
| `upsert_track(&Track) -> id` | App: salva cada resultado de busca (`main.rs:179-185`). `ON CONFLICT(video_id) DO UPDATE`, `RETURNING id` |
| `search(query, limit) -> Vec<Track>` | **Só testes.** A UI busca no YouTube, não no banco local |
| `record_play(&VideoId)` | App: ao preparar playback (`main.rs:202-204`); exige faixa já existente |
| `create_playlist(name) -> id` | App/UI |
| `add_to_playlist(playlist_id, &VideoId)` | App/UI; calcula `MAX(position)+1` |
| `playlist_tracks(playlist_id) -> Vec<Track>` | App/UI |
| `track_count() -> i64` | **Só testes** |
| `track(&VideoId) -> Option<Track>` | App: restauração da sessão |
| `playlists() -> Vec<PlaylistSummary>` | App/UI (contagem por playlist) |
| `save_session` / `load_session` | App/UI no início e no fim |
| `fts_query(input)` (pública) | Constrói expressão MATCH segura |

Não existem operações para: apagar/renomear playlist, remover faixa de playlist, reordenar, apagar faixa, ler histórico, buscar/configurar `settings`, compactar/vacuum/checkpoint, backup ou exportação.

## 20. Segurança e validação na fronteira

- `fts_query` (`lib.rs:370-387`): quebra a entrada em termos alfanuméricos, cita cada termo e transforma em prefixo (`"termo"*`), unindo com `AND`. Entrada hostil como `foo" OR bar` vira `"foo"* AND "OR"* AND "bar"*` e não altera a estrutura da consulta (teste `hostile_fts_input_is_neutralised`).
- `VideoId::parse` valida ids vindos do banco (linhas e sessão) antes de virar tipo de domínio.
- `collect_tracks` (`lib.rs:341-353`) descarta apenas linhas com `video_id` corrompido (`FromSqlConversionFailure`); qualquer outro erro (I/O, banco malformado, FTS quebrado) é propagado para não transformar corrupção em "nenhum resultado".
- `trusted_schema = OFF` reduz o risco de schema malicioso.
- Observação: `create_playlist` com nome duplicado devolve o erro cru do SQLite (`UNIQUE constraint failed`), que a UI mostra dentro do contexto "Criar playlist".

## 21. Recuperação de erros

| Situação | Comportamento |
|---|---|
| Banco não abre | App continua sem persistência (`db = None`) |
| Schema mais novo que o binário | `UnsupportedSchema`; mesmo fallback |
| `video_id` corrompido em `tracks` | Linha é ignorada na leitura |
| `video_id` inválido na sessão | Item descartado; resto restaurado |
| Faixa da sessão sumiu da biblioteca | Descartada ao restaurar (`restore_queue`) |
| Erro de I/O/SQL em query | Propagado como `DbError` → `Event::Failed` |
| Playlist duplicada | Erro exibido na UI |
| Escrita de sessão | Transação; substitui a anterior |
| Falha ao salvar sessão no exit | Espera no máximo 2 s e desiste |

Não há detecção de corrupção proativa, reparo, backup ou ponto de restauração.

## 22. Implementado mas não usado pela UI

- Busca FTS5 (`search`) e todo o índice `tracks_fts` + triggers: mantidos a cada upsert, mas nenhuma tela busca no banco local.
- Tabela `settings`: nenhum leitor/escritor.
- Histórico: só inserção (`record_play`); nenhuma consulta ou tela de histórico.
- `track_count`: só testes.
- `Queue`: repetir, anterior, tocar em seguida, remover, limpar próximas (seção 4).
- `YtDlpGateway::resolve_stream` no desktop (seção 6).
- Cache de capas e configuração TOML do ADR-0003: não implementados.
- Integrações Windows do ADR-0007: não estão neste workspace (seção 5).

## 23. Testes do banco

11 testes em `crates/rustsound-db/src/lib.rs:389-561`: idempotência de migração, upsert por `video_id`, busca com prefixo/diacríticos, neutralização de FTS, ordem e duplicata de playlist, histórico exigindo faixa conhecida, roundtrip/substituição/vazio de sessão, upgrade v1→v2 e contagem por playlist.

O que **não** tem teste: WAL sob concorrência real, schema mais novo (`UnsupportedSchema`), corrupção de arquivo, `settings`, leitura de histórico, volume NaN e restauração no app.

---

## Resumo de divergências e débitos

1. ADR-0002 decide motor próprio; código usa rodio como núcleo (A-12).
2. ADR-0007 propõe bandeja/SMTC/instância única; nada disso está no workspace.
3. ADR-0003 propõe TOML de configuração e cache de capas; só o SQLite e o cache de áudio existem.
4. A UI mantém fila e busca no YouTube; o FTS local e `settings` do schema ficam sem uso.
5. Desktop baixa a faixa inteira; mobile faz streaming direto pela URL do InnerTube - dois caminhos de áudio distintos, sem código compartilhado além da resolução de metadados/stream no crate YouTube.
6. Opus/WebM é o limite comum: rejeitado no desktop (`ensure_supported`) e evitado na seleção do InnerTube, mas ainda contornável em Ogg e por fallback do yt-dlp.
