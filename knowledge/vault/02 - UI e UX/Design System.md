---
type: design
status: proposta
updated: 2026-12-16
tags:
  - rustsound
  - design-system
---
# Design System

> Valores de contraste calculados pela fórmula WCAG 2.x (relativa luminância). Ver [[Identidade Visual]].

## Tokens de cor
### Tema escuro (padrão)
| Token | Hex | Uso | Contraste verificado |
|---|---|---|---|
| bg.base | #121316 | fundo da janela | - |
| bg.surface | #1B1D22 | painéis, listas | - |
| text.primary | #ECEDEF | texto principal | 15.86:1 sobre bg.base |
| text.muted | #A0A4AD | secundário | 7.44:1 sobre bg.base |
| accent | #E8A33D | foco, seleção, progresso | 8.61:1 sobre bg.base |
| on-accent | #121316 | texto sobre accent | 8.61:1 |

### Tema claro
| Token | Hex | Uso | Contraste verificado |
|---|---|---|---|
| bg.base | #F7F5F1 | fundo (papel quente) | - |
| bg.surface | #FFFFFF | painéis | - |
| text.primary | #1A1B1E | texto principal | 15.82:1 |
| text.muted | #5B5F66 | secundário | 5.89:1 |
| accent | #9A5B00 | foco, seleção | 4.98:1 |
| on-accent | #FFFFFF | texto sobre accent | 5.43:1 |

Regras: contraste mínimo 4.5:1 para texto normal e 3:1 para texto grande e elementos gráficos essenciais (WCAG AA). Nunca depender só de cor para estado - adicionar forma/ícone/rótulo.

## Espaçamento e proporções
- Base 4 px: 4 · 8 · 12 · 16 · 24 · 32 · 48 · 64.
- Raio: 6 (controles), 10 (cards), 14 (painéis/diálogos).
- Altura de linha de faixa: ~40 px (alvo mínimo de clique 24x24 px, recomendado 32+).
- Player inferior: 72 px. Barra lateral: 220 px (recolhível a 64).

## Tipografia
- UI: Segoe UI Variable (sistema, Windows 11) / Segoe UI (Windows 10) - zero custo de bundle e aparência nativa. Inter (OFL) como alternativa se a GUI exigir fonte embutida.
- Números e tempo: fonte monoespaçada do sistema (Consolas/Cascadia Mono) ou numerais tabulares - evita "pulo" do tempo.
- Escala: 11 (legendas), 12 (corpo pequeno), 14 (corpo), 16 (título de seção), 20 (título de página), 28 (hero).

## Movimento
- 120 ms (hover/foco), 180 ms (transições de painel), 240 ms (diálogos). Easing ease-out.
- Nada anima continuamente quando ocioso. Respeitar "reduzir movimento" do sistema (Slint 1.19 já faz no Windows; em egui tratar manualmente).

## Estados
Hover, pressed, focused (anel accent de 2 px), selected, disabled (muted a 38%), loading (spinner não bloqueante), erro (vermelho + ícone + texto).

## Regras de consistência
- Um único componente por função, reutilizado.
- Ícones de uma única família e espessura.
- Toda string visível centralizada (i18n futura), com pt-BR inicial.
