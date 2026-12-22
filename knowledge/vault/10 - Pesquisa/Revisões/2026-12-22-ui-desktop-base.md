---
type: revisao-agente
agente: "UI Desktop Base"
rodada: 1
data: 2026-12-22
status: aberta
tags: [rustsound, revisao, ui]
---
# UI Desktop Base - Onda 1 (fundação visual)

Branch `agent/ui-desktop-base`, worktree `/tmp/opencode/wt-ui-desktop-base`. Alvo: fundação de tokens e tema egui; nenhuma tela foi redesenhada.

## O que mudou

- **Novo `crates/rustsound-ui/src/theme.rs`:**
  - `Palette` com os 13 tokens do sistema Ratio (`paper`, `raised`, `ink`, `ink_soft`, `muted`, `line`, `line_strong`, `signal`, `signal_deep`, `on_signal`, `moss`, `inverse`, `on_inverse`) e as quatro paletas `CLARO`, `ESCURO`, `PRETO_VERDE`, `BRANCO_VERDE`.
  - `ThemeKind` (`Claro`, `Escuro` padrão, `PretoVerde`, `BrancoVerde`) com `ALL`, `palette`, `is_dark`, `label` (pt-BR), `style` e `apply`.
  - Escalas `space` (4 px), `radius` (6/10/14) e `type_scale` (11/12/14/18/22/28 + mono 13).
  - Mapeamento para `egui::Visuals`: painel/janela, poço de campo, seleção e anel de foco (2 px), hiperlink, aviso/erro, estados de widget (repouso, hover, ativo, aberto), bordas de 1 px e ausência de sombra.
- **`crates/rustsound-ui/src/lib.rs`:**
  - `pub mod theme; pub use theme::ThemeKind;`.
  - Removidos `rgb`, `apply_spacing` e `apply_palette`; o app agora guarda `theme: ThemeKind` + `applied_theme: Option<ThemeKind>` e reaplica o estilo quando o tema muda.
  - Seletor de tema compacto na barra superior (`ComboBox`, largura 96).
- **Vault:** [[Design System]] e [[Identidade Visual]] reescritos como nova proposta (2026-12-22), com tabela dos quatro temas, contraste, tipografia, espaçamento, raios e estados.

## Pronto para a onda 2

- Tokens e `ThemeKind` importáveis por qualquer tela (`rustsound_ui::theme::*`, `rustsound_ui::ThemeKind`).
- Base para: barra superior editorial, lista de faixas com fio/índice, player inferior, painel de playlists, estados vazios/carregando/erro.
- O seletor de tema permite revisar as quatro paletas manualmente.
- Testes unitários puros em `theme.rs` cobrem AA de texto, o par `signal`/`on_signal`, o anel de foco e o `dark_mode` por tema.

## Riscos e pendências

| ID | Severidade | Status | Descrição |
|---|---|---|---|
| UI-01 | alta | aberto | **Sem toolchain Rust neste sandbox:** `cargo`, `rustc` e `rustfmt` não existem. Nada foi compilado, testado ou passado por clippy. A onda 2 (ou um humano) precisa rodar `cargo fmt --all`, `cargo test --workspace` e `cargo clippy --workspace --all-targets -- -D warnings` antes do merge. |
| UI-02 | média | aberto | Fontes Source Serif 4 / Geist / Geist Mono não existem no repositório; a hierarquia usa as fontes embutidas do egui. Adicionar assets (sem binários no repo, se possível) é trabalho futuro. |
| UI-03 | média | aberto | No tema claro, `on_signal` sobre `signal` = 4,49:1 (AA-large). Evitar texto normal sobre fundo sólido de `signal` no claro; usar `signal_deep` ou texto grande. |
| UI-04 | média | aberto | `line`/`line_strong` não atingem 3:1 no claro. Controles usam `signal` no foco/hover, mas a borda em repouso pode ficar sutil demais para baixa visão. Revisar na onda 2. |
| UI-05 | baixa | aberto | O seletor de tema é o único controle novo; a largura do campo de busca foi reduzida em 100 px para abrir espaço. Validar em 960 px e a 150% de zoom. |
| UI-06 | baixa | aberto | `warn_fg_color` e `error_fg_color` compartilham o acento (a paleta tem um único matiz de alerta). Texto e ícone precisam distinguir os casos. |
