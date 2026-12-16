# Revisão 01 — Front-end egui (`rustsound-ui`) · Rodada 4

Revisor: REVISOR 01 (front-end egui) · Rodada 4 · 2026-12-16
Escopo: `crates/rustsound-ui/src/lib.rs`, `crates/rustsound-ui/tests/` e o fix `77ecc75` (Enter da busca, rolagem pontual, seleção resetada, fundo da seleção, guarda de texto, paleta).
Modo: somente leitura; nenhum arquivo do projeto foi alterado. Base: HEAD `fa4ec32` (o fix de UI é `77ecc75`).
Regra: itens abertos nas Rodadas 1/2/3 não são repetidos; só entram achados novos ou regressões do fix.

## Verificação das correções de `77ecc75`

| Item | Veredito |
|---|---|
| Enter da busca (R3-FE-01) | **Parcial.** O campo de busca marca `enter_consumed` (`lib.rs:259-263`), mas o mesmo Enter ainda aciona qualquer widget focável (R4-FE-01), e o campo "Nome" de playlist continua sem guarda (R3-FE-01 segue aberto). |
| Rolagem pontual (R3-FE-04) | **Parcial.** O snap a cada frame acabou (`scroll_target` one-shot, `lib.rs:461-465`), mas o offset calculado ignora o espaçamento entre linhas (R4-FE-02). |
| Seleção resetada (R3-FE-07) | **Corrigido** em `SearchResults`/`PlaylistLoaded` (`lib.rs:176-177`, `:207-208`). A parte "`queue.select` antes de `play`" segue aberta (R3-FE-07). |
| Fundo da seleção (R3-FE-03) | **Corrigido.** `frame(true)` só na linha selecionada e `Button::CLASS_SELECTED` pinta `selection.bg_fill` (`lib.rs:478-481`; egui `theme/default_style.rs:47-52`). |
| Guarda de texto (R3-FE-02) | **Parcial.** Cobre os dois `TextEdit` (`lib.rs:258`, `:281`), mas não botões/slider focados, o que reintroduz dupla ação do Enter (R4-FE-01). |
| Paleta (R3-FE-06) | **Parcial.** `weak_bg_fill` temático (`lib.rs:552-558`); `bg_stroke` só em `noninteractive` e usando um token de preenchimento (R4-FE-03). |

## Achados novos

