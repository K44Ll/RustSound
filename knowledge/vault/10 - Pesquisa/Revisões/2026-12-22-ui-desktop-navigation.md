---
type: revisao-agente
agente: "UI Desktop Navegação"
rodada: 1
data: 2026-12-22
status: aberta
tags: [rustsound, revisao, ui]
---
# UI Desktop Navegação - Onda 2 (navegação e fila)

Branch `agent/ui-desktop-navigation` (base `agent/ui-desktop-base`, commit 7c72356), worktree `/tmp/opencode/wt-ui-desktop-navigation`. Escopo: barra superior, cabeçalho de seção, painel de fila e atalhos de teclado.

## O que mudou

- **Novo `crates/rustsound-ui/src/views/mod.rs`** e **`crates/rustsound-ui/src/views/navigation.rs`** (módulo de navegação).
- **`crates/rustsound-ui/src/lib.rs`:** apenas `mod views;`, a chamada `views::navigation::top_bar(self, ui)`, `views::navigation::queue_panel(self, ui)` e `views::navigation::section_header(self, ui)`; o método `top_bar` antigo saiu daqui. Nenhum `Command`/`Event` novo, nenhuma mudança em `theme.rs`.
- **Barra superior em duas linhas:** linha 1 com o wordmark "RustSound" e, à direita, seletor de tema + botão "Fila (n)"; linha 2 com o campo de busca e o botão "Buscar". O campo agora calcula a largura descontando o botão, então "Buscar" não é mais empurrado para fora da janela (endereça o UI-05 da fundação).
- **Cabeçalho de seção:** migalha de pão `RUSTSOUND / <seção> / <detalhe>` (Busca/Resultados ou Playlists/nome) e contagem de faixas à direita.
- **Painel de fila à direita (alternável):** lista virtualizável da fila com marcador de faixa atual (`▶` + negrito), itens já tocados em `muted`, contagem no cabeçalho, estado vazio com orientação, e ações "Subir", "Descer", "Remover", "Limpar próximas" que operam sobre a faixa atual.
- **Teclado:** `Ctrl+F` foca a busca; `Delete` remove a linha da fila que está focada; Tab percorre os controles e Enter/Espaço ativam o widget focado (padrão do egui).

## Achados e riscos

| ID | Severidade | Status | Descrição |
|---|---|---|---|
| NAV-01 | alta | aberto | **Sem toolchain Rust neste sandbox** (`cargo`/`rustc`/`rustfmt` ausentes). Nada foi compilado, testado ou passado por clippy. Antes do merge, rodar `cargo fmt --all`, `cargo test --workspace` e `cargo clippy --workspace --all-targets -- -D warnings`. |
| NAV-02 | média | aberto | A ordem de foco (Tab) segue a ordem de criação dos painéis: topo → transporte → playlists → fila → centro (`lib.rs`, `fn ui`). O painel inferior é criado antes dos laterais para continuar ocupando a largura toda; reordenar para um Tab "lógico" mudaria esse layout. |
| NAV-03 | média | aberto | **Voltar/avançar não foi implementado:** não existe estado de histórico de navegação. O cabeçalho mostra só a migalha atual. Para voltar/avançar seria preciso uma pilha de seções (por exemplo em memória do egui) sobre `selected_playlist`/busca. |
| NAV-04 | média | aberto | Reordenar/remover/limpar a fila altera a fila (estado da UI) e espelha o resultado em `tracks` via `sync_list` para a seleção por índice não divergir. Se outra tela passar a usar `tracks` de forma independente da fila, esse espelho pode surpreender. |
| NAV-05 | baixa | aberto | Clicar numa linha da fila seleciona e toca (mesmo comportamento da lista central). Um clique único tem efeito forte; se isso incomodar, trocar para duplo-clique exigiria repensar o alvo das ações de reordenar. |
| NAV-06 | baixa | aberto | O contraste das novas superfícies foi **raciocinado** a partir dos tokens (os testes de `theme.rs` cobrem `ink`/`ink_soft`/`muted`/acento sobre `paper`), mas texto desabilitado (`muted` sobre `raised`) e o fundo de seleção translúcido **não foram medidos**. Verificar nos quatro temas. |
| NAV-07 | baixa | aberto | Os fios (`line`) são sutis no tema Claro (herda o UI-04 da fundação): separadores do painel de fila podem ficar difíceis para baixa visão. |
| NAV-08 | info | aberto | O painel de fila é uma segunda leitura da mesma lista que aparece no centro no início. É intencional: a fila é a ordem de reprodução e pode divergir dos resultados; a alternância mantém ambos acessíveis. |

## Observações

- Um acento por visão: o marcador de faixa atual usa glifo + peso, não cor; o acento aparece só no fundo de seleção do egui.
- Nenhum botão é só ícone: "Fechar", "Subir", "Descer", "Remover", "Limpar próximas" e "Fila (n)" têm texto; tooltips explicam as ações menos óbvias.
- Teste unitário puro adicionado em `navigation.rs` para `truncate` (contagem por caracteres, não bytes).
