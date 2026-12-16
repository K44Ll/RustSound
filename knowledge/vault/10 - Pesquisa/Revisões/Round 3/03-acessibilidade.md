---
type: revisao-agente
agente: "03 - Acessibilidade"
rodada: 3
data: 2026-12-16
status: aberta
tags: [rustsound, revisao]
---

# Revisão 03 — Acessibilidade (Round 3)

- **Escopo:** `crates/rustsound-ui/src/lib.rs` (navegação por teclado, foco de playlists, largura da sidebar, alvos, paleta), `crates/rustsound-ui/tests/{search,playback,support}` e a composição em `crates/rustsound-app/src/main.rs`, verificando o commit `7c03ae3`.
- **Base:** WCAG 2.2 nível AA, AccessKit/UIA (egui 0.38.1 via eframe), [[Acessibilidade]].
- **Método:** revisão somente leitura de código, diff de `7c03ae3` e conferência da fonte do egui 0.38.1 (`memory/mod.rs`, `context.rs`, `text_edit/builder.rs`, `scroll_area.rs`, `widgets/slider_core.rs`, `style/visuals.rs`, `theme/default_style.rs`). Contrastes calculados por fórmula WCAG.
- **Resumo:** 1 Alta · 3 Média · 2 Baixa. Itens da Round 1/2 ainda abertos não foram repetidos.

## Achados

