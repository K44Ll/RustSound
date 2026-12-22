---
type: design
status: proposta
updated: 2026-12-22
tags:
  - rustsound
  - design-system
---
# Design System

> **Nova proposta (2026-12-22):** direção editorial inspirada no [talha](https://talha-theta.vercel.app) (produto Ratio) - papel, tinta, um único acento de argila e fios de 1 px. Substitui a paleta âmbar-sobre-grafite de 2026-12-16, que continua no histórico do Git. Ver [[Identidade Visual]].
>
> Implementação: `crates/rustsound-ui/src/theme.rs` (`Palette`, `ThemeKind`, `space`, `radius`, `type_scale`). Nenhuma tela deve escrever cor literal: tudo sai dos tokens.

## Tokens de cor

Quatro temas com o mesmo formato de token. `signal` é o único acento por visão; `moss` é o verde secundário; `inverse`/`on_inverse` são a superfície invertida.

| Token | Claro | Escuro | Preto-verde | Branco-verde | Uso |
|---|---|---|---|---|---|
| paper | #f5f1e8 | #171614 | #0b0d0b | #ffffff | fundo de painéis e da janela |
| raised | #fbf8f1 | #1f1d19 | #121512 | #f5f8f3 | camadas elevadas, popovers, campos |
| ink | #141413 | #f3eee3 | #edf2ea | #0f1410 | texto principal |
| ink_soft | #3c3a34 | #d3cbbb | #c7d0c3 | #3a4238 | texto secundário |
| muted | #6b665c | #a49c8d | #8f9a8d | #687162 | metadados, texto terciário |
| line | #ddd6c6 | #36322b | #252b24 | #e1e5dc | fios, separadores |
| line_strong | #a59d8c | #5f584d | #4b5645 | #a7b0a2 | borda de controle, divisor forte |
| signal | #b05a3f | #d99a7f | #7fb98d | #3c7a52 | acento, foco, seleção |
| signal_deep | #8a4128 | #e6ad92 | #a3d4ae | #1f5233 | acento para texto no tema claro |
| on_signal | #fbf7ef | #171614 | #0b0d0b | #ffffff | texto sobre `signal` |
| moss | #2f4436 | #9dbfa4 | #a9c9a4 | #1f5233 | estado positivo, detalhe verde |
| inverse | #1a1917 | #0c0b0a | #050705 | #0b1a10 | superfície invertida, poços de campo no escuro |
| on_inverse | #f5f1e8 | #f3eee3 | #edf2ea | #f2f7f1 | texto sobre `inverse` |

### Contraste (WCAG 2.x, luminância relativa)

Verificado por testes em `theme.rs` (`text_tokens_meet_aa_on_paper`, `signal_pairs_meet_aa`, `focus_ring_meets_non_text_contrast`):

- `ink`, `ink_soft`, `muted` e o acento de texto passam AA (≥ 4,5:1) sobre `paper` nos quatro temas.
- O anel de foco (`signal` sobre `paper`) passa o mínimo não textual (≥ 3:1) nos quatro temas.
- Exceção documentada: no tema claro, `on_signal` sobre `signal` fica em **4,49:1** - AA apenas para texto grande. Superfícies preenchidas de `signal` com texto normal ficam reservadas a texto grande e ícones nesse tema.
- `line` e `line_strong` são fios decorativos/estruturais; no claro eles ficam abaixo de 3:1. A borda de controles interativos usa `line_strong` em repouso e `signal` em hover/foco, que passa.

Regra: contraste mínimo 4,5:1 para texto normal e 3:1 para texto grande e elementos gráficos essenciais. Nunca depender só de cor para estado - adicionar forma, ícone ou rótulo.

## Espaçamento e proporções

- Base 4 px: 4 · 8 · 12 · 16 · 24 · 32 · 48 · 64 (`space::XS..HUGE`).
- Raio: 6 (controles), 10 (cards), 14 (painéis/diálogos) - `radius::CONTROL/CARD/PANEL`.
- Alvo de interação: 28 px de altura mínima (egui), acima do mínimo de 24 px.
- Altura de linha de faixa: 40 px. Player inferior: ~72 px. Barra lateral: 220 px (mínimo 180).
- Espaçamento entre itens: 8 × 4 px; padding de botão: 8 × 4 px.

## Tipografia

- **Display/títulos:** Source Serif 4.
- **Corpo/UI:** Geist.
- **Micro-rótulos e números/tempo:** Geist Mono, maiúsculo, pequeno, com espaçamento entre letras.
- Escala: 11 (micro), 12 (legenda), 14 (corpo), 18 (título), 22 (seção), 28 (display), 13 (mono) - `type_scale`.
- **Limitação atual:** nenhum arquivo de fonte existe no repositório. O egui usa as fontes embutidas (proporcional e monoespaçada); a hierarquia é feita com tamanho e espaçamento até os assets serem adicionados. Sem binários de fonte no repositório por decisão do restyle.

## Movimento

- 120 ms (`animation_time`) para hover/foco; nada anima continuamente quando ocioso.
- Respeitar "reduzir movimento": quando a opção existir, zerar `animation_time`.

## Estados

- Hover: tinta de `signal` a 20-28 de alfa + borda `signal`.
- Pressed/ativo: tinta de `signal` a 36-48 + borda `signal`.
- Foco: anel de 2 px em `signal` (`selection.stroke`).
- Seleção: preenchimento `signal` translúcido; texto continua em `ink`.
- Desabilitado: `muted` + sem ação; o motivo aparece em hover/tooltip.
- Erro: `signal_deep` no texto + ícone/rótulo; carregando: spinner não bloqueante.

## Regras de consistência

- Um acento por visão. `moss` não compete com `signal`.
- Hierarquia por tipo e fio de 1 px antes de cor.
- Sem gradientes, brilho ou sombra pesada (`window_shadow`/`popup_shadow` = nenhum).
- Um único componente por função, reutilizado.
- Ícones de uma única família e espessura.
- Toda string visível centralizada (i18n futura), com pt-BR inicial.
- Quatro temas sempre testados: claro, escuro, preto-verde e branco-verde.
