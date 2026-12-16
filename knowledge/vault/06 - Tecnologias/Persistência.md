---
type: tecnologia
status: proposta
updated: 2026-12-16
tags:
  - rustsound
  - persistencia
  - sqlite
---
# Persistência

## Decisão proposta ([[ADR-0003 - Persistência]])
- **SQLite** (rusqlite 0.44, feature bundled) para biblioteca, playlists e histórico.
- **TOML** para configurações do usuário; **cache em disco** para capas.
- Local: `%LOCALAPPDATA%\RustSound\` (config.toml, library.db, cache/covers/).

## Por que SQLite
- Consultas por artista/álbum/busca com índices e FTS5.
- Transações, WAL, recuperação e ferramentas de integridade.
- Maturidade e onipresença no desktop; bundled evita depender da versão do sistema.
- Alternativas: redb (sem SQL), sqlx (async), arquivos JSON (não escala). Ver [[Comparações]].

## Esquema inicial (proposta)
    schema_version(user_version)
    folders(id, path, added_at)
    tracks(id INTEGER PK, path TEXT UNIQUE, folder_id, mtime, size,
           title, artist, album_artist, album, track_no, disc_no, year, genre,
           duration_ms, sample_rate, channels, bitrate, codec, cover_id,
           added_at, last_seen_scan)
    albums(id, artist, name, cover_id, year)  -- derivado
    artists(id, name)                         -- derivado
    playlists(id, name, created_at, updated_at)
    playlist_items(playlist_id, track_id, position)
    play_history(track_id, played_at, position_ms)
    cover_cache(hash, width, height, file_path)
    scan_runs(id, started_at, finished_at, status, files_seen, errors)

Índices: tracks(artist), tracks(album), tracks(path), playlist_items(playlist_id, position); FTS5 opcional para busca (avaliar vs LIKE em 100k).

## Regras
- WAL + busy_timeout; um escritor ([[Concorrência]]).
- Migrações versionadas com `user_version`; testadas com banco antigo.
- Escrita em lotes dentro de transação durante o scan.
- Verificação de integridade na abertura (rápida) e completa sob demanda.
- Corrupção: renomear o banco, reconstruir a partir das pastas, informar o usuário.
- Backup exportável (copiar DB + config) no pós-MVP.

## Configurações (TOML)
Tema, pastas, dispositivo de áudio, atalhos, posição/tamanho da janela, preferências de comportamento. Escrita atômica (tmp + rename); validação com serde e padrões em caso de erro.

## Histórico
Últimas reproduções limitadas (ex.: manter N=10.000) com poda periódica; privacidade local ([[Privacidade]]).
