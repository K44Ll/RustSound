# Revisão 02 — Back-end / Controlador — Rodada 3 (somente leitura)

Escopo: verificação do commit `7c03ae3` (busca InnerTube no controlador, sessão, falhas) em `crates/rustsound-app/src/main.rs`, com apoio de `crates/rustsound-youtube/src/innertube.rs`, `ytdlp.rs` e do consumo em `crates/rustsound-ui/src/lib.rs`. A integração Windows (`agent/win`) está fora do escopo.

## Verificação dos fixes

- **R2-FN-01 (busca InnerTube no controlador) — ligada, corretamente.** `Controller` guarda `innertube: InnertubeSearch` (`main.rs:80,110`) e `search` tenta InnerTube antes do yt-dlp (`main.rs:143-152`). O invariante "um comando, um evento" foi preservado: os dois ramos terminam em `SearchResults` ou `Failed` (`main.rs:153-165`), e o upsert das faixas no banco continua. O restante do R2-FN-01 (busca local FTS5 não ligada à UI) permanece aberto e não é reaberto aqui.
- **Sessão e falhas:** `7c03ae3` não altera `load_session`/`save_session`/`restore_queue` nem o tratamento de `Event::Failed`; nenhuma regressão nova nesses caminhos foi encontrada. Os problemas já abertos (correlação de eventos, `preparing` compartilhado, espera de 2 s no fechamento, banco ausente como sucesso) continuam válidos e não são repetidos.

## Achados novos

| id | severidade | arquivo:linha | problema |
|---|---|---|---|
| R3-BE-01 | Média | crates/rustsound-app/src/main.rs:146-152 | O fallback roda o yt-dlp mesmo quando o InnerTube respondeu `Ok(empty)`, e o pior caso de bloqueio da thread do controlador passou a somar 20 s + 60 s (antes 60 s). |
| R3-BE-02 | Média | crates/rustsound-app/src/main.rs:149 | `gateway.search(...).or(other)` descarta o erro do yt-dlp: se o InnerTube devolveu `Ok(empty)`, a falha do gateway vira "0 resultado(s)" (sucesso falso); se ambos falham, só o erro do InnerTube aparece. |
| R3-BE-03 | Baixa | crates/rustsound-app/src/main.rs:88-97, 110 | Cookies (`RUSTSOUND_COOKIES`/`RUSTSOUND_COOKIES_FROM_BROWSER`) são aplicados só ao `YtDlpGateway`; o `InnertubeSearch`, novo caminho primário, não os usa, então em bot-check ele falha sempre e sempre paga o fallback. |
| R3-BE-04 | Baixa | crates/rustsound-app/src/main.rs:143-152 | A nova lógica de composição das duas buscas não tem teste; `main.rs` não tem módulo de testes e a matriz (ok/empty/err × ok/err) não é exercitada, contrariando a regra 8 do AGENTS. |

### R3-BE-01 — Dupla tentativa sequencial bloqueia o controlador por até 80 s

- **Severidade:** Média.
- **Arquivo:linha:** `crates/rustsound-app/src/main.rs:146-152` (timeouts em `innertube.rs:30` e `ytdlp.rs:46`; thread única em `main.rs:46-49`).
- **Problema:** `search` chama o InnerTube (timeout global de 20 s) e, em qualquer resultado que não seja não-vazio, chama o yt-dlp (timeout de processo de 60 s) na mesma thread que atende `PreparePlayback`, `SaveSession` etc. O pior caso passou de 60 s para ~80 s, e uma resposta vazia legítima (`Ok(empty)`) ainda dispara um subprocesso inteiro do yt-dlp sem necessidade. Isso agrava o bloqueio serial já aberto (BE-02 da Rodada 1) e a perda de sessão no fechamento (P-03/UI-17): `on_exit` espera só 2 s.
- **Evidência:** `InnertubeSearch::with_timeout(Duration::from_secs(20))` (`innertube.rs:30,52`); `SEARCH_TIMEOUT = 60 s` (`ytdlp.rs:46`); o guard do primeiro braço é `Ok(tracks) if !tracks.is_empty()` (`main.rs:147`), então `Ok(vec![])` cai no `match &self.gateway`; um único `mpsc::Receiver` é consumido em série por `Controller::run` (`main.rs:117-121`).
- **Correção:** Só cair para o yt-dlp em `Err(..)` (ou em erros específicos, como `InvalidOutput`), nunca em `Ok(empty)`; reduzir o timeout da pré-checagem InnerTube; e, de preferência, tirar a busca da thread do controlador (worker dedicado) para não atrasar comandos de reprodução/sessão.

