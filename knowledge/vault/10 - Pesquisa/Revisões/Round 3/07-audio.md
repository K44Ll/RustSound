# Revisão 07 - Motor de áudio (Round 3)

- **Escopo**: `crates/rustsound-audio/`, uso em `crates/rustsound-ui/src/lib.rs`, testes de UI e `crates/rustsound-app/src/main.rs`.
- **Modo**: somente leitura (nenhum `cargo` executado nesta rodada).
- **Estado revisado**: `7c03ae3` (HEAD), lido em 2026-12-16. Fixes de áudio vêm de `efd5654` (preparação única/sessão) e `7c03ae3` (fade-in).
- **Referências**: Round 2 `07-audio.md`, Round 1 `07-audio.md`, `rodio-0.23.0` no registry.
- Legenda: **[errado]** = implementado de forma incorreta; **[falta]** = não implementado.

## Achados novos

| id | severidade | arquivo:linha | problema | evidência | correção |
|---|---|---|---|---|---|
| R3-A-01 | **média** | `crates/rustsound-ui/src/lib.rs:148-157`, `:359-365`, `:460-466`, `:190-200`, `:335-347` | **[errado]** Regressão do fix de R2-A-01: `play()` agora retorna cedo quando `preparing`, mas os chamadores movem o cursor da fila **antes** de chamar `play()`. Com uma preparação em voo, o cursor aponta para uma faixa que nunca toca; ao terminar a faixa em voo, o auto-advance avança de novo e **pula** a faixa selecionada. O botão Tocar fica habilitado durante o prepare mas não faz nada, sem feedback. | "Próxima": `queue.advance()` e depois `self.play(next)` (`:362-364`); clique na lista: `queue.select(index)` e depois `play(track)` (`:463-464`); `PlaylistLoaded`: `set_items` + `play(first)` (`:194-197`); guard em `:151-153`; Tocar usa `now_playing` (`:345`). | Fazer `play()` devolver `bool`/`Result` e só mutar o cursor em caso de sucesso, ou guardar a intenção (um único pedido) com id de correlação (BE-05); desabilitar Próxima/Tocar enquanto `preparing`. |
| R3-A-02 | **média** | `crates/rustsound-ui/src/lib.rs:353-358`, `:168-181`, `:339-351` | **[errado]** R2-A-01(b) não foi fechado: Parar zera `preparing`, mas não cancela o `PreparePlayback` em voo. Quando o `PlaybackReady` chega, o handler toca o arquivo incondicionalmente e marca `playing = true` — a faixa "parada" começa a tocar. Pausar durante o prepare pausa a faixa antiga e, em seguida, a nova inicia e sobrescreve `playing`. | Botão Parar só chama `audio.stop()` e reseta flags (`:353-358`); `Event::PlaybackReady` chama `play_file` sem checar geração/pedido (`:168-174`); Pausar em `:339-341`. | Id de geração/pedido no `PlaybackReady` e descartar os obsoletos (BE-05); ou guardar a faixa preparada e ignorá-la após Parar. |
| R3-A-03 | baixa | `crates/rustsound-ui/src/lib.rs:335-347`, `:219-224`, `:544-549` | **[errado]** R2-A-01(a) só foi parcialmente coberto: após um `Failed` (ex.: download da faixa do auto-advance falhou), `preparing` volta a `false`, mas `now_playing` continua sendo a faixa antiga enquanto `queue.current()` é a nova. Clicar Tocar prepara a **antiga**; quando ela termina, o auto-advance pula a faixa que estava no cursor. | Tocar usa `self.now_playing.clone()` (`:345`); `Failed` só zera `preparing` (`:222`); auto-advance parte do cursor (`:546`). | Tocar deve preferir `queue.current()` quando houver cursor, ou ressincronizar `now_playing`/cursor após falha de prepare. |
| R3-A-04 | baixa | `crates/rustsound-ui/src/lib.rs:131-137`, `:148-157`, `:544-549` | **[errado]** Novo: se `send` falha (thread do controller morta), `play()` já marcou `preparing = true` e nenhum evento virá para limpá-lo. Todas as reproduções seguintes são ignoradas e o auto-advance fica bloqueado para sempre; só Parar (que zera o flag) destrava. | `send` só escreve `status` em caso de erro (`:134-135`); `preparing` é limpo apenas em PlaybackReady/Failed/Parar (`:170`, `:178`, `:222`, `:356`); guard `!self.preparing` no auto-advance (`:544`). | Marcar `preparing` apenas quando `send` retorna `Ok` (ou devolver `Result` de `send` e resetar no erro). |

## Fixes do Round 2 verificados

- **R2-A-01** (`efd5654`): guard de preparação única implementado, mas incompleto/regressivo — ver R3-A-01, R3-A-02 e R3-A-03. O ramo (c) (qualquer `Failed` zera `preparing` de um prepare alheio) continua aberto; raiz em BE-05 (sem id de correlação).
- **R2-A-02** (`7c03ae3`): fade-in de 40 ms implementado em `rustsound-audio/src/lib.rs:54-56` (rampa linear do rodio, correta, sem custo por amostra relevante). O fade-out antes de `clear()`/`pause()` **não** foi implementado, então R2-A-02 permanece aberto (não repetido).
- **R2-A-05** (`efd5654`): corrigido. `on_exit` anexa `current` à fila salva se ausente (`ui/lib.rs:593-599`) e `restore_queue` acha o índice (`main.rs:306-309`). Ressalva menor: a ordem da fila muda (faixa vai para o fim) e ids duplicados restauram a primeira ocorrência.
- **R2-A-03** (`falta`): segue não implementado. `crates/rustsound-ui/tests/playback.rs` não tem teste de `preparing`, de Tocar durante prepare nem de falha de `play_file`; `FakeAudio::play_file` sempre retorna `Ok` (`tests/support/mod.rs:78-81`).
- **R2-A-04** (`falta`): segue não implementado; `position()` continua sem uso em `crates/`.

## Verificado sem achado novo

- **Fade-in**: o `FadeIn` do rodio só multiplica o ganho por uma rampa linear; não aloca por amostra nem altera `channels`/`sample_rate`. Não introduz regressão no callback.
- **Guard `if !self.player.empty()`**: inalterado desde o Round 2; A-01 continua aberto quando há fonte e o callback parou.
- **Sessão**: volume restaurado é aplicado ao motor (`ui/lib.rs:206-207`); não há regressão no caminho de restauração.
- **Device perdido, decode no callback, volume/curva, seek, erros engolidos, testes do motor**: A-05, A-02/A-11, A-06, A-07, A-04, A-08 seguem abertos (não repetidos).
