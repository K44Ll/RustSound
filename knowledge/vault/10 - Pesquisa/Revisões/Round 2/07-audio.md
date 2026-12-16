# Revisão 07 - Motor de áudio (Round 2)

- **Escopo**: `crates/rustsound-audio/`, uso em `crates/rustsound-ui/src/lib.rs`, testes de UI e `crates/rustsound-app/src/main.rs`.
- **Modo**: somente leitura.
- **Estado revisado**: commit `8d900fd` + alterações não commitadas em `crates/rustsound-ui/src/lib.rs` (lido em 2026-12-16 02:22 UTC). O arquivo estava sendo editado por outro agente; números de linha podem mudar.
- **Referências**: Round 1 `07-audio.md`, `rodio-0.23.0` no registry, ADR-0002, `Reprodução.md`.
- Legenda: **[errado]** = implementado de forma incorreta; **[falta]** = não implementado.

## Achados novos

| id | severidade | arquivo:linha | problema | evidência | correção |
|---|---|---|---|---|---|
| R2-A-01 | **média** | `crates/rustsound-ui/src/lib.rs:146-150`, `:332-337`, `:343-347`, `:432-436` | **[errado]** `preparing: bool` (WIP não commitado) não é um token de intenção confiável. (a) "▶ Tocar" ignora `preparing`: após o auto-advance, `playing=false`, `preparing=true`, `now_playing` ainda é a faixa antiga e `is_finished()` é `true`, então o clique reenvia `PreparePlayback` da faixa **antiga**, já não mais `queue.current()`; duas preparações competem e a última vence, pulando a faixa enfileirada. (b) `stop()` não zera `preparing`, então o `PlaybackReady` pendente inicia a faixa "parada" e o guard `!preparing` bloqueia o auto-advance enquanto isso. (c) qualquer `Failed` (ex.: playlist) zera `preparing` de um prepare alheio. | `play()` seta `preparing = true` (`:148`); Tocar só testa `is_finished()` (`:332`); `stop()` não toca no flag (`:343-347`); `PlaybackReady`/`Failed` desligam o flag (`:163`, `:171`, `:215`); o cursor já avançou antes de `play(next)` (`:433-436`). Raiz mais profunda: BE-05 (sem id de correlação). | Usar id de requisição/geração (BE-05) em vez de um bool; no mínimo checar `preparing` no Tocar, usar `queue.current()` e resetar `preparing` em `stop()`. |
| R2-A-02 | baixa | `crates/rustsound-audio/src/lib.rs:52`, `:69`, `:59-61` | **[errado]** Corte abrupto sem fade ao trocar de faixa, parar ou pausar: o source é pulado/desligado no meio da amostra, gerando clique/pop audível (distinto do clique de volume de A-06). | `clear()` → `to_clear` → `Skippable::next` devolve `None` imediatamente (`rodio/src/source/skippable.rs:59-65`); `pause()` faz `Pausable` devolver `0.0` no próximo sample (`rodio/src/source/pausable.rs:85-97`); o rodio oferece `fadein`/`fadeout` (`rodio/src/source/fadein.rs:8`, `fadeout.rs:8`) e o adaptador não usa nenhum. | Fade-out curto (5-10 ms) antes de `clear()`/`pause()` e fade-in ao iniciar, na thread de áudio. |
| R2-A-03 | **média** | `crates/rustsound-ui/tests/playback.rs:41-66`, `crates/rustsound-ui/tests/support/mod.rs:78-101` | **[falta]** Nenhum teste de regressão cobre o comportamento recém-corrigido. O teste de `Failed` roda sem nenhuma faixa tocando e afirma `!is_playing()`: ele passaria mesmo se `self.playing = false` voltasse ao handler. `preparing`, Tocar durante prepare, e o ramo `Err` de `play_file` também não têm teste. | `playback.rs:59` (`assert!(!is_playing())` sem iniciar reprodução antes); `FakeAudio::play_file` sempre retorna `Ok` (`support/mod.rs:78-81`). | Teste que toca uma faixa (PlaybackReady), envia `Failed` e exige `is_playing() == true` e nenhuma chamada `Pause`/`Stop`; `FakeAudio` com falha configurável; teste de Tocar durante prepare. |
| R2-A-04 | baixa | `crates/rustsound-audio/src/lib.rs:81-83` | **[errado]** `position()` fica obsoleto fora da reprodução: o valor da faixa anterior permanece ao fim natural (ou após stop com fila vazia) e só é sobrescrito no primeiro tick da próxima fonte. Quando A-07/A11Y-06 ligarem a barra de progresso, ela mostrará o tempo da faixa anterior durante o intervalo de download. | `rodio/src/player.rs:340` (`get_pos` lê `controls.position`), atualizado só no `periodic_access` e zerado apenas no caminho de `to_clear` (`player.rs:148-181`); com `sound_count == 0` o novo guard `if !self.player.empty()` nem chama `clear()`. | Zerar a posição no fim da faixa/`PlaybackReady`/`stop` e documentar que `position()` só é válido durante a reprodução. |
| R2-A-05 | baixa | `crates/rustsound-ui/src/lib.rs:475-480`; `crates/rustsound-app/src/main.rs:288-295` | **[errado]** O `current` salvo agora é `now_playing`, mas ele pode não pertencer à `queue` salva: clicar numa faixa da busca não faz `queue.select` (F-07/UX-04). Na restauração, `restore_queue` procura o id na fila, não acha e o cursor volta a `None`, perdendo a retomada. | `current = now_playing.or(queue.current())` (`:476-480`); `position(|track| &track.video_id == current)` em `main.rs:293`. | Salvar o cursor da fila coerente com a fila, ou selecionar a faixa na fila ao tocá-la (F-07). |

## Verificado sem achado novo

- **Regressão no adaptador**: só há a mudança do guard `if !self.player.empty()` (`8d900fd`, `lib.rs:50-53`, `:67-70`). O guard é seguro e reduz bloqueios quando não há fonte; **A-01 continua aberto** quando há fonte e o callback parou (device perdido/suspensão).
- **Device perdido/hot-plug**: nenhum tratamento novo; A-05/F-18 seguem abertos.
- **Decode no frame/callback**: A-02/A-11 seguem abertos.
- **Volume**: a aplicação inicial foi corrigida no WIP (`ui/lib.rs:90`); rampa/curva e faixa de valores seguem em A-06.
- **Seek**: A-07 segue aberto.
- **Estado playing**: A-09/BE-10/BE-17/UX-05 seguem abertos (não repetidos aqui).
- **Erros engolidos**: A-04 segue aberto.
- **Testes do motor**: A-08 segue aberto.
