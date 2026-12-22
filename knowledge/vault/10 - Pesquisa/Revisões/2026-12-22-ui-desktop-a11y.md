---
type: revisao-agente
agente: "UI Desktop Acessibilidade"
rodada: 1
data: 2026-12-22
status: aberta
tags: [rustsound, revisao, ui, acessibilidade]
---
# UI Desktop Acessibilidade - Onda 2

Branch `agent/ui-desktop-a11y`, worktree `/tmp/opencode/wt-ui-desktop-a11y`, sobre `agent/ui-desktop-base` (7c72356). Escopo: superfície de ajustes, diálogos e passe transversal de acessibilidade. `theme.rs` **não** foi editado; mudanças de token estão propostas abaixo.

## O que mudou

- **`crates/rustsound-ui/src/a11y.rs` (novo):**
  - Matemática WCAG reutilizável: `relative_luminance`, `contrast_ratio`, `composite_over` (achata tintas translúcidas sobre o fundo), `text_contrast` (`Aa` / `AaLarge` / `Fail`), `non_text_contrast`, `format_ratio` (vírgula pt-BR).
  - `icon_button` (botão só de ícone com nome acessível via `WidgetInfo` + tooltip) e `name_widget` (nome para widgets compostos/`interact`).
  - `FocusReturn` (captura e devolve o foco ao fechar um diálogo) e `modal` (invólucro de `egui::Modal` que reporta `should_close`).
  - `apply_reduced_motion`: zera `animation_time` nos dois estilos do egui.
  - Testes: AA de texto em `paper` e `raised`, anel de foco ≥ 3:1 (inclusive sobre a seleção), tinta sobre seleção ≥ 4,5:1, `on_signal`/`signal`, e um teste de caracterização do achado A11Y-01.
- **`crates/rustsound-ui/src/views/settings.rs` (novo) + `views/mod.rs`:**
  - Modal "Ajustes": tema em rádio com prévia de paleta, detalhes de contraste do tema selecionado, "Reduzir movimento", escala 100/125/150% (`Context::set_zoom_factor`) e confirmação para restaurar padrões.
  - Erro como banner dispensável (não modal): não rouba foco e não interrompe áudio em reprodução.
  - `Preferences` guarda o estado da superfície e reaplica movimento/escala só quando mudam.
- **`crates/rustsound-ui/src/lib.rs`:**
  - `pub mod a11y; pub mod views;`.
  - Botão "Ajustes" na barra superior; atalho Ctrl+F/Cmd+F foca a busca.
  - O tema agora é aplicado por `apply_preferences`, chamado antes e depois da superfície de ajustes.
  - Nome acessível no combo de tema, no campo de nova playlist e nas linhas de faixa; tooltips de motivo para botões desabilitados.
  - Banner de erro alimentado por `Event::Failed` e por falha de envio de comando (o `status` continua igual).
- Sem crates novos. Nenhum `Command`/`Event` novo ou removido.

## Achados

### A11Y-01 - borda de controle em repouso abaixo de 3:1 (alta, aberto)
- Local: `crates/rustsound-ui/src/theme.rs:268` (`border = Stroke::new(1.0, palette.line_strong)`); paletas em `:55`, `:72`, `:87`, `:103`.
- Evidência: contraste de `line_strong` contra `paper`/`raised`: Claro 2,39/2,54; Escuro 2,57/2,40; Preto-verde 2,52/2,38; Branco-verde 2,24/2,09. WCAG 2.2 1.4.11 pede 3:1 para limite de componente.
- Correção: tokens propostos abaixo. O teste `resting_border_gap_is_tracked` falha de propósito quando a correção entrar, para fechar este ID.

