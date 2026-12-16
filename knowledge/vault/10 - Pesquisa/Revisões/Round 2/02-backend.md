# Revisão 02 — Back-end / Controlador — Rodada 2 (somente leitura)

Escopo: verificação de BE-01 e BE-09 e busca de problemas novos no caminho do controlador: `crates/rustsound-app/src/main.rs`, `crates/rustsound-ui/src/lib.rs` (consumo do controlador), `crates/rustsound-audio/src/lib.rs`, `crates/rustsound-youtube/src/ytdlp.rs`, `crates/rustsound-core/src/`, `crates/rustsound-db/src/lib.rs`. A integração Windows (`agent/win`) está fora do escopo.

## Verificação dos fixes

- **BE-01 — corrigido (parcial).** `main.rs:32-40` cria `data_dir` e `cache_dir` antes do spawn do controlador (`46-49`) e de `Database::open` (`91`). Resíduo: se `create_dir_all` falhar só há `warn!` (`38`) e o app segue com `db = None`, que responde sucesso falso; isso já é o BE-04 da Rodada 1, não reabro.
- **BE-09 — corrigido no ponto principal.** `ui/lib.rs:202-206` não zera mais `playing` em `Event::Failed`. Porém o caminho irmão `PlaybackReady` com erro continua zerando (R2-BE-02) e o teste de regressão não reproduz o bug (R2-BE-03).

## Achados novos

| id | severidade | arquivo:linha | problema |
|---|---|---|---|
| R2-BE-01 | Alta | crates/rustsound-youtube/src/ytdlp.rs:43-89 (via main.rs:132-159) | Espera o filho terminar antes de drenar `stdout`/`stderr`; saída grande enche o pipe e o controlador mata um yt-dlp saudável após 300 s. |
| R2-BE-02 | Média | crates/rustsound-ui/src/lib.rs:155-164 + crates/rustsound-audio/src/lib.rs:46-52 | `PlaybackReady` com erro zera `playing` mesmo com a faixa anterior tocando (espelho do BE-09 não coberto pelo fix). |
| R2-BE-03 | Baixa | crates/rustsound-ui/tests/playback.rs:42-59 | O teste que deveria cobrir BE-09 não toca nada antes do `Failed`; passaria com o código antigo. |
| R2-BE-04 | Baixa | crates/rustsound-app/src/main.rs:133-136, 156-159 | Erro real de descoberta do gateway é substituído por `ToolNotFound`, induzindo o usuário a "instalar o yt-dlp". |

### R2-BE-01 — Deadlock no pipe anula o timeout do yt-dlp

- **Severidade:** Alta.
- **Arquivo:linha:** `crates/rustsound-youtube/src/ytdlp.rs:43-89` (uso em `main.rs:132-159`).
- **Problema:** `ProcessRunner::run` configura `stdout(Stdio::piped())` e `stderr(Stdio::piped())` (`47-48`) e só lê os pipes depois que o filho sai (`74-83`). Se o filho escrever mais que a capacidade do pipe (64 KiB no Linux), ele bloqueia no `write`, nunca sai, e o loop `try_wait` (`56-72`) expira em 300 s: o processo é morto e o usuário recebe `Network("yt-dlp excedeu 300 s")` de uma execução que estava saudável.
- **Evidência:** `--dump-single-json` da busca (`ytdlp.rs:190-204`) devolve JSON de até 25 entradas com título, duração, thumbnails etc.; isso chega facilmente à ordem de 64 KiB e cresce com a query. O mesmo vale para qualquer stderr volumoso. O timeout de 300 s (correção YT-04/S-05) não protege contra isso: ele é o sintoma, não a causa.
- **Correção:** drenar os pipes concorrentemente com a espera. Opções: `child.wait_with_output()` com um watchdog que mata o filho no timeout, ou duas threads de leitura (`stdout`/`stderr`) e `join` após `try_wait`/`kill`. Adicionar teste com um runner que produz > 64 KiB antes de sair.

