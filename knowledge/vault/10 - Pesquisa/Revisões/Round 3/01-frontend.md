# Revisão 01 — Front-end egui (`rustsound-ui`) · Rodada 3

Revisor: REVISOR 01 (front-end egui) · Rodada 3 · 2026-12-16
Escopo: `crates/rustsound-ui/src/lib.rs`, `crates/rustsound-ui/tests/`, fix `7c03ae3` (navegação por teclado, tokens, truncamento, volume inicial, ids estáveis) e o índice da Round 2.
Modo: somente leitura; nenhum arquivo do projeto foi alterado. Base: HEAD `7c03ae3`.
Regra: itens abertos nas Rodadas 1/2 não são repetidos; só entram achados novos ou regressões do fix.

## Verificação das correções declaradas em `7c03ae3`

| Item | Veredito |
|---|---|
| Volume inicial (R2-FE-05) | **Corrigido.** `new` chama `set_volume(DEFAULT_VOLUME)` (`lib.rs:92`) e `tests/playback.rs:28-31` verifica `SetVolume(0.8)` antes do primeiro `PlayFile`. |
| Truncamento (R2-FE-07/UI-05) | **Corrigido na lista de faixas.** `Button::truncate` (`lib.rs:443-446`) e `Label::truncate` no transporte (`lib.rs:368`). |
| Ids estáveis (R2-FE-07) | **Parcial.** `push_id(track.video_id)` nas linhas de faixa (`lib.rs:438-451`), mas a lista de playlists continua sem id estável (`lib.rs:282-293`) — ver R3-FE-05. |
| Tokens/paleta (V-01) | **Parcial.** `apply_spacing`/`apply_palette` por tema (`lib.rs:479-538`), mas a paleta não alcança o preenchimento dos widgets — ver R3-FE-06. |
| Navegação por teclado (A11Y-01) | **Implementada com regressões.** Setas/Home/End/Enter em `lib.rs:396-426`; ver R3-FE-01..04 e R3-FE-07. |

## Achados novos