### R3-BE-02 — `or` esconde a falha do yt-dlp e transforma erro em lista vazia

- **Severidade:** Média.
- **Arquivo:linha:** `crates/rustsound-app/src/main.rs:149`.
- **Problema:** `Result::or` devolve o segundo resultado quando o primeiro é `Err`. Assim: (a) InnerTube `Ok(empty)` + gateway `Err(e)` resulta em `Ok(empty)`, descartando `e` e exibindo "0 resultado(s) para …" como sucesso; (b) InnerTube `Err(e1)` + gateway `Err(e2)` resulta em `e1`, descartando o erro mais acionável do yt-dlp. É um efeito do novo combinador, distinto do R2-BE-04 (que tratava do erro de *descoberta* trocado por `ToolNotFound`).
- **Evidência:** o próprio comentário admite que o fallback existe para quando a resposta web muda (`main.rs:144-145`) — nesse cenário o InnerTube tende a devolver `Ok(empty)`; se o yt-dlp também falhar, o usuário vê lista vazia em vez de erro. `YouTubeError` varia de `ToolNotFound` a `Network`/`Process` (`gateway.rs:10-27`), e só um deles sobrevive ao `.or`.
- **Correção:** Trocar o `.or(other)` por um `match` explícito dos quatro casos; quando o fallback rodar, preferir o erro do gateway (ou concatenar os dois contextos) e nunca devolver `Ok(empty)` se o gateway falhou. Registrar ambos em `tracing::warn!`.

### R3-BE-03 — Cookies do escape hatch não chegam ao caminho primário (InnerTube)

- **Severidade:** Baixa.
- **Arquivo:linha:** `crates/rustsound-app/src/main.rs:88-97, 110`.
- **Problema:** `RUSTSOUND_COOKIES` / `RUSTSOUND_COOKIES_FROM_BROWSER` são lidos só na construção do `YtDlpGateway`. O `InnertubeSearch` é criado sem nenhum cookie (`main.rs:110`; `innertube.rs:44-64` não expõe API de cookies), então justamente no caso de bot-check o caminho primário falha e o app sempre paga a segunda tentativa.
- **Evidência:** `InnertubeSearch { agent: Agent }` sem campo de cookies; a configuração é aplicada em `Controller::new` apenas dentro do `map` do gateway (`main.rs:88-97`); README documenta as variáveis como escape hatch do YouTube.
- **Correção:** Aceitar cookie (ou `Cookie` header) no `InnertubeSearch` e reaproveitar a mesma configuração dos dois adapters, ou documentar explicitamente que o escape hatch vale só para o yt-dlp.

### R3-BE-04 — Composição das duas buscas sem teste

- **Severidade:** Baixa.
- **Arquivo:linha:** `crates/rustsound-app/src/main.rs:143-152`.
- **Problema:** A escolha entre InnerTube e yt-dlp é lógica nova e não trivial (inclusive os casos de erro do R3-BE-02), mas o binário não tem testes (`main.rs` não tem `mod tests`; só `cache.rs:64` tem). A regra 8 do AGENTS exige teste para mudança de comportamento, e um `cargo test --workspace` verde não cobre esse caminho.
- **Evidência:** não há teste que exercite `Controller::search`; `InnertubeSearch` também não tem teste ao vivo (já anotado no R2-YT-06).
- **Correção:** Extrair a decisão para uma função pura (ex.: `fn choose_search(inner: Result<Vec<Track>, YouTubeError>, gateway: Result<Vec<Track>, YouTubeError>) -> Result<Vec<Track>, YouTubeError>`) e testar as combinações, com atenção especial a `Ok(empty)` + `Err`.

## Áreas verificadas sem achado novo

Ordem de eventos por comando (busca, preparação, sessão, playlists), restauração de fila com faixas ausentes, posse única da conexão SQLite, direção dos canais e a criação de `InnertubeSearch` dentro da thread do controlador (sem exigência de `Send` adicional) estão corretas. Os itens abertos das Rodadas 1 e 2 (bloqueio serial do controlador, correlação de eventos, `preparing` compartilhado, perda de eventos no shutdown, banco ausente como sucesso, sem busca local) permanecem e não foram repetidos.
