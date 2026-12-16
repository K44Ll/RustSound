---
type: arquitetura
status: proposta
updated: 2026-12-16
tags:
  - rustsound
  - arquitetura
  - estado
---
# Gerenciamento de Estado

## Regra
Cada dado tem **um dono**. A UI mantém cópia de exibição, nunca a verdade.

## Donos da verdade
| Estado | Dono | Como a UI obtém |
|---|---|---|
| Reprodução (faixa, posição, play/pause, volume) | rs-audio | Eventos + snapshot periódico |
| Fila (ordem, shuffle, repeat) | rs-audio (ordem efetiva); intenção do usuário via UI | Evento StateChanged |
| Biblioteca (faixas, álbuns, artistas) | SQLite via rs-library | Consultas paginadas + eventos de indexação |
| Playlists | SQLite via rs-library | Consulta + eventos |
| Configurações | arquivo TOML (rs-library/settings) | Carregado no start; salvo com debounce |
| Navegação, seleção, modais, busca em edição | UI | Estado local da tela |
| Posição/tamanho da janela | UI/settings próprio | Restaurado no start |

## Estado local vs global
- Global mínimo: `AppState` com handles de serviços, configurações e eventos do frame.
- Por tela: `LibraryViewState`, `QueueViewState`, `SettingsState` - structs explícitas, sem singleton estático.
- Nada de `static mut`; `OnceLock` apenas para constantes de processo.

## Padrões em Rust
- Dados compartilhados entre threads: apenas `Arc<Atomic*>` (parâmetros), canais e snapshots imutáveis (`Arc<str>`, `Arc<[T]>`).
- Caches de UI: `HashMap<Id, Arc<Row>>` local, descartado ao trocar de tela.
- Seleções por ID estável (u64/UUID), nunca por índice em lista filtrada.

## Persistência do estado da sessão
- Salvar: faixa atual, posição (a cada ~5 s e ao sair), fila, shuffle/repeat, volume, seção aberta, geometria da janela.
- Restaurar sem iniciar reprodução automática (política de produto: abrir pausado na faixa).
- Escrita atômica (arquivo temporário + rename) para configurações.

## Erros
- Estado inválido é representado (`Option<NowPlaying>`, `PlaybackState::Stopped`), nunca com sentinelas.
- Falha ao carregar configuração: usar padrões, registrar, avisar uma vez.
