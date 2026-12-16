# Revisão 03 — Acessibilidade (Round 5, main 9ee4152)

Escopo: `crates/rustsound-ui/src/lib.rs`, testes de UI e diffs da Round 4 (`da630ca`, `3352141`) contra WCAG 2.2 AA. Revisão somente leitura, não executada.

| id | severidade | arquivo:linha | problema | critério WCAG | correção |
|---|---|---|---|---|---|
| R5-A11Y-01 | Média | crates/rustsound-ui/src/lib.rs:259-262, 282-285 (consumo em 455-462) | Regressão da Round 4: `enter_consumed` só recebe `true` e nunca volta a `false` (o reset no fim de `track_list` foi removido em `da630ca`). Depois do primeiro Enter no campo de busca ou no nome da playlist, o Enter da lista é ignorado pelo resto da sessão, mesmo com a seleção visível e o foco fora dos campos; o atalho morre em silêncio (Tab + Enter na linha ainda toca, via clique sintético do egui). | 2.1.1 | Restaurar `self.enter_consumed = false;` no fim de `track_list` (ou escopar a flag por frame) e cobrir com kittest: Enter na busca → `SearchResults` → ArrowDown → Enter ⇒ exatamente um `PreparePlayback`. |
| R5-A11Y-02 | Baixa | crates/rustsound-ui/src/lib.rs:603-607 (egui panel.rs:1025-1029; 752-757) | A sidebar é redimensionável e a única operação por ponteiro é arrastar uma alça de 3 px (`resize_grab_radius_side`, egui interaction.rs:149). Com `show()` não há `is_expanded`, então o duplo clique não alterna nada; AccessKit expõe Increment/Decrement (panel.rs:1227-1250), mas toque/mouse com limitação motora não tem alternativa ao arrasto. | 2.5.7 | Usar `show_collapsible`/`show_switched` (duplo clique alterna) ou oferecer botão/menu de largura da sidebar, com alvo de pelo menos 24 px. |

Notas: nenhum outro item novo nos diffs da Round 4 (o passo da rolagem em 471-474 agora casa com `show_rows`; o guarda de foco em 424-425 não rouba teclas de widgets focados). R4-A11Y-03, R3-A11Y-03/05/06 e os itens das Rounds 1/2 seguem abertos e não foram repetidos.
