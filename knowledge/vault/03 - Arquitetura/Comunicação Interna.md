---
type: arquitetura
status: proposta
updated: 2026-12-16
tags:
  - rustsound
  - arquitetura
  - canais
---
# Comunicação Interna

## Modelo: comandos e eventos com enums tipados
UI → serviços por **comandos**; serviços → UI por **eventos**. Sem referências compartilhadas mutáveis entre camadas.

    enum AppCommand { Playback(PlayerCommand), Library(LibraryCommand), Settings(SettingsCommand), Platform(PlatformCommand) }
    enum AppEvent   { Playback(AudioEvent), Library(LibraryEvent), Platform(PlatformEvent), Settings(SettingsEvent) }

## Canais
- `crossbeam-channel` (bounded) entre UI e serviços; `Sender`/`Receiver` clonáveis.
- UI envia comandos sem bloquear (canal com capacidade; se cheio, é bug de UI → registrar e descartar com log).
- UI drena eventos no início de cada frame e pede repaint quando chegam (via `egui::Context::request_repaint`).
- Eventos de alta frequência (posição de reprodução) são **coalescidos**: o motor publica estado a cada ~200 ms e a UI lê um snapshot atômico; nunca um evento por amostra.

## Realtime: canais sem bloqueio para o áudio
- Parâmetros contínuos (volume, mute) via `Arc<AtomicU32/AtomicBool>` com conversão f32↔bits.
- Amostras decodificadas via ring buffer SPSC (`rtrb`): decode/prefetch (produtor) → callback cpal (consumidor).
- Comandos estruturais (play/pause/seek/trocar faixa) via `crossbeam` com `try_recv` no callback ou processados por uma thread de controle - nunca bloqueio no callback.

## Contratos principais
| De | Para | Mensagens |
|---|---|---|
| UI | rs-audio | Play, Pause, Next, Prev, Seek(ms), SetVolume, SetMute, LoadQueue, Shuffle, Repeat |
| rs-audio | UI | StateChanged, TrackStarted, TrackEnded, Error, DeviceLost, Position(200 ms) |
| UI | rs-library | ScanFolder, Rescan, RemoveFolder, CancelScan, QueryTracks, CreatePlaylist, AddToPlaylist, ... |
| rs-library | UI | ScanStarted/Progress/Finished, IndexBatch, QueryResult(id, rows), PlaylistChanged, Error |

## Regras
- Toda requisição de consulta carrega um `id` de correlação para descartar respostas obsoletas.
- Erros são valores (enum com contexto), não panics.
- Desligamento ordenado: sinal de cancelamento → join de threads → flush do banco.
- Nenhum tipo da infraestrutura (rusqlite, cpal, windows) vaza para rs-core ou rs-ui.
