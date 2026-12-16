# Revisão 04 — Funcionalidades (Rodada 3)

Revisão somente leitura. **Snapshot:** `7c03ae3` (HEAD). Fontes: `crates/`, `README.md`, `AGENTS.md`, `Revisão Round 2.md` e `Round 2/`. Escopo: YouTube, fila, playlists, sessão e transporte; integração Windows fora do escopo. Itens abertos na Rodada 2 não são repetidos; IDs R3-FN-* apontam defeitos novos ou fixes da `7c03ae3` que não fecharam o que diziam fechar.

## Tabela de lacunas

| id | severidade | requisito | estado no código (arquivo:linha) | lacuna | correção |
|----|-----------|-----------|----------------------------------|--------|----------|
| R3-FN-01 | Média | A11Y-01 (parcial) / navegação por teclado da lista | `crates/rustsound-ui/src/lib.rs:452-453` | O scroll acompanha a seleção só para linhas já renderizadas por `show_rows`. Ao descer além da viewport, a linha selecionada não está no `range`, `scroll_to_me` nunca é chamado e a lista não rola: a seleção (e o Enter) continua andando invisível. | Calcular o retângulo da linha a partir de `index * row_height` e chamar `ui.scroll_to_rect(...)`/ajustar o offset para o índice selecionado, independente do range renderizado; teste de teclado com lista maior que a viewport |
| R3-FN-02 | Baixa | A11Y-01 (parcial) / foco | `crates/rustsound-ui/src/lib.rs:396-398` | O guarda usa `egui_wants_keyboard_input()`, que em egui 0.38.1 é `memory.focused().is_some()` (`context.rs:3521-3523`): qualquer widget focado (botão via Tab, linha da lista) desliga setas/Home/End/Enter, não só campo de texto como diz o comentário. Com foco em uma linha, as setas não navegam. | Usar `ctx.text_edit_focused()` (ou checar se o foco é um `TextEdit`) em vez de "qualquer foco"; devolver o foco à lista após a busca |
| R3-FN-03 | Baixa | F-07 / coerência fila × transporte | `crates/rustsound-ui/src/lib.rs:421-425`, `:460-465` | `queue.select(index)` roda antes de `play()`, mas `play()` retorna cedo enquanto `preparing` (`:151-153`). Clicar/Enter em outra faixa durante um download move o cursor da fila e o destaque para B enquanto A ainda vai tocar; ao fim de A, `advance()` parte de B e pula uma faixa, e `on_exit` pode salvar cursor e `now_playing` divergentes. | Correlacionar `PlaybackReady`/`Failed` por `video_id` e só então selecionar a faixa na fila (R2-FE-04), ou reverter a seleção quando `play()` não envia comando |
| R3-FN-04 | Baixa | R2-FN-02 (cookies) / documentação | `crates/rustsound-app/src/main.rs:88-97`; `README.md` §YouTube | Os cookies agora são lidos de `RUSTSOUND_COOKIES`/`RUSTSOUND_COOKIES_FROM_BROWSER` e chegam ao yt-dlp (`ytdlp.rs:181-189`), mas o README não menciona nenhuma das variáveis (o comentário em `main.rs:89` afirma "documented in README"), o caminho não é validado na inicialização e a busca InnerTube não usa os cookies. | Documentar as variáveis no README, validar o arquivo no startup com erro visível e decidir se a busca InnerTube também deve usá-los |
| R3-FN-05 | Baixa | R2-FN-04 (.part) / AGENTS.md regra 8 | `crates/rustsound-youtube/src/ytdlp.rs:346-367`; `:318-323` | A comparação por `file_name` + extensão `part` está correta para `id.ext.part`, mas nenhum teste de regressão foi adicionado (a correção da Rodada 2 pedia um nome real do yt-dlp). Além disso `cleanup_partial` só roda quando o comando falha: se o yt-dlp sair com sucesso e o caminho impresso não existir, o `.part` fica para a evicção. | Teste criando `id.m4a.part` e chamando a limpeza; chamar `cleanup_partial` também no ramo de arquivo ausente |
| R3-FN-06 | Baixa | Encerramento / erro observável (R2-DB-04 = R2-FN-06) | `crates/rustsound-ui/src/lib.rs:611-621` | A Revisão Round 2 marca R2-DB-04 como corrigido, mas o laço segue `Ok(Event::SessionSaved) | Err(_) => break, Ok(_) => {}`: `Event::Failed` de `SaveSession` cai em `Ok(_)` e o fechamento espera os 2 s completos, sem mostrar nem logar o erro. | Quebrar também em `Ok(Event::Failed { .. })` e registrar a mensagem |

## Verificação dos fixes da `7c03ae3`

- **Busca InnerTube:** ligada como caminho primário com fallback para yt-dlp (`main.rs:143-152`). O parser tem testes offline (`tests/innertube.rs`), mas o endpoint real continua sem teste ao vivo (YT-10, aberto). Nenhum defeito novo na lógica de fallback além dos itens acima.
- **Cookies:** ligados no startup e repassados como argumentos; a documentação prometida falta (R3-FN-04).
- **Limpeza de `.part`:** o fix de `966d5dc`/`ed79bee` está correto para os nomes do yt-dlp; falta o teste de regressão (R3-FN-05).
- **Navegação por teclado / design tokens / fade-in:** compilam contra egui 0.38.1 (`Button::selected`, `Button::truncate`, `Context::style_of` existem). Os problemas concretos da navegação estão em R3-FN-01/02; tokens e paleta são tema do revisor visual.

## Sem achado novo

- Banco, sessão, playlists e fila não mudaram desde a Rodada 2; o que resta ali segue nos itens abertos (R2-DB-*, R2-FN-03, F-06/F-07/F-09).
- Nenhuma nova variante de `Command`/`Event` sem resposta: o controlador trata as 8 variantes e cada uma gera exatamente um evento.

## Sem verificação em execução

Nenhum `cargo` foi executado (somente leitura, para não disputar `target/` com outros agentes). Os achados vêm da leitura do código e da fonte do egui 0.38.1.