### A11Y-02 - `on_signal` sobre `signal` no Claro a 4,49:1 (média, aberto)
- Local: `theme.rs:58` (`on_signal` do Claro) e `theme.rs:376-381` (teste aceita 4,4).
- Evidência: 4,49:1 fica 0,01 abaixo de 4,5. Texto normal sobre superfície sólida de acento no Claro viola AA.
- Correção: `signal` do Claro para `#a9563b` (on_signal 4,82; signal/paper 4,56) **ou** `on_signal` para `#ffffff` (4,79). A primeira mantém o texto quente; a segunda mexe menos no acento. Enquanto não entrar, a UI de ajustes mostra o alerta e reserva o acento sólido a texto grande/ícones.

### A11Y-03 - estado desabilitado sem distinção própria (média, parcial)
- Local: `theme.rs:271-277` (`noninteractive.fg_stroke = ink`) e `theme.rs:279-285` (`inactive.fg_stroke = ink_soft`).
- Evidência: o egui usa `widgets.noninteractive` para controles desabilitados. Como o texto não interativo é `ink` e o habilitado em repouso é `ink_soft`, um botão desabilitado pode parecer **mais** forte que um habilitado. Não há token de "desabilitado".
- Correção: em `theme.rs`, dar ao estado desabilitado um `fg_stroke` próprio (ex.: `muted`) via um escopo de estilo no código, sem rebaixar todos os rótulos; enquanto isso, os `on_disabled_hover_text` explicam o motivo (feito). Proposta de código: helper que abre `ui.scope` e ajusta `widgets.noninteractive.fg_stroke` só em volta do controle desabilitado.

### A11Y-04 - aviso e erro compartilham o mesmo matiz (média, mitigado)
- Local: `theme.rs:263-264`.
- Evidência: `warn_fg_color == error_fg_color == accent_text`. Só a cor não distingue aviso de erro.
- Correção: adoção de ícone + palavra ("⚠ Erro:") em todo texto de erro (feito no banner e nos detalhes de tema); se um segundo matiz for aceitável, propor token `danger`.

### A11Y-05 - texto `muted` sobre preenchimentos de hover/ativo cai abaixo de AA (média, aberto)
- Local: `theme.rs:287-289` (hover 20/28 de alfa) e `:296-297` (ativo 36/48).
- Evidência: composto sobre `raised`, o `muted` fica em Branco-verde 4,30 (hover) e 3,97 (ativo), Escuro 4,34 (ativo), Preto-verde 4,46 (ativo), Claro 4,50 (ativo). O limite para manter `muted` em AA é alfa ≤ 11 no Branco-verde.
- Correção: usar `ink_soft` para texto sobre superfícies ativas, ou limitar a tinta de hover/ativo (≤ 11 no Branco-verde). Não usar `muted` dentro de controles tintados.

### A11Y-06 - linha de faixa sem nome acessível (média, corrigido)
- Local: `lib.rs:556-563` (antes `lib.rs:522`).
- Evidência: `ui.interact` cria um alvo clicável anônimo; o leitor de tela anunciava só "botão".
- Correção: `a11y::name_widget(&response, ...)` com o rótulo da faixa e o sufixo ", selecionada".

### A11Y-07 - controles sem rótulo acessível (média, corrigido)
- Local: combo de tema `lib.rs:292-302`, campo de playlist `lib.rs:315-323`.
- Evidência: o combo expunha só o valor atual; o campo de texto tinha só placeholder.
- Correção: `name_widget("Tema da interface")`, tooltip idêntico e `labelled_by` com "Nome da nova playlist".

### A11Y-08 - sem tratamento de "reduzir movimento" (baixa, corrigido)
- Local: `theme.rs:319` (`animation_time = 0.12`).
- Evidência: o egui não lê a preferência do sistema.
- Correção: opção em Ajustes que aplica `animation_time = 0.0` (via `apply_reduced_motion`). Não persiste entre execuções.

### A11Y-09 - escala de texto não descoberta (baixa, corrigido)
- Local: `theme.rs:322-331`.
- Evidência: o egui responde a Ctrl +/-/0, mas a app não mostrava isso nem oferecia degraus.
- Correção: rádio 100/125/150% em Ajustes (`set_zoom_factor`) + dica dos atalhos. O layout a 150% não foi verificado visualmente.