| ID | severidade | arquivo:linha | problema | evidência | correção |
|---|---|---|---|---|---|
| R3-FE-01 | média | `crates/rustsound-ui/src/lib.rs:398-425` (com `:243-245`) | Enter no campo de busca executa **duas** ações no mesmo frame: envia `Search` e toca a faixa selecionada. O `TextEdit` entrega o foco ao receber Enter antes de `track_list` rodar, então a guarda `egui_wants_keyboard_input()` deixa de valer e `key_pressed(Enter)` continua verdadeiro. O mesmo vale para Enter no campo "Nome" de playlist. | egui 0.38.1 `widgets/text_edit/builder.rs:1357` (`surrender_focus` no Enter de singleline); `context.rs:3521` (`egui_wants_keyboard_input` = `memory.focused().is_some()`); `lib.rs:422-424` (`enter` → `play`). | Rastrear se o Enter já foi tratado (ex.: `ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter))` no topo/`TextEdit`, ou só tocar quando a lista tiver foco próprio) e cobrir com teste kittest: digitar, Enter, exigir `Search` e nenhum `PreparePlayback`. |
| R3-FE-02 | média | `crates/rustsound-ui/src/lib.rs:398` (comentário em `:396-397`) | A navegação por setas é suspensa quando **qualquer** widget tem foco, não só campo de texto: um usuário de teclado que dá Tab até a lista (o botão da linha é focável) perde as setas justamente no caminho de teclado. O comentário diz "while a text field owns the keyboard", mas a API consultada cobre botões, slider e playlists. | `context.rs:3521` (`focused().is_some()`); `sense.rs:64-68` (`Sense::click` inclui `FOCUSABLE`); nenhum teste usa `key_press(ArrowDown)`. | Usar `!ui.ctx().text_edit_focused()` (existe em `context.rs:3526`) ou só interceptar as teclas quando a lista for o alvo de foco, e deixar o foco da linha funcionar como navegação. |
| R3-FE-03 | média | `crates/rustsound-ui/src/lib.rs:443-447` | A linha selecionada por teclado não tem indicação visual: `Button::frame(false)` remove o fundo mesmo com `.selected(true)`, então o destaque só chega ao AccessKit. O usuário de teclado não vê onde está a seleção. | egui `theme/default_style.rs:47-50` (selected troca `weak_bg_fill`), `:74-78` (`has_frame` falso → `Frame::new()`, sem fill); `lib.rs:446` (`.selected(selected_index == Some(index))`). | Pintar a seleção fora do button (ex.: `ui.painter().rect_filled` atrás da linha) ou usar `Button::selectable`/`frame_when_inactive` em vez de `frame(false)`; manter o estado no widget para o AccessKit. |
| R3-FE-04 | média | `crates/rustsound-ui/src/lib.rs:408-421, 452-454` | `selected_track` vira `Some(0)` em todo frame, mesmo sem tecla, e a linha selecionada pede `scroll_to_me(Align::Center)` em todo frame. Com `Align`, o `ScrollArea` recalcula o alvo de offset a cada frame, anulando a rolagem: trackpad (passos < 1 linha) não desloca a lista, e a roda briga com o snap enquanto a linha selecionada estiver visível. | `lib.rs:421` atribui sempre; `:452-454` rola sempre; egui `containers/scroll_area.rs:1190-1252` (com `Some(align)` o `delta_update` centraliza incondicionalmente e é somado ao delta da roda). | Rolar só quando a seleção mudar por teclado (guardar a linha anterior ou um flag `scroll_to_selection`) e não marcar seleção sem interação. |
| R3-FE-05 | baixa | `crates/rustsound-ui/src/lib.rs:282-293` | R2-FE-07 pedia ids estáveis nas **duas** listas; só a lista de faixas ganhou `push_id`. Os itens de playlist continuam com ids automáticos posicionais, então criar/remover playlist com foco ativo move foco/estado para outro item. | Nenhum `push_id` no laço de playlists; `selectable_label` em `:285`; o fix `7c03ae3` não tocou esse trecho. | `ui.push_id(playlist.id, |ui| ...)` em cada item, como foi feito nas faixas. |
| R3-FE-06 | baixa | `crates/rustsound-ui/src/lib.rs:516-522` | `apply_palette` define `bg_fill` e as cores de texto, mas não `weak_bg_fill` nem `bg_stroke`: botões ("Buscar", "Nova playlist", transporte) mantêm o cinza-azulado padrão do egui sobre o fundo quente, e separadores continuam na cor padrão. A paleta fica visível só nos painéis e no texto. (É o complemento pontual de V-01, não a repetição do item aberto.) | egui `theme/default_style.rs:63` (o preenchimento do botão é `widget_visuals.weak_bg_fill`); `lib.rs:520-522` só mexe em `bg_fill`. | Definir também `widgets.*.weak_bg_fill`, `bg_stroke` e `noninteractive.bg_stroke` a partir dos tokens; conferir contraste nos dois temas. |
| R3-FE-07 | baixa | `crates/rustsound-ui/src/lib.rs:408, 421, 460-465` | `selected_track` é índice posicional e não é redefinido quando `tracks` muda (nova busca, playlist aberta): o destaque e o Enter passam a apontar para outra faixa. Além disso, Enter/click chamam `queue.select(index)` antes de `play`, e `play` pode retornar cedo (`preparing`), movendo o cursor da fila sem tocar nada. | `lib.rs:408` só faz `min(len-1)`; `:422-424` e `:462-464` selecionam antes de `:151-153` (retorno cedo). | Guardar o id (`Option<VideoId>`) e resolvê-lo contra a lista, ou resetar a seleção em `SearchResults`/`PlaylistLoaded`; mover o cursor só quando a reprodução for aceita. |
| R3-FE-08 | baixa | `crates/rustsound-ui/tests/` | A navegação por teclado nova não tem teste: nenhum `key_press(ArrowUp/ArrowDown/Home/End)` no repositório, então R3-FE-01..04/07 não seriam pegos por CI. | `grep` por `ArrowUp`/`ArrowDown` em `tests/` não retorna nada; `tests/search.rs:65` só testa Enter no campo de busca (com a lista vazia, justamente o caso que esconde R3-FE-01). | Teste kittest com 3 faixas: setas movem a seleção, Enter toca a linha certa, Enter na busca não toca, e a lista rola só quando a seleção muda. |

## Verificado sem achado novo

- Volume inicial e política de UI-15: `SessionRestored` sobrescreve com o volume salvo (`lib.rs:206-207`); nada novo.
- Truncamento e alvo de 28 px: aplicados no tema (`lib.rs:482-484`) e nas linhas; a densidade 32 px de R2-V-03 segue aberta e não é repetida.
- Playlists: seleção, `min_size(180)` e `scroll_to_rect` no item focado (`lib.rs:287-289`, `:556`) coerentes com R2-A11Y-01/04.
- `style_applied` aplica o estilo aos dois temas (`lib.rs:529-538`); só há o atraso de um frame já esperado.
- `PlaybackReady`/`Failed` de `preparing`: sem regressão nova além de R2-FE-03 (cancelamento), que segue aberto e não é repetido.

## Resumo por severidade

- Alta: 0
- Média: 4 (R3-FE-01, R3-FE-02, R3-FE-03, R3-FE-04)
- Baixa: 4 (R3-FE-05, R3-FE-06, R3-FE-07, R3-FE-08)