### R2-BE-02 — Falha ao abrir a próxima faixa para o áudio que já toca

- **Severidade:** Média.
- **Arquivo:linha:** `crates/rustsound-ui/src/lib.rs:155-164` + `crates/rustsound-audio/src/lib.rs:46-52`.
- **Problema:** `RodioAudio::play_file` abre e decodifica o arquivo novo antes de `player.clear()` (`audio/lib.rs:46-51`): se falhar, a faixa anterior continua tocando intacta. Mesmo assim, a UI faz `self.playing = false` (`ui/lib.rs:163`) ao receber o erro. Efeitos: o auto-advance (`ui/lib.rs:390-395`) para de funcionar, o botão passa a mostrar "▶ Tocar" e, se clicado, chama `audio.resume()` (`ui/lib.rs:316-322`) sobre um player que já está tocando.
- **Evidência:** é o mesmo padrão do BE-09, mas em outro ramo. `FakeAudio::play_file` (`tests/support/mod.rs:80-83`) sempre retorna `Ok`, então o ramo nunca é exercitado por teste.
- **Correção:** não mutar o estado de transporte em erro de `PlaybackReady` sem consultar o motor real (`is_finished`/`position`), ou devolver no erro se a reprodução anterior continua. Cobrir com um `FakeAudio` configurável para falhar.

### R2-BE-03 — Teste de regressão do BE-09 não o reproduz

- **Severidade:** Baixa.
- **Arquivo:linha:** `crates/rustsound-ui/tests/playback.rs:42-59`.
- **Problema:** o teste envia `Event::Failed` sem nunca iniciar reprodução; `is_playing()` já é `false`, então `assert!(!...is_playing())` (`59`) passa tanto com o código antigo quanto com o corrigido.
- **Evidência:** não há `Event::PlaybackReady` no teste (compare com `playback.rs:12-39`), e `test_app` inicia com `playing = false` (`ui/lib.rs:78`).
- **Correção:** primeiro enviar `PlaybackReady` e afirmar `is_playing()`, depois `Failed` de outro contexto e afirmar que continua `true`; incluir também o caso de `PlaybackReady` com erro (R2-BE-02).

### R2-BE-04 — Erro de descoberta do gateway vira "yt-dlp não encontrado"

- **Severidade:** Baixa.
- **Arquivo:linha:** `crates/rustsound-app/src/main.rs:133-136, 156-159`.
- **Problema:** `Controller.gateway` é `Result<YtDlpGateway, YouTubeError>`, mas `search` e `prepare_playback` descartam o erro guardado (`Err(_) => Err(YouTubeError::ToolNotFound)`). Se `RUSTSOUND_YTDLP` aponta para um binário inválido/sem permissão, ou a descoberta falha por outro motivo, a mensagem exibida manda instalar o yt-dlp.
- **Evidência:** `YtDlpGateway::discover()` (`ytdlp.rs:111-119`) propaga o erro de `locate_ytdlp`, e ele é perdido em `main.rs:135` e `main.rs:158`.
- **Correção:** guardar o erro de descoberta (ou uma mensagem já formatada) no `Controller` e reutilizá-lo ao falhar; `YouTubeError` não é `Clone`, então uma `String` de contexto é o caminho mais simples.

## Áreas verificadas sem achado novo

Ordem de criação de diretórios, direção dos canais, um evento por comando (todas as variantes de `Command` respondem), restauração de sessão e posse única da conexão SQLite pelo controlador estão corretas. O que resta nessas áreas (timeout de 300 s bloqueando o controlador, canais ilimitados, banco ausente como sucesso, eventos sem correlação, `pending` preso, thread sem shutdown ordenado, upsert sem transação, instância única) já está aberto na Rodada 1 como BE-02/03/04/05/06/08/11/13/15/16/18.