### A11Y-10 - foco não era devolvido ao fechar diálogos (média, corrigido)
- Local: `lib.rs:583-596` (`apply_preferences`) e `views/settings.rs:108-123`.
- Evidência: não havia diálogo antes; `FocusReturn` garante que o foco volte ao controle de origem. A armadilha de foco em si é a do `egui::Modal` (prende o input), não foi testada em runtime.

### A11Y-11 - seleção da lista de faixas e de playlists só por cor (baixa, aberto)
- Local: `lib.rs:547-552` (preenchimento da linha) e `lib.rs:352-353` (`selectable_label`).
- Evidência: o estado selecionado é um tint de fundo; em daltonismo/deuteranopia ou alto contraste pode sumir.
- Correção: marcador à esquerda (barra de 2 px ou "▶") além do fundo; o nome acessível da linha já diz "selecionada".

### A11Y-12 - diálogos não prendem o foco de forma explícita (média, aberto)
- Local: `a11y.rs:154-164`.
- Evidência: `egui::Modal` bloqueia o input do fundo, mas a armadilha de Tab não foi verificada em runtime; só a devolução de foco é explícita.
- Correção: teste manual com Tab/Shift+Tab e leitor de tela; se o foco escapar, adicionar um filtro de foco no `Memory`.

## Propostas de token (não aplicadas; `theme.rs` fora do escopo)

| ID | Tema | Token | Atual | Proposto | Contraste resultante |
|---|---|---|---|---|---|
| A11Y-01 | Claro | `line_strong` | `#a59d8c` | `#8f887a` | 3,12 (paper) / 3,32 (raised) |
| A11Y-01 | Escuro | `line_strong` | `#5f584d` | `#706960` | 3,34 / 3,11 |
| A11Y-01 | Preto-verde | `line_strong` | `#4b5645` | `#5d6757` | 3,29 / 3,10 |
| A11Y-01 | Branco-verde | `line_strong` | `#a7b0a2` | `#888f84` | 3,33 / 3,11 |
| A11Y-02 | Claro | `signal` | `#b05a3f` | `#a9563b` | on_signal 4,82; paper 4,56 |
| A11Y-02 (alt.) | Claro | `on_signal` | `#fbf7ef` | `#ffffff` | 4,79 |
| A11Y-05 | Branco-verde | tinta hover/ativo | alfa 20/36 | alfa ≤ 11 ou texto `ink_soft` | `muted` volta a ≥ 4,5 |

## Riscos e pendências

- **Sem toolchain Rust no sandbox** (`cargo`/`rustc`/`rustfmt` ausentes): nada foi compilado, testado ou passado por clippy. A revisão foi estática. Rodar `cargo fmt --all`, `cargo test --workspace` e `cargo clippy --workspace --all-targets -- -D warnings` antes do merge.
- APIs do egui 0.38.1 usadas por nome e confirmadas na documentação quando possível: `ModalResponse::should_close`/`inner`, `Context::set_zoom_factor`, `Context::all_styles_mut`. Ainda dependem de compilação: `Response::request_focus`, `Response::on_disabled_hover_text`, `WidgetInfo::labeled` e `Memory::request_focus`.
- Nenhuma sessão com NVDA/Narrator/Inspect: a árvore AccessKit não foi inspecionada; foco, anúncio de estado e Tab não foram verificados em runtime.
- Layout a 125%/150% e nas quatro paletas não foi visto renderizado; os swatches são decorativos e os detalhes de contraste são números calculados, não medições de tela.
- "Reduzir movimento" e a escala não persistem entre execuções (não há `persistence` no app).
- O botão "Ajustes" e o banner de erro mudam a densidade da barra/lateral; conferir em 960 px.
- A11Y-01, A11Y-02 e A11Y-05 só fecham com edição de `theme.rs` (ou decisão registrada em ADR).