| id | severidade | arquivo:linha | problema | critério WCAG | correção |
|---|---|---|---|---|---|
| R3-A11Y-01 | Alta | crates/rustsound-ui/src/lib.rs:398-425 (busca em 243-245, nome de playlist em 257-270) | O atalho global de `Enter` não está restrito à lista de faixas. A guarda `!ui.ctx().egui_wants_keyboard_input()` é avaliada **depois** de o `TextEdit` entregar o foco no `Enter` (egui text_edit/builder.rs:1357), então na mesma passagem `memory.focused()` já é `None` e o bloco roda: com resultados carregados, premer `Enter` no campo de busca (ou no nome da playlist) além de buscar também inicia a reprodução da faixa selecionada (index 0 por padrão). O comentário "Suspended while a text field owns the keyboard" descreve um comportamento que não existe: a guarda real é "qualquer widget com foco". O teste `enter_key_sends_a_search_command` (tests/search.rs:59-76) não pega porque a lista está vazia e `track_list` retorna antes do atalho. | 2.1.1, 3.2.2 | Tratar as teclas dentro da resposta da lista/linha (só quando a lista ou uma linha tem foco) em vez de globalmente; ao consumir `Enter`, não deixar o evento vazar. Se o atalho global for mantido, usar `ctx.text_edit_focused()` antes da entrega de foco ou filtrar por foco de origem. Adicionar teste: resultados carregados + `Enter` na busca ⇒ somente `Search`, nenhum `PreparePlayback`. |
| R3-A11Y-02 | Média | crates/rustsound-ui/src/lib.rs:408, 421, 428, 452-454 | A seleção é inicializada em `Some(0)` e reescrita a cada frame mesmo sem tecla, e `response.scroll_to_me(Some(Align::Center))` é chamado a cada frame para a linha selecionada. O `ScrollArea` aplica o alvo de rolagem no fim do frame, então a roda do mouse e a barra de rolagem são anuladas: a lista volta sempre para a linha selecionada. Depois de uma nova busca (`SearchResults`) o índice antigo é mantido, e a lista salta para ele escondendo os primeiros resultados. | 2.1.1 (regressão de rolagem) | Só inicializar/mover a seleção com entrada do usuário (`selected_track` permanece `None` até a primeira tecla) e rolar apenas quando o índice mudou neste frame (`changed`); zerar a seleção em `SearchResults`/`PlaylistLoaded`/`SessionRestored`. |
| R3-A11Y-03 | Média | crates/rustsound-ui/src/lib.rs:428-457 | A "seleção" por teclado é apenas visual e não move o foco do AccessKit: setas/Home/End alteram `selected_track`, mas o foco lógico do teclado continua onde estava, e nenhum anúncio é gerado (não há live region). Além disso, `frame(false)` faz o egui não pintar o fundo de seleção (theme/default_style.rs:62-71 só aplica `selection.bg_fill` quando há frame), restando só a cor do texto (accent) como indicação — cor sozinha. | 4.1.3, 2.4.7, 1.4.1 | Fazer a linha selecionada ser a linha com foco (`response.request_focus()` ao mudar a seleção) ou um padrão roving-focus/listbox com `Option`/`aria-activedescendant`; adicionar indicador não cromático (barra lateral, marcador). |
| R3-A11Y-04 | Média | crates/rustsound-ui/src/lib.rs:415-420, 431, 452-454 | `Home`/`End` definem a seleção para índices que podem estar fora do intervalo renderizado por `show_rows`; como `scroll_to_me` só é executado para linhas efetivamente desenhadas, a lista nunca rola até elas. Em uma lista longa, `End` deixa a seleção invisível no fim e `Home` não volta ao topo quando já se rolou. | 2.4.7, 2.1.1 | Rolar por índice a partir de `row_height` (por exemplo `ui.scroll_to_rect` com um retângulo sintético da linha, ou o offset do `ScrollArea`), independentemente de a linha estar renderizada. |
| R3-A11Y-05 | Baixa | crates/rustsound-ui/src/lib.rs:496-523 (`apply_palette`) | A paleta define `fg_stroke`/`bg_fill`/`selection`, mas deixa `widgets.*.weak_bg_fill` e `bg_stroke` com os valores de fábrica do egui. No tema escuro o fundo de botão continua `gray(50)` (#323232) sobre o painel #1B1815 = **1,38:1**; no claro, `gray(230)` sobre #FFFDF8 = **1,23:1**; a trilha do slider usa `inactive.bg_fill` (#25211D) sobre #1B1815 = **1,24:1**. A fronteira/estado dos controles fica abaixo de 3:1. | 1.4.11 | Definir `weak_bg_fill` e `bg_stroke` para `inactive`/`hovered`/`active` nos dois temas e validar ≥ 3:1 contra `panel_fill`. |
| R3-A11Y-06 | Baixa | crates/rustsound-ui/tests/search.rs, tests/playback.rs | A navegação por teclado nova (setas/Home/End/Enter em `track_list`) não tem nenhum teste; por isso R3-A11Y-01/02/04 passam despercebidos. O único teste de teclado usa lista vazia. | Processo (checklist), 4.1.2 | Testes kittest com `SearchResults` carregado: seta muda a seleção, `End` rola até a última, `Enter` emite exatamente um `PreparePlayback` (e nenhum quando o foco está no campo de busca). |

## Verificação dos fixes do `7c03ae3`

- **Navegação por teclado:** implementada, mas com os problemas acima (R3-A11Y-01/02/03/04); não havia testes.
- **Foco de playlists (R2-A11Y-01):** corrigido em lib.rs:286-289 (`ui.scroll_to_rect(response.rect, None)` quando `has_focus()`).
- **Largura da sidebar (R2-A11Y-04):** parcial. Foi aplicado apenas `min_size(180.0)` (lib.rs:553-557); a recomendação era 220 e `horizontal_wrapped`. A linha "Nome + Nova playlist" precisa de ~212 px, então a 180 o botão ainda pode ser recortado. Não verificado em execução.
- **Alvos:** `interact_size.y = 28` (lib.rs:482) e linhas de faixa com 40 px atendem 2.5.8 (mínimo 24); não atendem 2.5.5 (44, AAA).
- **Paleta:** aplicada aos dois temas (claro/escuro). Contrastes de texto calculados passam (mínimo 4,51 no texto weak claro; accent selecionado 5,27 claro / 7,17 escuro). Fronteiras de controle falham (R3-A11Y-05). Alto contraste do SO (R2-A11Y-05) continua sem tratamento.
- **R2-A11Y-02:** o estado "não parar o áudio em falha" está coberto por `failed_event_does_not_stop_audio_that_is_playing`; o rótulo "⏸ Pausar" após a falha continua sem asserção.
- **R2-A11Y-03:** a duplicata idêntica sumiu (o estado vazio agora mostra outra mensagem), mas o teste continua com `.next()` sem afirmar unicidade e o estado vazio exibe duas instruções diferentes ao mesmo tempo.
- **R2-A11Y-06/07:** não tratados (`allow_missing_glyphs()` em tests/support/mod.rs:149; mensagens de erro cruas).

## Observações

- **Não repetidos:** A11Y-01..19 (Round 1) e R2-A11Y-01..07 ainda abertos.
- **Positivo:** a paleta melhorou o texto weak claro (2,89 → 4,51) e o botão de faixa agora expõe `Role::Button` + `selected` ao AccessKit.
- **Não verificado em execução:** revisão somente leitura; R3-A11Y-02/04 e a largura da sidebar merecem conferência com teclado, roda do mouse e escala de 200%. Testes com NVDA/Narrator continuam pendentes (Agente 09).
