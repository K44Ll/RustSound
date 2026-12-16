# Revisão 04 — Funcionalidades (Rodada 2)

Revisão somente leitura. **Snapshot:** `1c94ecf` (árvore limpa), já com `8d900fd` (drenagem de pipes, timeout por operação, cleanup de `.part`, sessão, falha de reprodução, `Tocar`) e `1c94ecf` (UI).
Fontes: `crates/`, `README.md`, `AGENTS.md`, `Revisão Round 1.md` e `Round 1/04-funcionalidades.md`.
Escopo: YouTube, fila, playlists, sessão e transporte. Integração Windows (`agent/win`) fora do escopo.
Convenção de severidade igual à Rodada 1. Itens abertos na Rodada 1 não são repetidos.

## Tabela de lacunas

| id | severidade | requisito | estado no código (arquivo:linha) | lacuna | correção |
|----|-----------|-----------|----------------------------------|--------|----------|
| R2-FN-01 | Alta | RF-05 (busca instantânea) / README §YouTube / Escopo ("funciona offline") | `crates/rustsound-app/src/main.rs:132-150` só chama `gateway.search` (yt-dlp); `crates/rustsound-db/src/lib.rs:125-139` (`search` FTS5) só é usado em testes; `InnertubeSearch` só em `crates/rustsound-youtube/examples/search.rs:7,16`; rótulo "Buscar no YouTube" em `crates/rustsound-ui/src/lib.rs:227` | A biblioteca local não é pesquisável e não há busca offline: com yt-dlp ausente ou sem rede, a busca falha mesmo para faixas já gravadas no SQLite. Os dois caminhos de busca puros já existem (FTS5 no banco, InnerTube em Rust) e não estão ligados ao app | Ligar `Database::search` à UI (seção local ou fallback quando o YouTube falhar), usar `InnertubeSearch` quando não houver yt-dlp, ou assumir e documentar YouTube-only. Distinto de F-23/F-24 (visões e indexação) e F-21 (atalhos) |
| R2-FN-02 | Média | YouTube operacional (bot-check) / qualidade | `crates/rustsound-app/src/main.rs:87` faz só `YtDlpGateway::discover()`; `with_cookies`/`with_cookies_from_browser` existem em `crates/rustsound-youtube/src/ytdlp.rs:169-179` e nunca são chamados pelo app (só no teste `:746`) | O "escape hatch" para "confirme que você não é um robô" é inalcançável pelo usuário: não há configuração, argumento nem variável de ambiente no binário | Expor cookies por configuração (`RUSTSOUND_COOKIES`, `--cookies-from-browser` ou tela de configurações) e documentar no README |
| R2-FN-03 | Baixa | Cache limitado / reprodução | `crates/rustsound-app/src/cache.rs:31-59` ordena por mtime e remove os mais antigos; chamado antes de cada download em `main.rs:152-155`; cache hit retorna sem atualizar mtime em `crates/rustsound-youtube/src/ytdlp.rs:283-286` | Faixa reouvida do cache continua "mais antiga" e pode ser removida durante a reprodução. No Windows a remoção de arquivo aberto falha e `evict_cache` retorna `Err` no primeiro erro (`cache.rs:52-56`), abortando a evicção inteira e deixando o cache passar do limite | Atualizar mtime no cache hit (ou usar atime), excluir o arquivo em reprodução da evicção (receber o path ativo) e pular erros por arquivo em vez de abortar |
| R2-FN-04 | Baixa | Higiene do cache após timeout/kill (correção de YT-04) | `crates/rustsound-youtube/src/ytdlp.rs:346-359`, chamado em `:306-308` | `cleanup_partial` compara `file_stem()` com o video id, mas o parcial do yt-dlp é `id.m4a.part` e `Path::file_stem` devolve `id.m4a` — nunca casa, então o `.part` sobrevive ao timeout e é contado na evicção | Remover o sufixo `.part` antes de comparar (ou `file_name().starts_with(id)`), com teste usando um nome real do yt-dlp |
| R2-FN-05 | Baixa | Histórico (fidelidade) | `crates/rustsound-app/src/main.rs:162-165` grava `record_play` quando o download termina, antes de a UI abrir/decodificar o arquivo (`crates/rustsound-ui/src/lib.rs:161-174`) | Arquivo corrompido/não suportado entra no histórico como tocado; cliques rápidos registram faixas que nunca tocaram | Registrar após `play_file` retornar `Ok` (comando/evento "iniciou reprodução") ou abrir o decoder no controlador; teste com arquivo inválido |
| R2-FN-06 | Baixa | Encerramento / erro observável | `crates/rustsound-ui/src/lib.rs:492-502` espera até 2 s por `SessionSaved`; em falha o controlador envia `Event::Failed` (`crates/rustsound-app/src/main.rs:200-203`), mas o loop só quebra em `SessionSaved` ou timeout | Falha ao salvar a sessão trava o fechamento os 2 s completos e o erro não é mostrado nem logado | Quebrar também em `Event::Failed` e registrar o erro |

## Por área (sem achado novo)

- **Fila:** nada novo; `R2-UX-02` (cursor morto no fim) e `R2-DB-05` (guarda de sessão) dos pares cobrem o que encontrei.
- **Playlists:** nada novo; F-10 (editar) e F-30 (detalhe) seguem abertos.
- **Sessão:** nada novo; `R2-UX-01/02/04/05`, `R2-FE-06` e `R2-DB-04` cobrem. O fix `8d900fd` passou a salvar `now_playing` como `current`.
- **Transporte:** nada novo; `R2-UX-03` (erro de `play_file`), A-01 (bloqueio da UI) e F-28 seguem.
- **YouTube:** R2-FN-01/02; o restante é YT-06..16 da Rodada 1.

## Fixes recentes verificados

- `8d900fd` drenou `stdout`/`stderr` em threads leitoras e separou os timeouts (60 s busca/resolve, 900 s download): o deadlock de pipe do `R2-BE-01/R2-YT-01/R2-S-01` não existe mais neste snapshot.
- `load_session` agora ignora video ids inválidos em vez de descartar a sessão inteira.
- O erro de `PlaybackReady` não zera mais `playing`; `preparing` impede auto-advance durante a preparação (`1c94ecf`).
- Volume inicial é aplicado ao áudio em `RustSoundApp::new` (`lib.rs:90`).
- `cleanup_partial` foi adicionado, mas é ineficaz (R2-FN-04).

## Sem verificação em execução

Nenhum teste ou binário foi executado nesta revisão (somente leitura); os achados vêm da leitura do código no snapshot acima.
