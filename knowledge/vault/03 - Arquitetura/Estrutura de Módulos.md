---
type: arquitetura
status: proposta
updated: 2026-12-16
tags:
  - rustsound
  - arquitetura
  - workspace
---
# Estrutura de Módulos

## Workspace proposto (6 membros)
    RustSound/
    ├── Cargo.toml            # [workspace] shared deps, lints
    ├── rust-toolchain.toml
    ├── crates/
    │   ├── rs-core/          # domínio, IDs, eventos, comandos, erros comuns
    │   ├── rs-audio/         # motor de áudio (cpal, symphonia, rubato)
    │   ├── rs-library/       # varredura, indexação, consultas, playlists
    │   │   └── src/storage/  # SQLite + configurações (split depois se crescer)
    │   ├── rs-ui/            # egui: tema, componentes, telas
    │   └── rs-platform/      # Windows: bandeja, SMTC, instância única, atalhos
    └── src/main.rs           # binário: composição e app shell

## Fronteiras
| Crate | Pode depender de | Não pode depender de |
|---|---|---|
| rs-core | std, serde, thiserror | GUI, SQLite, cpal, windows |
| rs-audio | rs-core, cpal, symphonia, rubato, rtrb | egui, rusqlite, windows (exceto via rs-platform se necessário) |
| rs-library | rs-core, rusqlite, lofty, walkdir, rayon, notify | egui, cpal |
| rs-ui | rs-core, egui/eframe | rusqlite, cpal |
| rs-platform | rs-core, windows, tray-icon, global-hotkey | egui (idealmente), rusqlite |
| binário | todas | - |

## Por que separar
- Impede dependências cruzadas acidentais e permite testes sem GUI/áudio.
- Permite evolução para Linux sem tocar no núcleo.
- Mantém tempos de compilação e revisão por área.

## Por que não mais granular
Não criar crates para "playback" e "queue" separados de rs-audio no MVP: são módulos internos coesos. Dividir só quando houver dor real (compile time, fronteira de teste, equipe).

## Módulos internos previstos
- rs-audio: engine, decoder, queue, mixer, device, events.
- rs-library: scan, indexer, query, playlist, storage, settings.
- rs-ui: theme, widgets, screens, state, shortcuts.
- rs-platform: tray, smtc, single_instance, hotkeys.

## Lints e padrões
- `unsafe` proibido por padrão nos crates próprios; exceções documentadas.
- Clippy pedantic apenas como revisão, não como bloqueio total.
- MSRV definida em rust-toolchain.toml e verificada no CI.
