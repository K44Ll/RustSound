---
type: revisao-agente
agente: "10 - Segurança e Performance"
rodada: 3
data: 2026-12-16
status: aberta
tags: [rustsound, revisao]
---
# Revisão 10 (Rodada 3) — Segurança e Performance (somente leitura)

Escopo: verificação do commit `7c03ae3` e busca de regressões/problemas novos em
`Cargo.toml`, `Cargo.lock` (520 pacotes), `crates/`, `scripts/`, `.github/workflows/`.
Comandos baratos executados: `cargo metadata --locked --offline` (520 pacotes, 36
variantes de licença, nenhum pacote só-GPL/AGPL/SSPL), `cargo tree --locked --offline
-p rustsound-app --depth 1`, inspeção do fonte de `rodio 0.23` (`fadein.rs`) e de
`egui 0.38` (`scroll_area.rs`). Nenhum build completo. Itens abertos das Rodadas 1 e 2
não são repetidos.

## Verificação do commit 7c03ae3 (ângulo segurança/performance)

- `audio/lib.rs:54-56`: `fade_in` do rodio é `LinearGainRamp` sem alocação, encaminha
  `try_seek`/`total_duration` (`rodio/src/source/fadein.rs:36-100`); sem regressão de
  memória ou de contrato.
- `main.rs:146-152`: nova ligação do `InnertubeSearch` como busca primária; correta
  em termos de segurança (endpoint constante, corpo limitado a 8 MiB, query
  serializada por `serde_json`), mas introduz o R3-S-01.
- `ui/lib.rs:396-453`: navegação por teclado; sem alocação nova no laço quente além
  do `format!` já existente por linha, mas introduz o R3-S-03.
- Licenças/dependências: nenhum pacote novo ou licença incompatível; `r-efi` e
  `self_cell` são dual-licensed com opção permissiva. O que falta sobre licenças
  segue no S-13 (Rodada 1).

## Achados novos

| id | severidade | arquivo:linha | problema | evidência | correção |
|---|---|---|---|---|---|
| R3-S-01 | **Média** | `crates/rustsound-app/src/main.rs:143-152`, `crates/rustsound-youtube/src/innertube.rs:30`, `crates/rustsound-youtube/src/ytdlp.rs:46` | A busca virou duas operações de rede seriais na única thread do controlador: InnerTube (timeout global de 20 s) e, em erro ou resultado vazio, yt-dlp (timeout de 60 s). Pior caso de 80 s por busca, durante o qual `PreparePlayback` (reprodução), sessão e banco ficam parados na fila; buscas repetidas se acumulam (canal ilimitado, S-06). | `self.innertube.search(...)` seguido de `gateway.search(...)` no mesmo `handle` síncrono; `DEFAULT_TIMEOUT = 20 s`; `SEARCH_TIMEOUT = 60 s`. O controlador é serial (`main.rs:117-120`). | Orçar o tempo total da busca (ex.: 20 s), rodar a busca em thread própria com cancelamento, ou não disparar o fallback quando o InnerTube falhou por timeout; reduzir o timeout do yt-dlp para o fallback. |
| R3-S-02 | **Média** | `crates/rustsound-youtube/src/ytdlp.rs:77-90`, `:100-108`, `:113-116` | As threads leitoras dos pipes acumulam a saída inteira sem limite (`read_to_end` em `Vec`) e, no timeout, o `run` retorna sem juntá-las: cada timeout deixa até duas threads e seus buffers vivos até o pipe fechar (o filho é morto, a árvore/neta não). No caminho de sucesso o `join` não tem prazo, então um descendente que mantenha o pipe aberto bloqueia a thread controladora para sempre, apesar do timeout. | `let mut buffer = Vec::new(); pipe.read_to_end(&mut buffer);` sem `Read::take`; `return Err(...)` em `:105-108` antes dos `join`; `handle.join()` em `:114,116`. O binário do yt-dlp é baixado sem checksum (S-04), então sua saída não é confiável. | Limitar cada leitura (`pipe.take(MAX_OUTPUT)`), matar o grupo/tree de processos no timeout e não deixar o `join` do sucesso sem prazo (usar `recv_timeout` de um canal para as saídas). |
| R3-S-03 | **Baixa** | `crates/rustsound-ui/src/lib.rs:408`, `:421`, `:452-453` | A seleção da lista é gravada em todo frame (`Some(0)` mesmo sem entrada) e, a cada frame, `scroll_to_me(Some(Align::Center))` é chamado para ela. No egui, `align: Some` recentraliza sempre, mesmo que a linha já esteja visível (`egui-0.38.1/src/containers/scroll_area.rs:1212-1240`), então a rolagem manual da lista é puxada de volta para a linha selecionada e a animação de rolagem pode pedir repaint contínuo. | `self.selected_track = Some(selected);` incondicional; `if selected_index == Some(index) { response.scroll_to_me(...) }` sem guarda de mudança de seleção. | Só chamar `scroll_to_me` quando a seleção mudar por teclado/clique (ou usar `align: None`, que só rola se estiver fora da vista) e só inicializar `selected_track` após a primeira interação. |

## Verificações que passaram

- `fade_in` não aloca e mantém `try_seek`/`current_span_len`; sem regressão de performance mensurável por amostra.
- Nenhum `unsafe` novo no código próprio; nenhuma invocação de shell além do `Command` vetorial já revisado.
- `Cargo.lock` continua sem dependências git/path externas nem fonte fora de crates.io; nenhuma licença copyleft forte no grafo resolvido.
- Sem `unwrap`/`expect` novos em código de produção (só testes e exemplos).
- A ligação do InnerTube não envia cookies nem credenciais; o corpo da resposta continua limitado a 8 MiB e o parser segue iterativo (sem recursão de pilha).

## Observação de método

A confirmação de licenças usou os metadados do `Cargo.lock`/registro local via `cargo metadata --offline`, não uma auditoria RUSTSEC (S-03 segue aberto). Nenhum teste automatizado com `ProcessRunner` real ou medição de tempo de busca foi executado; R3-S-01/R3-S-02 vêm de leitura do código e das constantes de timeout.
