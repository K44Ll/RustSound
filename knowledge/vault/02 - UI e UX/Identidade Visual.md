---
type: design
status: proposta
updated: 2026-12-22
tags:
  - rustsound
  - design
---
# Identidade Visual

> **Proposta nova (2026-12-22):** direção editorial "papel e tinta" para a casca mobile em Flutter, alinhada ao DNA visual dos produtos Ratio (referência: Talha). A proposta anterior ("instrumento de precisão", âmbar sobre grafite, desktop egui) está preservada no fim da nota. Nada foi aprovado.

## Conceito: "papel e tinta"

RustSound é um caderno de escuta, não um app de streaming. A interface parece impressa em papel quente: fundo `paper`, texto `ink` quase preto, fios finos no lugar de sombras, e um único acento terracota que marca onde o olho deve pousar. A hierarquia vem do tipo e do espaço em branco; a cor vem depois.

Isso conversa com o "instrumento de precisão" anterior: continua sóbrio e calmo, mas troca o grafite tecnológico por matéria editorial. O player é uma página, a capa é a ilustração, o transporte é a legenda.

## Personalidade

- Quieta, editorial, de alta legibilidade.
- Quente sem ser retrô: papel e tinta, não sépia.
- Um acento por tela. Nada de gradiente, brilho ou sombra pesada.
- Movimento discreto, sem bounce.

## Quatro temas

Mesma identidade em quatro temperaturas, todas com contraste AA verificado:

| Tema | Caráter | Fundo | Acento |
|---|---|---|---|
| **Claro** | papel quente, o tema-assinatura | `#f5f1e8` | `#b05a3f` (texto/controle usa `#8a4128`) |
| **Escuro** | grafite quente, para a noite | `#171614` | `#d99a7f` |
| **Preto e verde** | o mais escuro, quase preto esverdeado | `#0b0d0b` | `#7fb98d` |
| **Branco e verde** | branco limpo, verde como acento | `#ffffff` | `#3c7a52` |

Tabela completa de tokens e razões de contraste em [[Design System]].

## Tipografia

- **Display/títulos:** Source Serif 4 (fallback Georgia, serif). Dá o tom editorial.
- **Corpo/UI:** Geist (fallback Roboto, sans-serif). Clara em telas pequenas.
- **Micro-rótulos:** Geist Mono (fallback monospace), caixa alta e espaçada, para índices de seção, duração e legendas.

Sem pacotes de fonte: o app usa o que o sistema tiver e registra a limitação. Fonte nunca é baixada em tempo de execução.

## Iconografia

- Material Icons por padrão enquanto não houver um conjunto próprio.
- Ícone só complementa: todo ícone interativo tem tooltip e nome acessível.
- Ícones decorativos ao lado de texto são escondidos da árvore de acessibilidade.

## Gráficos e elementos

- Capa de álbum como principal elemento visual; placeholder gerado a partir do hash do álbum (cor + inicial).
- Barra de progresso fina, preenchida com `signal`.
- Fios (`line`) separam; nunca caixas com sombra.
- Sem visualizador de espectro no MVP (custo contínuo de repaint).

## Anti-referências

Não copiar a estrutura de Spotify/Apple Music (cards de marketing, verde/marrom de streaming, navegação de vitrine). Também evitar o "kit SaaS": cards idênticos com sombra suave e gradiente decorativo. A referência é editorial impressa e hi-fi físico.

## Acessibilidade

AA em todos os quatro temas (ver [[Design System]]), cor nunca como único sinal, alvos de toque de 48 dp, foco visível, suporte a "reduzir movimento" e a texto ampliado. Ver [[Acessibilidade]].

---

## Proposta anterior (2026-12-16) — mantida para referência

### Conceito: "instrumento de precisão"
RustSound evoca um aparelho de hi-fi bem construído, não um app social de streaming: superfícies calmas, tipografia nítida, um único acento quente que marca foco e progresso. Nada de gradientes chamativos ou cards de marketing.

### Personalidade
- Precisa, silenciosa, confiável.
- Quente o suficiente para não parecer um terminal (acento âmbar/cobre inspirado em medidores analógicos).
- Movimento discreto: transições curtas, sem bounce.

### Paleta
- Escuro padrão: grafite profundo (#121316) com acento âmbar (#E8A33D).
- Claro: papel quente (#F7F5F1) com acento cobre escuro (#9A5B00) para manter contraste.
- Papéis semânticos e ratios verificados em [[Design System]].

### Tipografia
Sistema (Segoe UI Variable) para UI; numerais tabulares/mono para tempo. Ver [[Design System]].

### Iconografia
- Biblioteca única, traço consistente (proposta: Lucide, ISC, ou conjunto próprio sobre grade de 16/20 px).
- Ícones só complementam rótulos em tooltips/menus; todo ícone interativo tem nome acessível.

### Gráficos e elementos
- Capa de álbum como principal elemento visual; placeholder gerado a partir de hash do álbum (cor + inicial) - bonito e leve.
- Medidor de progresso fino com preenchimento accent.
- Sem visualizador de espectro no MVP (custo contínuo de repaint).

### Temas
- Claro e escuro completos; seguir o sistema por padrão.
- Alto contraste: mapa de cores dedicado (ver [[Acessibilidade]]).

### Anti-referências
Não copiar a estrutura visual de Spotify/Apple Music (cards de marketing, verde/marrom, navegação de streaming). A inspiração é hi-fi físico e software de precisão.
