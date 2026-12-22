---
type: design
status: proposta
updated: 2026-12-22
tags:
  - rustsound
  - design
---
# Identidade Visual

> **Nova proposta (2026-12-22):** direção editorial inspirada no [talha](https://talha-theta.vercel.app) (produto Ratio). Mantém o conceito de instrumento de precisão, mas troca o grafite-âmbar por papel, tinta, argila e verde. Tokens em [[Design System]].

## Conceito: "instrumento editorial"
RustSound evoca um aparelho de hi-fi bem construído e um caderno de notas bem impresso: superfícies de papel, tipografia nítida, fios finos e um único acento de argila que marca foco, seleção e progresso. Nada de gradientes chamativos, brilho ou cards de marketing.

## Personalidade
- Precisa, silenciosa, confiável.
- Editorial: hierarquia por tipo e espaço em branco, não por cor.
- Quente o suficiente para não parecer um terminal - a argila e o verde lembram medidores analógicos e capas de disco.
- Movimento discreto: transições curtas, sem bounce.

## Paleta
Quatro temas completos, todos com o mesmo formato de token:

- **Claro (papel):** papel marfim #f5f1e8, tinta #141413, argila #b05a3f.
- **Escuro (tinta):** #171614, texto #f3eee3, argila clara #d99a7f.
- **Preto-verde:** #0b0d0b, texto #edf2ea, verde #7fb98d.
- **Branco-verde:** #ffffff, texto #0f1410, verde #3c7a52.

`moss` é o verde secundário; `inverse`/`on_inverse` são a superfície invertida. Papéis semânticos e ratios verificados em [[Design System]]. O acento é único por visão.

## Tipografia
- Display e títulos: **Source Serif 4** (serifada editorial).
- Corpo e UI: **Geist**.
- Micro-rótulos, números e tempo: **Geist Mono**, maiúsculo e espaçado.

**Limitação atual:** as três famílias ainda não estão empacotadas. O egui usa as fontes embutidas até os assets serem adicionados; a hierarquia vem do tamanho e do espaçamento.

## Iconografia
- Biblioteca única, traço consistente (proposta: Lucide, ISC, ou conjunto próprio sobre grade de 16/20 px).
- Ícones só complementam rótulos em tooltips/menus; todo ícone interativo tem nome acessível.
- Micro-rótulos em mono maiúsculo funcionam como "índices de seção" (ex.: `01 / BIBLIOTECA`).

## Gráficos e elementos
- Capa de álbum como principal elemento visual; placeholder gerado a partir de hash do álbum (cor + inicial).
- Medidor de progresso fino com preenchimento no acento.
- Índices de seção (`01 / ...`) e réguas de 1 px organizam o conteúdo.
- Sem visualizador de espectro no MVP (custo contínuo de repaint).

## Temas
- Claro, escuro, preto-verde e branco-verde completos; o usuário escolhe (seletor na barra superior).
- Alto contraste: mapa de cores dedicado (ver [[Acessibilidade]]).

## Anti-referências
Não copiar a estrutura visual de Spotify/Apple Music (cards de marketing, verde/marrom de streaming, navegação de streaming). A inspiração é hi-fi físico, impressão editorial e software de precisão.
