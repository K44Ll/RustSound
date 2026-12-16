# Revisor 09 - Banco e Persistência (Round 3)

Escopo: `crates/rustsound-db/` (lib.rs, migrations), uso em `crates/rustsound-app/src/main.rs` e
`crates/rustsound-ui/src/lib.rs`, após `7c03ae3`. Somente leitura; nenhum `cargo` executado.

## Verificação dos fixes

- **R2-DB-02 (busy_timeout)**: corrigido em `lib.rs:61-62` — `busy_timeout` agora vem antes de
  `journal_mode`. O teste de regressão segue aberto (R2-DB-03). Interação nova em R3-DB-02.
- **Sessão tolerante (parte do R2-DB-04)**: corrigido em `lib.rs:313-321` — id de fila e `current`
  inválidos são descartados sem derrubar a sessão inteira. R2-DB-01 (leitura não atômica) segue aberto.
- Observação: `7c03ae3` não altera `crates/rustsound-db`; os fixes de banco vieram em `8d900fd`.

## Achados novos

| id | severidade | arquivo:linha | problema | evidência | correção |
|---|---|---|---|---|---|
| R3-DB-01 | Média | crates/rustsound-db/src/lib.rs:319-323; crates/rustsound-app/src/main.rs:306-309 | Cursor restaurado não distingue vídeo repetido na fila | A sessão guarda só `current_video_id` (`lib.rs:33`), mas repetição é legítima (`0002_session.sql:10`; teste `session_roundtrips` usa "a","b","a" em `lib.rs:471-475`). `restore_queue` usa `position(...)`, que devolve a primeira ocorrência: se o cursor estava na segunda "a", restaura na primeira e "Próxima" segue a ordem errada | Persistir também o índice do cursor (`session.current_position`) e selecioná-lo no restore quando ainda for válido |
| R3-DB-02 | Baixa | crates/rustsound-db/src/lib.rs:62; crates/rustsound-ui/src/lib.rs:611-618 | `busy_timeout` (5 s) é maior que o prazo de encerramento (2 s) | Com outra instância segurando o lock de escrita, `save_session` no controlador pode esperar até 5 s; a UI desiste em 2 s e o processo encerra com a thread no meio da gravação. O WAL recupera o banco, mas a sessão é perdida em silêncio | Alinhar os prazos (deadline ≥ busy_timeout) ou reduzir o busy_timeout no caminho de saída; idealmente reagir a `SessionSaved`/`Event::Failed` |
| R3-DB-03 | Baixa | crates/rustsound-db/migrations/0001_init.sql:28-34; crates/rustsound-db/src/lib.rs:146-161 | `history` cresce sem limite e não tem leitor | `record_play` insere uma linha por reprodução; `grep -rn history crates/` só encontra o crate db — nada lê nem apaga, e `history_played_at` é mantido à toa | Retenção (apagar os mais antigos ao inserir) ou remover a escrita/tabela até existir um leitor |
| R3-DB-04 | Baixa | crates/rustsound-app/src/main.rs:155-160 | Upsert dos resultados de busca sem transação | Cada `upsert_track` é uma transação implícita própria: N resultados = N commits/fsync na thread do controlador antes de enviar `SearchResults` | `Database::upsert_tracks(&[Track])` usando uma única transação |
| R3-DB-05 | Baixa | crates/rustsound-db/src/lib.rs:313-322; crates/rustsound-ui/src/lib.rs:579 | Sessão inválida não é observada nem reparada | O fix tolerante descarta ids sem log; se nada válido sobra, `load_session` devolve `Some(vazio)`, a UI restaura vazio e `on_exit` retorna cedo, deixando a sessão corrompida para sempre. Não há teste com ids inválidos gravados no banco | `warn` com a contagem descartada; apagar a sessão quando nada válido restar; teste gravando ids inválidos via SQL |
| R3-DB-06 | Info | crates/rustsound-db/migrations/0001_init.sql:1 | `PRAGMA foreign_keys = ON` é no-op dentro da migração | `migrate` abre transação IMMEDIATE (`lib.rs:74-76`) e o pragma de FK é no-op dentro de transação; hoje só funciona porque `from_connection:64` já o aplicou antes | Remover o pragma do SQL de migração (ou documentar que é decorativo) |

## Avaliado sem achado novo

- Ordem `busy_timeout` → `journal_mode` → `foreign_keys` → `trusted_schema` correta em `lib.rs:61-65`.
- `save_session` continua atômico (delete + inserts + commit); falha no meio preserva a sessão antiga.
- `load_session` não propaga mais erro de id inválido; `video_id?` só propaga erro de linha.
- `upsert_track` com `ON CONFLICT DO UPDATE` continua mantendo o índice FTS pelos triggers de UPDATE.
- `fts_query` continua parametrizado e neutraliza entrada hostil; busca usa `MATCH ?1` e `LIMIT ?2`.
- Migração atômica com `user_version` na mesma transação; `UnsupportedSchema` continua correta.
