---
type: revisao-agente
agente: "03 - Acessibilidade"
rodada: 2
data: 2026-12-16
status: aberta
tags: [rustsound, revisao]
---

# Revisão 03 — Acessibilidade (Round 2)

- **Escopo:** `crates/rustsound-ui/` (todo o front-end), testes de UI (`tests/search.rs`, `tests/playback.rs`, `tests/support/mod.rs`), composição em `crates/rustsound-app/src/main.rs`, e o fix BE-09/A-09 do commit `a062bcf`.
- **Base:** WCAG 2.2 nível AA, AccessKit/UIA (egui 0.38.1 via eframe), [[Acessibilidade]].
- **Método:** revisão somente leitura de código, diff do fix e conferência da fonte do egui 0.38.1 (`scroll_area`, `panel`, `layout`, `text_edit`, `response`, `accessibility`).
- **Resumo:** 0 Alta · 2 Média · 5 Baixa. Os itens abertos da Round 1 continuam abertos e não foram repetidos.

## Achados

| id | severidade | arquivo:linha | problema | critério WCAG | correção |
|---|---|---|---|---|---|
| R2-A11Y-01 | Média | crates/rustsound-ui/src/lib.rs:254-272 | A lista de playlists é um `ScrollArea` com `max_height`; o Tab alcança os itens (são botões), mas o egui 0.38.1 não rola até o widget focado: só o `TextEdit` chama `scroll_to_rect` (text_edit/builder.rs:1028) e `Response::scroll_to_me` (response.rs:953) é manual. Com mais playlists do que cabem, o item focado fica fora da vista e o anel de foco é recortado. É distinto de A11Y-01, que trata da lista de faixas virtualizada. | 2.4.7, 2.4.11 | Em cada item: `if response.has_focus() { response.scroll_to_me(Some(egui::Align::Center)); }` (ou `ui.scroll_to_rect`), mantendo margem visual. |
| R2-A11Y-02 | Média | crates/rustsound-ui/tests/playback.rs:42-66 (fix em crates/rustsound-ui/src/lib.rs:202-206) | O teste citado na Round 1 como cobertura de BE-09/A-09 nunca inicia reprodução: envia `Failed` com `playing == false`, então o `!is_playing()` final passaria também com o código antigo, que zerava `playing`. O estado anunciado ("⏸ Pausar" vs "▶ Tocar") durante uma falha continua sem teste de regressão. | Processo (checklist de Acessibilidade.md), 4.1.2 | Primeiro iniciar a reprodução (enviar `PlaybackReady` ou clicar "Tocar"), depois enviar `Failed` e afirmar `is_playing() == true` e que o botão continua com o rótulo "Pausar". |
| R2-A11Y-03 | Baixa | crates/rustsound-ui/src/lib.rs:354-358, 404-411 | Com a lista de faixas vazia, o mesmo `status` é renderizado duas vezes: no topo do painel central (weak) e de novo centralizado dentro de `track_list`. No estado inicial duplica "Pesquise no YouTube para começar."; durante uma busca pendente duplica "Pesquisando…". O leitor de tela recebe dois nós de texto idênticos. tests/search.rs:18-24 não percebe porque usa `query_all_by_label(...).next()`. | 1.3.1, 4.1.2 | Renderizar o status uma vez: no estado vazio usar mensagem própria (ou omitir o status do topo quando `track_list` já mostra a mesma); no teste, afirmar `query_all_by_label(...).count() == 1`. |
| R2-A11Y-04 | Baixa | crates/rustsound-ui/src/lib.rs:399-402 (conteúdo em 238-251, 283-302) | O painel esquerdo é redimensionável sem `min_size`/`size_range`: o mínimo efetivo é o padrão do egui, 96 px (panel.rs:290-300). A linha "Nome + Nova playlist" não quebra: o `TextEdit` encolhe para a largura disponível (text_edit/builder.rs:580-584), mas o botão "Nova playlist" é posicionado depois do limite do painel e recortado; o mesmo pode ocorrer com os botões do rodapé. Os widgets recortados continuam na árvore AccessKit e na ordem de Tab, focáveis porém invisíveis. | 1.4.10, 2.4.11 | `Panel::left("playlists").min_size(220.0)` (ou `size_range`), `horizontal_wrapped` na linha do nome e garantir que todo controle focado esteja dentro da área visível. |
| R2-A11Y-05 | Baixa | crates/rustsound-app/src/main.rs:59-65; crates/rustsound-ui/src/lib.rs:382-415 | Não há tratamento de tema/alto contraste do sistema: nenhum `set_visuals`, `Visuals` ou leitura da preferência de contraste existe em `crates/` (só título e tamanho da janela são configurados) e o egui 0.38 não expõe um modo de alto contraste pronto. É diferente de A11Y-05 (razão de contraste de um texto específico) e de V-01 (aplicação dos tokens do design system): aqui é a preferência de acessibilidade do SO. | 1.4.3, 1.4.11 (checklist "Alto contraste") | Mapear o tema do sistema (claro/escuro) e oferecer um tema de alto contraste dedicado (ou ler as cores de contraste do Windows/UIA), com verificação de contraste por token. |
| R2-A11Y-06 | Baixa | crates/rustsound-ui/tests/support/mod.rs:149 | O harness usa `allow_missing_glyphs()`, então os testes de UI passam mesmo que os glifos dos nomes acessíveis ("⏸ Pausar", "⏹ Parar", "⏭ Próxima", "▶ Tocar playlist"; lib.rs:297, 309-313, 324, 329) não existam na fonte. O nome anunciado pode virar tofu sem nenhum teste falhar. | Processo (checklist), 4.1.2 | Remover `allow_missing_glyphs()` (ou limitá-lo a um teste visual) e afirmar os rótulos exatos; preferir nomes só de texto e separar o ícone do nome acessível. |
| R2-A11Y-07 | Baixa | crates/rustsound-ui/src/lib.rs:202-206; crates/rustsound-app/src/main.rs:265-270 | Erros são mostrados como `"{context}: {message}"` com a mensagem bruta do back-end (código de saída do yt-dlp, erro de SQLite), sem dizer o que o usuário pode fazer. A linha de status também não é live region (A11Y-02, aberto). | 3.3.1, 3.3.3 (AAA; checklist "erros explicam o que fazer") | Mapear falhas para mensagens acionáveis ("sem conexão: verifique a rede", "yt-dlp não encontrado: rode scripts/fetch-ytdlp"), manter o detalhe técnico atrás de "Detalhes" e anunciar o resultado. |

