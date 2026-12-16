---
type: design
status: proposta
updated: 2026-12-16
tags:
  - rustsound
  - design
---
# Identidade Visual

## Conceito: "instrumento de precisão"
RustSound evoca um aparelho de hi-fi bem construído, não um app social de streaming: superfícies calmas, tipografia nítida, um único acento quente que marca foco e progresso. Nada de gradientes chamativos ou cards de marketing.

## Personalidade
- Precisa, silenciosa, confiável.
- Quente o suficiente para não parecer um terminal (acento âmbar/cobre inspirado em medidores analógicos).
- Movimento discreto: transições curtas, sem bounce.

## Paleta
- Escuro padrão: grafite profundo (#121316) com acento âmbar (#E8A33D).
- Claro: papel quente (#F7F5F1) com acento cobre escuro (#9A5B00) para manter contraste.
- Papéis semânticos e ratios verificados em [[Design System]].

## Tipografia
Sistema (Segoe UI Variable) para UI; numerais tabulares/mono para tempo. Ver [[Design System]].

## Iconografia
- Biblioteca única, traço consistente (proposta: Lucide, ISC, ou conjunto próprio sobre grade de 16/20 px).
- Ícones só complementam rótulos em tooltips/menus; todo ícone interativo tem nome acessível.

## Gráficos e elementos
- Capa de álbum como principal elemento visual; placeholder gerado a partir de hash do álbum (cor + inicial) - bonito e leve.
- Medidor de progresso fino com preenchimento accent.
- Sem visualizador de espectro no MVP (custo contínuo de repaint).

## Temas
- Claro e escuro completos; seguir o sistema por padrão.
- Alto contraste: mapa de cores dedicado (ver [[Acessibilidade]]).

## Anti-referências
Não copiar a estrutura visual de Spotify/Apple Music (cards de marketing, verde/marrom, navegação de streaming). A inspiração é hi-fi físico e software de precisão.
