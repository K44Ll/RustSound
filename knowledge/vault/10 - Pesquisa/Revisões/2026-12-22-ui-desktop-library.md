---
type: revisao-agente
agente: "UI Desktop Biblioteca"
rodada: 1
data: 2026-12-22
status: aberta
tags: [rustsound, revisao, ui]
---
# UI Desktop Biblioteca - Onda 2 (superfície de biblioteca)

Branch `agent/ui-desktop-library`, worktree `/tmp/opencode/wt-ui-desktop-library`, sobre `agent/ui-desktop-base` (7c72356). Escopo: lista de faixas, cabeçalhos de seção, busca e resultados, playlists, áreas de rolagem e barra de status. Nenhum token novo foi necessário; `theme.rs` não foi editado.

## O que mudou

- **Novo `crates/rustsound-ui/src/views/mod.rs`** e **`views/library.rs`**:
  - Linha de faixa (40 px) com fio de 1 px entre linhas, índice mono (`01`, `02`…), título e artista em duas linhas truncadas com `…`, duração mono alinhada à direita e estado vazio legível.
  - Seleção com preenchimento `selection.bg_fill` **e** barra de 2 px à esquerda (forma, não só cor); hover com tinta de `signal`; anel de foco de 2 px desenhado nas bordas.
  - Título vazio vira “Sem título” (itálico, `muted`) e artista vazio vira “Artista desconhecido”; o rótulo acessível da linha repete esses fallbacks.
  - Cabeçalhos editoriais `01 / BIBLIOTECA` (com contagem de faixas) e `02 / PLAYLISTS` (com contagem de playlists).
  - Estado vazio da busca ecoa o termo: “Nenhum resultado para “…”.” quando há consulta; a mensagem inicial continua igual quando não há.
  - Linhas de playlist ganham contagem mono à direita; seleção, foco, rolagem para o item focado e ações da playlist continuam iguais.
  - `Command`/`Event`, dados e teclado (setas/Home/End/Enter) preservados; o campo de busca e a linha “Buscar no YouTube” continuam com o mesmo nome acessível.
- **`crates/rustsound-ui/src/lib.rs`**: `mod views;`, topo da barra delega a `search_bar`, a coluna central a `library_panel` e a lateral a `playlist_panel`. Saíram 227 linhas daqui.
- Testes unitários dos helpers de fallback (`empty_metadata_gets_readable_fallbacks`, `row_label_omits_an_unknown_duration`).

## Achados

| ID | Severidade | Status | Arquivo:linha | Evidência | Correção |
|---|---|---|---|---|---|
| LIB-01 | alta | aberto | `crates/rustsound-ui/src/views/library.rs` | Sem toolchain neste sandbox (`cargo`, `rustc`, `rustfmt` ausentes): nada foi compilado, testado ou passado por clippy. | Rodar `cargo fmt --all`, `cargo test --workspace` e `cargo clippy --workspace --all-targets -- -D warnings` antes do merge. |
| LIB-02 | média | aberto | `views/library.rs:304` | `response.widget_info` com `egui::WidgetInfo::labeled(egui::WidgetType::Button, …)` é API de acessibilidade do egui 0.38 não verificável sem compilador. | Se a assinatura mudou, ajustar ou remover mantendo o rótulo dos filhos; validar na árvore AccessKit com `egui_kittest`. |
| LIB-03 | média | aberto | `views/library.rs:300` | O fio `palette.line` herda o achado UI-04: no tema claro fica abaixo de 3:1. É separador decorativo, mas pode sumir para baixa visão. | Se incomodar, usar `line_strong` só no claro via helper local (proposta, sem editar `theme.rs`). |
| LIB-04 | média | aberto | `views/library.rs:109` | Nome de playlist longo pode ocupar a largura toda e empurrar a contagem mono para fora da lateral de 220 px, já que `selectable_label` não trunca. | Truncar o nome com largura máxima (ex.: `ui.add_sized`) ou uma linha customizada com `Label::truncate`. |
| LIB-05 | baixa | aberto | `views/library.rs:416` | O “sem resultados” é inferido de `query` não vazia + lista vazia; uma busca que falhou com lista vazia pode mostrar “Nenhum resultado” enquanto a barra de status mostra o erro. | Sem novo estado para não alterar dados; se necessário, derivar o texto do último evento de busca. |
| LIB-06 | baixa | aberto | `views/library.rs:410` | A promessa de “duração tabular” depende da fonte mono embutida do egui; os assets Geist Mono não existem (UI-02), então os dígitos podem não ser tabulares de fato. | Empacotar a fonte mono definitiva e revisar a coluna. |
| LIB-07 | baixa | aberto | `views/library.rs:295` | O anel de foco por linha só aparece se `Sense::click()` for focável no egui 0.38. A navegação por setas continua com seleção visível de qualquer forma. | Confirmar com Tab em teste `egui_kittest`; se não for focável, usar `Sense::click()` + foco explícito ou `WidgetInfo` com foco. |

## Riscos e pendências

- **Nada executado:** valem LIB-01 e UI-01 da nota da onda 1. A revisão foi estática.
- APIs usadas do egui 0.38 que não têm precedente no repositório: `WidgetInfo::labeled`/`WidgetType::Button`, `Ui::allocate_ui_with_layout` e `Ui::set_width` (LIB-02). As demais já existiam em `lib.rs` ou `theme.rs`.
- Não existem “album cards” neste app; a superfície de álbum/fila ainda não tem tela própria.
- O tema não foi alterado: nenhum token faltou para esta onda.