| ID | severidade | arquivo:linha | problema | evidência | correção |
|---|---|---|---|---|---|
| R4-FE-01 | média | `crates/rustsound-ui/src/lib.rs:418` (com `:447-453`, `:264`, `:282-288`, `:354-377`) | Enter com foco em widget não-texto executa **duas** ações: o widget focável recebe o "clique" sintético do egui e `track_list` também toca a faixa selecionada. Ex.: foco em "⏹ Parar" + Enter para o áudio e logo prepara a faixa; foco em "Nova playlist" cria a playlist e toca; foco em "Buscar" busca e toca. Antes da troca da guarda, `egui_wants_keyboard_input()` bloqueava metade disso; a correção de R3-FE-02 abriu essa porta. | egui 0.38.1 `context.rs:1777-1784` (widget focável com `Sense::click` recebe `FAKE_PRIMARY_CLICKED` em Space/Enter) e `response.rs:188-190` (`clicked()` inclui o clique falso); a guarda `!self.text_focus` (`lib.rs:418`) só considera os dois campos de texto. | Tratar Enter como propriedade: consumir a tecla uma única vez no topo do frame (`ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter))`) depois de decidir o dono, ou só tocar quando a lista for o alvo de foco. Cobrir com kittest: focar "Parar"/"Nova playlist", Enter, exigir uma única ação. |
| R4-FE-02 | média | `crates/rustsound-ui/src/lib.rs:461-464` (com `:458`, `:516`) | O offset da rolagem pontual usa `row_height` (40) puro, mas `show_rows` anda `row_height + item_spacing.y` (40 + 6). O erro cresce 6 px por linha: a linha selecionada aparece cada vez mais abaixo do topo e, a partir de ~60 faixas (playlist longa), pode sair da viewport mesmo sendo o alvo. | egui `containers/scroll_area.rs:1094-1097` (`row_height_with_spacing`) e `:1107-1108` (posição = `min_row * row_height_with_spacing`); `lib.rs:462-463` calcula `target * 40.0 - 120.0`; `lib.rs:516` define `item_spacing.y = 6.0`. | Usar `row_height + ui.spacing().item_spacing.y` (e a margem de conteúdo) no cálculo, ou rolar via `scroll_to_rect` da linha quando ela é renderizada, com estimativa só como fallback. Teste com 100 faixas: End e verificar que a linha selecionada está visível. |
| R4-FE-03 | baixa | `crates/rustsound-ui/src/lib.rs:559` (com `:530-538`) | `noninteractive.bg_stroke` recebe a cor de **preenchimento** da seleção (`0x33271B` escuro / `0xF3E1D2` claro) sobre painel `0x1B1815` / `0xFFFDF8`. Separadores, bordas e o handle de redimensionamento do painel de playlists ficam quase invisíveis nos dois temas (contraste ~1.2:1). Regressão visual em relação ao stroke padrão do egui. | egui `ui.rs:2530` (separador usa `widgets.noninteractive.bg_stroke`), `containers/panel.rs:932` e `:992` (handle de resize usa o mesmo stroke); valores em `lib.rs:530-538`. | Criar um token de borda por tema (ex.: `text2` com alfa, ou um `border` dedicado) e aplicá-lo a `noninteractive.bg_stroke`; definir também `inactive/hovered/active.bg_stroke` a partir do mesmo token. Conferir contraste nos dois temas. |
| R4-FE-04 | baixa | `crates/rustsound-ui/src/lib.rs:428-446`, `:447-453` | Depois do reset de seleção, o primeiro ArrowDown seleciona o índice **1** (`unwrap_or(0) + 1`), pulando a linha 0. E Enter sem seleção toca a linha 0 mas não faz `selected_track = Some(0)`: a faixa toca sem destaque e o próximo ArrowDown pula para 1, divergindo do cursor da fila. | `lib.rs:428` (`unwrap_or(0)`), `:430-432` (`selected + 1`), `:451-452` (`queue.select(selected); play(track)` sem gravar a seleção). | Com `selected_track == None`, ArrowDown/Up devem selecionar 0 e Enter deve gravar `selected_track = Some(selected)` antes de tocar. Teste kittest com 3 faixas. |
| R4-FE-05 | baixa | `crates/rustsound-ui/src/lib.rs:429-446` | `moved` é verdadeiro mesmo quando a seleção não muda (seta no limite, Home já no 0, End já no fim). Nesses casos `scroll_target` é rearmado e o offset é forçado de novo, "puxando" a lista para a linha selecionada e brigando com a rolagem por roda/trackpad. | `lib.rs:429` (`moved = up || down || home || end`), `:442-446` (arma o alvo independentemente do índice final); `:461-465` (offset forçado no frame). | Só armar `scroll_target` quando `selected` mudar em relação ao valor anterior. |
| R4-FE-06 | baixa | `crates/rustsound-ui/src/lib.rs:261`, `:405-411`, `:455` | `enter_consumed` é um flag por frame, mas só é zerado no fim de `track_list`; quando a lista está vazia o retorno antecipado (`:405-411`) preserva o flag entre frames. Se o Enter chegar no mesmo frame em que os resultados aparecem, ele é engolido (a faixa não toca apesar do Enter). | `lib.rs:261` arma o flag; `:410` retorna antes de `:455`; `Event::SearchResults` chega no início do frame (`:168-178`), antes da leitura das teclas. | Zerar o flag no início de cada frame (ou computar `enter_consumed` localmente, sem campo de estado) e só marcá-lo no frame em que o campo de busca tratar o Enter. |
| R4-FE-07 | baixa | `crates/rustsound-ui/src/lib.rs:176-177`, `:207-208` (com `:460-465`) | Ao receber nova busca/playlist, `scroll_target` é limpo mas o offset do `ScrollArea` não: o estado do scroll é persistente e a nova lista abre na posição antiga. Quem rolou uma playlist longa até o fim vê os primeiros resultados da próxima busca fora da viewport. | egui `containers/scroll_area.rs:823` (`state.offset` só é sobrescrito quando `offset_y` é `Some`) e o `State` salvo em memória por id; `lib.rs` não força `vertical_scroll_offset(0.0)` na troca de lista. | Forçar offset 0 ao trocar o conteúdo (`vertical_scroll_offset(0.0)` num `scroll_target` sentinela ou reset explícito do estado) em `SearchResults`/`PlaylistLoaded`. |

## Verificado sem achado novo

- `SessionRestored`: `current_index` vem de `restore_queue` como posição válida na lista restaurada (`rustsound-app/src/main.rs:315-320`), então `selected_track = current_index` (`lib.rs:229`) não cria índice fora da faixa.
- `push_id(track.video_id)` nas linhas (`lib.rs:473-486`) e truncamento continuam corretos; a falta de ids estáveis nas playlists segue aberta (R3-FE-05) e não é repetida.
- Volume inicial e política de `SessionRestored` (`lib.rs:219-220`) sem regressão.
- A linha selecionada agora recebe preenchimento real via `CLASS_SELECTED` (`lib.rs:478-481`); sem achado além de R4-FE-01/R4-FE-04.
- Nenhum `key_press(ArrowUp/ArrowDown)` nos testes: R3-FE-08 segue aberto e não é repetido.

## Resumo por severidade

- Alta: 0
- Média: 2 (R4-FE-01, R4-FE-02)
- Baixa: 5 (R4-FE-03, R4-FE-04, R4-FE-05, R4-FE-06, R4-FE-07)
