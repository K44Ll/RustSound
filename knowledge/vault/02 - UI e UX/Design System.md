---
type: design
status: proposta
updated: 2026-12-22
tags:
  - rustsound
  - design-system
---
# Design System

> **Proposta nova (2026-12-22):** direção editorial "papel e tinta" para a casca mobile em Flutter, derivada do produto de referência Ratio/Talha. A proposta anterior (âmbar sobre grafite, para o desktop egui) está preservada no fim da nota para referência. Nada foi aprovado.
> Valores de contraste calculados pela fórmula WCAG 2.x (luminância relativa). Ver [[Identidade Visual]].

## Tokens de cor: quatro temas

Cada tema tem os mesmos nomes semânticos. Nenhum componente deve usar hex direto: sempre o token.

| Token | claro | escuro | preto-verde | branco-verde |
|---|---|---|---|---|
| `paper` (fundo) | `#f5f1e8` | `#171614` | `#0b0d0b` | `#ffffff` |
| `raised` (painéis, campos) | `#fbf8f1` | `#1f1d19` | `#121512` | `#f5f8f3` |
| `ink` (texto primário) | `#141413` | `#f3eee3` | `#edf2ea` | `#0f1410` |
| `inkSoft` (secundário) | `#3c3a34` | `#d3cbbb` | `#c7d0c3` | `#3a4238` |
| `muted` (terciário, caption) | `#6b665c` | `#a49c8d` | `#8f9a8d` | `#687162` |
| `line` (fio decorativo) | `#ddd6c6` | `#36322b` | `#252b24` | `#e1e5dc` |
| `lineStrong` (fio forte) | `#a59d8c` | `#5f584d` | `#4b5645` | `#a7b0a2` |
| `signal` (acento) | `#b05a3f` | `#d99a7f` | `#7fb98d` | `#3c7a52` |
| `signalDeep` (acento forte) | `#8a4128` | `#e6ad92` | `#a3d4ae` | `#1f5233` |
| `onSignal` | `#fbf7ef` | `#171614` | `#0b0d0b` | `#ffffff` |
| `moss` (secundário) | `#2f4436` | `#9dbfa4` | `#a9c9a4` | `#1f5233` |
| `inverse` | `#1a1917` | `#0c0b0a` | `#050705` | `#0b1a10` |
| `onInverse` | `#f5f1e8` | `#f3eee3` | `#edf2ea` | `#f2f7f1` |
| `danger` (derivado) | `#a33227` | `#e88a7a` | `#e59a8f` | `#a33227` |
| `onDanger` (derivado) | `#ffffff` | `#171614` | `#0b0d0b` | `#ffffff` |

`danger`/`onDanger` não vêm da paleta de referência: foram derivados e verificados para AA. Os demais são exatamente os tokens do produto de referência.

## Contraste verificado (WCAG AA)

Texto normal exige 4.5:1; elementos gráficos essenciais, 3:1.

| Par | claro | escuro | preto-verde | branco-verde |
|---|---|---|---|---|
| `ink` / `paper` | 16.35 | 15.63 | 17.17 | 18.62 |
| `inkSoft` / `paper` | 10.09 | 11.22 | 12.30 | 10.42 |
| `muted` / `paper` | 5.06 | 6.65 | 6.66 | 5.09 |
| `signal` / `paper` | **4.25 (falha AA)** | 7.65 | 8.57 | 5.12 |
| `signalDeep` / `paper` | 6.50 | 9.26 | 11.69 | 9.08 |
| `onSignal` / `signal` | **4.49 (limite)** | 7.65 | 8.57 | 5.12 |
| `onSignal` / `signalDeep` | 6.85 | 9.26 | 11.69 | 9.08 |
| `moss` / `paper` | 9.31 | 8.97 | 10.75 | 9.08 |
| `onInverse` / `inverse` | 15.59 | 17.00 | 17.80 | 16.55 |
| `danger` / `paper` | 6.12 | 7.19 | 8.68 | 6.90 |
| `lineStrong` / `paper` | 2.39 | 2.57 | 2.52 | 2.24 |
| `line` / `paper` | 1.28 | 1.42 | 1.35 | 1.28 |

**Consequências de projeto, não de gosto:**

- No tema claro, `signal` sobre `paper` falha AA (4.25) e `onSignal` sobre `signal` fica no limite (4.49). Por isso o tema claro usa `signalDeep` para texto e controles preenchidos (6.50 / 6.85). Os outros três podem usar `signal` direto.
- `line` e `lineStrong` são **só decorativos** (fios, divisores, contorno de card). Fronteiras funcionais (contorno de campo, botão vazado) usam `muted` (≥5:1) para cumprir o mínimo de 3:1 de elemento gráfico.
- Cor nunca é o único sinal de estado: seleção também muda o ícone à esquerda; erro leva ícone e texto.

## Espaçamento, raios e alvos

- Base 4 px: `xxs 4 · xs 8 · sm 12 · md 16 · lg 24 · xl 32 · xxl 48 · xxxl 64`.
- Raios: `control 6` (campos, botões), `card 10` (cards), `panel 14` (diálogos, bottom sheets), `pill 999` (chips).
- Alvo mínimo de toque: 48 dp (IconButton e botões têm altura mínima 48).
- Cabeçalho de seção: índice + rótulo em mono, ex.: `01 / BIBLIOTECA`.