## Verificação do fix BE-09/A-09 (`a062bcf`)

- O único delta de UI do commit é a remoção de `self.playing = false` no ramo `Event::Failed` (lib.rs:202-206) e a guarda de sessão vazia em `on_exit`.
- **Rótulos/estado anunciado:** nenhum rótulo mudou. Com áudio em reprodução e uma falha de busca/playlist, `playing` permanece `true`, então o transporte continua "⏸ Pausar", coerente com o áudio que segue tocando. Não há nova inconsistência anunciada.
- **Lacunas que permanecem:** o erro não é anunciado (A11Y-02), o estado play/pause não é exposto como alternado/pressionado (A11Y-06) e o fix não tem teste que o cubra (R2-A11Y-02).

## Observações

- **Não repetidos (Round 1, abertos):** A11Y-01..19. O grep do código atual não mostra correções de acessibilidade além do acima; `animation_time`, spinner e `request_repaint_after(200 ms)` seguem intactos (reduzir movimento, A11Y-09), assim como a ordem dos painéis (A11Y-08) e a ausência de live regions (A11Y-02).
- **Sem armadilha de teclado nova:** não há modais nem diálogos; os testes novos não adicionam captura de foco.
- **Não verificado em execução:** revisão somente leitura; R2-A11Y-01/04 e R2-A11Y-05 merecem conferência com teclado e em 200% de escala. Testes reais com NVDA/Narrator continuam pendentes (Agente 09).
