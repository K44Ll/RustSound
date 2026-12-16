# Revisor 09 - Banco e Persistência (Round 2)

Escopo: `crates/rustsound-db/src/lib.rs`, `migrations/0001_init.sql`, `0002_session.sql`,
uso em `crates/rustsound-app/src/main.rs` e `crates/rustsound-ui/src/lib.rs`, após `a062bcf`.
Somente leitura; nenhum `cargo` executado para não disputar `target/` com outros agentes.

## Verificação dos fixes da Round 1

- **DB-01**: parcial. `data_dir` agora é criado (`main.rs:36-40`), mas erro de criação só gera
  `warn` e falha de `Database::open` continua virando `db: None` com `tracing::error!`
  (`main.rs:91-97`); a segunda metade do DB-01 segue aberta.
- **DB-02**: corrigido. `transaction_with_behavior(Immediate)` toma o lock de escrita antes de
  ler `user_version` (`lib.rs:73-89`) e `busy_timeout` já está ativo; falta teste de regressão
  (ver R2-DB-03).
- **DB-04**: parcial. A guarda de fila vazia no `on_exit` foi adicionada, mas ele ainda salva
  fila vazia quando `now_playing` é `Some` (R2-DB-05) e `load_session` continua abortando no
  primeiro id inválido e falhando em volume NULL/NaN (`lib.rs:313,301`); o restante do DB-04
  permanece aberto como na Round 1.

## Achados novos

| id | severidade | arquivo:linha | problema | evidência | correção |
|---|---|---|---|---|---|
| R2-DB-01 | Média | crates/rustsound-db/src/lib.rs:296-314 | Leitura da sessão não é atômica | A linha de `session` é lida com `query_row` e a fila depois com `prepare/query_map`, em duas transações implícitas; `save_session` grava as duas juntas (`lib.rs:266-287`). Com duas instâncias — premissa aceita pelo fix do DB-02 — o leitor pode casar `volume`/`current` do commit N com a fila do commit N+1, restaurando cursor fora da fila | Ler as duas tabelas numa única transação deferred (`conn.unchecked_transaction()`) ou num só SELECT com LEFT JOIN |
| R2-DB-02 | Baixa | crates/rustsound-db/src/lib.rs:60-64 | `busy_timeout` é aplicado depois de `journal_mode` | `journal_mode=WAL` vem primeiro; na primeira abertura (troca de journal) o pragma precisa de lock exclusivo e, com outra instância escrevendo, devolve SQLITE_BUSY imediatamente (timeout ainda 0), fazendo `Database::open` falhar e o app seguir com `db=None` | Aplicar `busy_timeout` antes de `journal_mode` (e demais pragmas) |
| R2-DB-03 | Média | crates/rustsound-db/src/lib.rs:380-388 | Fix de concorrência sem teste de regressão | `migrations_are_idempotent` abre in-memory e descarta, depois abre o arquivo duas vezes em sequência no mesmo processo; não há duas conexões concorrentes nem diretório aninhado inexistente para o DB-01. AGENTS.md regra 8 exige teste para mudança de comportamento | Teste com duas conexões/threads sobre o mesmo arquivo v1 migrando em paralelo, e teste de `Database::open` num subdiretório que ainda não existe |
| R2-DB-04 | Baixa | crates/rustsound-ui/src/lib.rs:451-453 | `on_exit` não encerra no evento de falha | `Ok(Event::SessionSaved) \| Err(_) => break; Ok(_) => {}`: `Event::Failed` cai no `Ok(_)` e o loop espera o deadline inteiro de 2 s antes de fechar, mesmo sabendo que a gravação falhou | Quebrar também em `Ok(Event::Failed { .. })` |
| R2-DB-05 | Baixa | crates/rustsound-ui/src/lib.rs:424-435 | Guarda de fila vazia pode ser contornada | `SearchResults` faz `queue.set_items(tracks.clone())` (`lib.rs:152`); uma busca sem resultados zera a fila enquanto `now_playing` continua `Some` (faixa tocando). O `on_exit` passa na guarda `queue.is_empty() && now_playing.is_none()` e salva fila vazia sobre a sessão anterior | Guardar só por `queue.is_empty()` ou inserir a faixa em reprodução na fila antes de salvar |
| R2-DB-06 | Baixa | crates/rustsound-app/src/main.rs:282-289 | N+1 consultas ao restaurar a sessão | Para cada `video_id` salvo, `db.track(video_id)` prepara e executa um SELECT próprio; uma fila de 10.000 itens (limite citado em Persistência.md) vira 10.000 idas ao SQLite na thread do controlador antes da UI receber `SessionRestored` | Uma consulta só: join de `session_queue` com `tracks` preservando `position`, ou carga em lote |

## Avaliado sem achado novo

- Migração segue atômica (`user_version` e DDL na mesma transação IMMEDIATE); rollback preserva o banco em caso de erro.
- `save_session` substitui a fila dentro de uma transação; falha no meio não apaga a sessão antiga.
- FTS continua parametrizado; `fts_query` neutraliza entrada hostil; triggers de INSERT/UPDATE/DELETE mantêm o índice externo por construção.
- `journal_mode=WAL`, `foreign_keys=ON`, `trusted_schema=OFF` e `session` com `CHECK (id = 1)` continuam aplicados na conexão.