## Tipografia

| Papel | Família | Fallback | Uso |
|---|---|---|---|
| Display / títulos | Source Serif 4 | Georgia, serif | AppBar, títulos de tela, hero |
| Corpo / UI | Geist | Roboto, sans-serif | Texto, botões, listas |
| Micro-rótulo | Geist Mono | monospace | Seções, duração, legendas em caixa alta com espaçamento |

Escala (px): `display 40 · headline 24 · title 20 · subtitle 16 · body 14 · caption 12 · micro 11`.

**Limitação registrada:** nenhum pacote de fonte é adicionado. O app pede as famílias por nome e cai no que o sistema tiver; baixar fontes em tempo de execução foi descartado (tamanho de APK e offline). Em dispositivo que não tenha Source Serif 4/Geist, a UI usa os fallbacks acima.

## Estados

Hover, pressed, focused (contorno `signal` de 1.6 px no campo, anel de foco padrão no resto), selected (`signal` + ícone), disabled (`muted` sobre `line`), loading (indicador não bloqueante), erro (`danger` + ícone + texto).

## Movimento

120 ms (hover/foco), 180 ms (transições de painel), 240 ms (diálogos), ease-out. Nada anima continuamente quando ocioso. Respeitar "reduzir movimento" do sistema.

## Regras de consistência

- Um componente por função, reutilizado (`TrackTile`, `TransportBar`, `SectionLabel`, `EmptyState`).
- Ícones de uma única família (Material Icons por enquanto) e espessura consistente.
- Toda string visível em pt-BR; identificadores de código em inglês.
- Um acento por tela: `signal` marca o foco/seleção, não decora.

---

## Proposta anterior (2026-12-16, desktop egui) — mantida para referência

### Tokens de cor
#### Tema escuro (padrão)
| Token | Hex | Uso | Contraste verificado |
|---|---|---|---|
| bg.base | #121316 | fundo da janela | - |
| bg.surface | #1B1D22 | painéis, listas | - |
| text.primary | #ECEDEF | texto principal | 15.86:1 sobre bg.base |
| text.muted | #A0A4AD | secundário | 7.44:1 sobre bg.base |
| accent | #E8A33D | foco, seleção, progresso | 8.61:1 sobre bg.base |
| on-accent | #121316 | texto sobre accent | 8.61:1 |

#### Tema claro
| Token | Hex | Uso | Contraste verificado |
|---|---|---|---|
| bg.base | #F7F5F1 | fundo (papel quente) | - |
| bg.surface | #FFFFFF | painéis | - |
| text.primary | #1A1B1E | texto principal | 15.82:1 |
| text.muted | #5B5F66 | secundário | 5.89:1 |
| accent | #9A5B00 | foco, seleção | 4.98:1 |
| on-accent | #FFFFFF | texto sobre accent | 5.43:1 |

Regras: contraste mínimo 4.5:1 para texto normal e 3:1 para texto grande e elementos gráficos essenciais (WCAG AA). Nunca depender só de cor para estado - adicionar forma/ícone/rótulo.

### Espaçamento e proporções
- Base 4 px: 4 · 8 · 12 · 16 · 24 · 32 · 48 · 64.
- Raio: 6 (controles), 10 (cards), 14 (painéis/diálogos).
- Altura de linha de faixa: ~40 px (alvo mínimo de clique 24x24 px, recomendado 32+).
- Player inferior: 72 px. Barra lateral: 220 px (recolhível a 64).

### Tipografia
- UI: Segoe UI Variable (sistema, Windows 11) / Segoe UI (Windows 10) - zero custo de bundle e aparência nativa. Inter (OFL) como alternativa se a GUI exigir fonte embutida.
- Números e tempo: fonte monoespaçada do sistema (Consolas/Cascadia Mono) ou numerais tabulares - evita "pulo" do tempo.
- Escala: 11 (legendas), 12 (corpo pequeno), 14 (corpo), 16 (título de seção), 20 (título de página), 28 (hero).

### Movimento
- 120 ms (hover/foco), 180 ms (transições de painel), 240 ms (diálogos). Easing ease-out.
- Nada anima continuamente quando ocioso. Respeitar "reduzir movimento" do sistema (Slint 1.19 já faz no Windows; em egui tratar manualmente).

### Estados
Hover, pressed, focused (anel accent de 2 px), selected, disabled (muted a 38%), loading (spinner não bloqueante), erro (vermelho + ícone + texto).

### Regras de consistência
- Um único componente por função, reutilizado.
- Ícones de uma única família e espessura.
- Toda string visível centralizada (i18n futura), com pt-BR inicial.

## Implementação desktop (egui)

Os mesmos tokens vivem em `crates/rustsound-ui/src/theme.rs` (`Palette`, `ThemeKind`, `space`, `radius`, `type_scale`). Nenhuma tela escreve cor literal: tudo sai dos tokens. O anel de foco usa `signal_deep` para manter 3:1 sobre a superfície de seleção.
