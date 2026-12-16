---
agente: "02"
papel: Visual Designer
projeto: RustSound
data: 2026-12-16
status: proposta
tags:
  - rustsound
  - design-visual
  - design-system
  - tokens
  - acessibilidade
  - windows
---

# Agente 02 — Visual Designer

**Missão:** definir a direção artística original do RustSound, paletas com contraste verificado, tipografia, iconografia, movimento, componentes e arquitetura de tokens. **Fase:** planejamento; nenhum código foi escrito. **Alinhamento:** [[Agente 01 - UI-UX Designer]], [[Agente 09 - Accessibility Specialist]], [[Agente 03 - Performance Engineer]] e as notas [[Identidade Visual]], [[Design System]], [[Componentes]] e [[Acessibilidade]].

## 0. Convenções

| Rótulo | Significado |
|---|---|
| **[F]** | Fato verificável: norma, licença, documentação oficial ou valor calculado por fórmula pública. |
| **[H]** | Hipótese: crença de design a validar com usuários ou protótipo. |
| **[R]** | Recomendação: decisão proposta para o MVP. |
| **[Q]** | Questão em aberto: depende de produto, pesquisa, medição ou outro agente. |

Os índices de contraste marcados como calculados foram obtidos pela fórmula de luminância relativa da WCAG 2.2 sobre os hexadecimais desta nota, em 2026-12-16. Contraste calculado não substitui verificação em tela: antialiasing, espessura de traço e brilho do monitor alteram a legibilidade percebida.

---

## 1. Resumo executivo

O RustSound não deve parecer um serviço de streaming, e sim **um instrumento de escuta**: um chassi grafite silencioso, uma agulha âmbar que só se move quando há sinal, tipografia nítida e superfícies calmas. A direção proposta chama-se **Bancada Âmbar** — hi-fi de precisão encontra papel quente. Ela é original porque recusa os três clichês do gênero: capa gigante de marketing, cartões flutuantes e verde de streaming; no lugar, usa hierarquia tipográfica, um único acento funcional e bordas de 1 px como se fossem painéis de equipamento.

A paleta escura é o tema padrão; a clara é "papel quente", não branco frio. Todos os pares de texto essenciais passam AA, com folga; os pares que não passam estão explicitamente restritos a uso decorativo ou a texto grande. O sistema de tokens tem três camadas para que a troca de tema nunca toque em componentes.

**O que este relatório fecha:** conceito e personalidade, escala tipográfica, espaçamento, raios, elevação, movimento, catálogo de componentes e arquitetura de tokens. **O que deixa aberto:** fonte final (embutida ou do sistema), barra de título nativa ou própria, densidade padrão e tema de alto contraste dedicado.

---

## 2. Conceito e personalidade

### 2.1 Conceito: "Bancada Âmbar"

[R] RustSound é uma **bancada de escuta**: o lugar onde a música é examinada com calma, não consumida em feed. A metáfora é física e não nostálgica: medidores analógicos, chassi escovado, LED de sinal, papel de anotação. Ela orienta decisões concretas:

- **O acento é sinal, não marca.** O âmbar aparece onde há foco, seleção, progresso ou reprodução. Fora disso, a tela é neutra. Isso dá ao usuário uma leitura instantânea de "onde estou".
- **A capa é o único objeto "grande".** Nada de heróis, banners ou cards promocionais competindo com a biblioteca.
- **Superfícies planas com bordas finas.** Sem vidro fosco, sem blur, sem gradientes decorativos. A profundidade vem de degraus de cor e de uma sombra só em sobreposições.
- **Números alinhados.** Tempo, contagem e progresso usam numerais tabulares; nada "pula" quando o relógio muda.

### 2.2 Personalidade

| Traço | Como aparece |
|---|---|
| **Precisa** | Grade de 4 px, ícones de traço uniforme, alinhamento óptico, contraste medido. |
| **Silenciosa** | Sem animação ociosa, sem ruído visual, sem badges vermelhos de engajamento. |
| **Calorosa** | Âmbar/cobre e papel quente em vez de cinza azulado; cantos suavemente arredondados. |
| **Confiável** | Estados explícitos, erros que explicam, nada destrutivo sem desfazer. |
| **Nativa** | Comporta-se como app Windows: atalhos, diálogos, DPI, alto contraste, teclas de mídia. |

### 2.3 Anti-referências [R]

Não copiar do Spotify/Apple Music: hero com capa enorme e gradiente, carrosséis de "feito para você", botões verdes, navegação por cards de marketing, tipografia display pesada. Também não copiar o "terminal estético": fundo preto puro, verde-fósforo, monoespaçada em tudo. O alvo é o meio: **hi-fi físico + software de precisão**.

### 2.4 Motivos visuais assinatura

1. **Linha de sinal:** filete de 2 px âmbar no item ativo da sidebar, na faixa em reprodução e no anel de foco. É o mesmo gesto em três lugares.
2. **Agulha de VU como ícone de progresso:** o preenchimento da barra de progresso é chapado, sem gradiente; a única "agulha" animada é o indicador de posição no seek.
3. **Monograma de capa:** quando não há arte, um retângulo com cor derivada de hash do álbum + inicial do título, em vez de imagem genérica.
4. **Papel quente:** o tema claro usa off-white amarelado (#F7F5F1), nunca #FFF puro como fundo de janela.

---

## 3. Princípios de direção artística

1. **Conteúdo antes de cromo.** A biblioteca ocupa a tela; controles são finos e persistentes.
2. **Um acento, uma função.** Âmbar só para foco, seleção, progresso, reprodução e ação primária.
3. **Hierarquia por tipografia e espaço**, não por cor, sombra ou tamanho exagerado.
4. **Plano por padrão, elevado por exceção.** Só modal, toast e menu flutuante ganham sombra.
5. **Movimento é feedback.** Toda animação tem propósito, dura menos de 250 ms e nunca roda quando o app está ocioso.
6. **Contraste é requisito, não estética.** Nenhum par essencial abaixo de 4,5:1 para texto e 3:1 para UI.
7. **Estado nunca só por cor.** Reproduzindo, erro, seleção e shuffle têm ícone, forma ou rótulo além da cor.
8. **DPI é parte do desenho.** Layout em unidades lógicas, traços snapados ao pixel físico, testado a 200% e em dois monitores.

---

## 4. Paleta

### 4.1 Primitivos

**Grafite (base do tema escuro)**

| Primitivo | Hex | Papel |
|---|---|---|
| ink-950 | `#0E0F12` | fundo atrás da janela, scrim de modal |
| ink-900 | `#121316` | fundo da aplicação |
| ink-850 | `#17191D` | faixa de topo / sidebar |
| ink-800 | `#1B1D22` | superfície de painel e lista |
| ink-750 | `#21242A` | hover de linha |
| ink-700 | `#262A31` | superfície elevada, card |
| ink-600 | `#33373F` | borda decorativa |
| ink-500 | `#4A4F59` | borda forte decorativa |
| ink-450 | `#6B7079` | borda interativa, texto desabilitado |
| ink-300 | `#8A8F98` | texto terciário |
| ink-200 | `#A0A4AD` | texto secundário |
| ink-050 | `#ECEDEF` | texto primário |

**Âmbar (acento do tema escuro)**

| Primitivo | Hex | Papel |
|---|---|---|
| amber-300 | `#F7C97F` | realce em hover de acento |
| amber-400 | `#F2B65C` | acento hover |
| amber-500 | `#E8A33D` | acento padrão |
| amber-700 | `#B77B22` | acento pressionado |
| amber-900 | `#3A2C14` | fundo de seleção |

**Papel (base do tema claro)**

| Primitivo | Hex | Papel |
|---|---|---|
| paper-50 | `#FFFFFF` | superfície de painel |
| paper-100 | `#F7F5F1` | fundo da aplicação |
| paper-200 | `#EFECE6` | superfície elevada / hover |
| paper-300 | `#E4E0D8` | preenchimento sutil |
| paper-400 | `#DCD6CC` | borda decorativa |
| paper-500 | `#B4AC9E` | borda forte decorativa |
| paper-550 | `#857D70` | borda interativa |
| paper-600 | `#8A8275` | texto terciário (restrito) |
| paper-700 | `#5B5F66` | texto secundário |
| paper-900 | `#1A1B1E` | texto primário |

**Cobre (acento do tema claro)**

| Primitivo | Hex | Papel |
|---|---|---|
| copper-100 | `#F3E7D3` | fundo de seleção |
| copper-600 | `#9A5B00` | acento padrão |
| copper-700 | `#7A4800` | acento hover/pressionado |

**Status (variantes por tema)**

| Papel | Escuro | Claro |
|---|---|---|
| danger | `#E5645C` | `#B3261E` |
| success | `#5FBF8A` | `#1E6B45` |
| info | `#6EA8E8` | `#1F5C9E` |
| warning | `#E8A33D` | `#9A5B00` |

### 4.2 Tema escuro "Grafite" — mapeamento semântico e contrastes calculados

| Token semântico | Hex | Sobre | Contraste | Uso |
|---|---|---|---|---|
| `bg.base` | `#121316` | — | — | janela |
| `bg.surface` | `#1B1D22` | — | — | painéis, listas |
| `bg.raised` | `#262A31` | — | — | cards, menus |
| `bg.hover` | `#21242A` | — | — | hover de linha |
| `bg.selected` | `#3A2C14` | — | — | linha/item selecionado |
| `text.primary` | `#ECEDEF` | base / surface / raised | **15,86 / 14,39 / 12,30:1** | corpo e títulos |
| `text.secondary` | `#A0A4AD` | base / surface / raised | **7,44 / 6,75 / 5,77:1** | metadados |
| `text.tertiary` | `#8A8F98` | base | **5,72:1** | legendas |
| `text.disabled` | `#6B7079` | base | 3,73:1 | só estado desabilitado, nunca informação |
| `accent` | `#E8A33D` | base / surface / raised | **8,61 / 7,82 / 6,68:1** | foco, progresso, primário |
| `accent.hover` | `#F2B65C` | base | **10,28:1** | hover |
| `on-accent` | `#121316` | accent | **8,61:1** | texto sobre botão âmbar |
| `focus.ring` | `#E8A33D` | base / surface / selected | ≥ 6,28:1 | anel de foco |
| `border.subtle` | `#33373F` | surface | 1,41:1 | divisor decorativo (não é limite de controle) |
| `border.interactive` | `#6B7079` | surface | **3,39:1** | limite de input/controle |
| `danger` | `#E5645C` | base / surface | **5,58 / 5,07:1** | erro |
| `success` | `#5FBF8A` | base | **8,23:1** | confirmação |
| `info` | `#6EA8E8` | base | **7,46:1** | informação |
| `text.on-selected` | `#ECEDEF` | selected | **11,56:1** | texto em seleção |
| `accent.on-selected` | `#E8A33D` | selected | **6,28:1** | ícone em seleção |

### 4.3 Tema claro "Papel" — mapeamento semântico e contrastes calculados

| Token semântico | Hex | Sobre | Contraste | Uso |
|---|---|---|---|---|
| `bg.base` | `#F7F5F1` | — | — | janela |
| `bg.surface` | `#FFFFFF` | — | — | painéis, listas |
| `bg.raised` | `#EFECE6` | — | — | cards, menus |
| `bg.hover` | `#EFECE6` | — | — | hover de linha |
| `bg.selected` | `#F3E7D3` | — | — | seleção |
| `text.primary` | `#1A1B1E` | base / surface / raised | **15,82 / 17,22 / 14,61:1** | corpo e títulos |
| `text.secondary` | `#5B5F66` | base / surface / raised | **5,89 / 6,42 / 5,44:1** | metadados |
| `text.tertiary` | `#8A8275` | base | 3,49:1 | **restrito**: só texto grande (≥ 24 px ou 18,66 px negrito) ou elemento não textual |
| `accent` | `#9A5B00` | base / surface / raised | **4,98 / 5,43 / 4,60:1** | foco, progresso, primário |
| `accent.hover` | `#7A4800` | base | **7,00:1** | hover |
| `on-accent` | `#FFFFFF` | accent | **5,43:1** | texto sobre botão cobre |
| `focus.ring` | `#9A5B00` | base / surface / selected | ≥ 4,44:1 | anel de foco |
| `border.subtle` | `#DCD6CC` | surface | 1,44:1 | divisor decorativo |
| `border.interactive` | `#857D70` | base / surface | **3,73 / 4,07:1** | limite de input/controle |
| `danger` | `#B3261E` | base / surface | **6,00 / 6,54:1** | erro |
| `success` | `#1E6B45` | base | **5,94:1** | confirmação |
| `info` | `#1F5C9E` | base | **6,26:1** | informação |
| `text.on-selected` | `#1A1B1E` | selected | **14,09:1** | texto em seleção |
| `accent.on-selected` | `#9A5B00` | selected | 4,44:1 | ícone em seleção (≥ 3:1, ok para ícone) |

### 4.4 Regras de cor [R]

- **Texto normal** exige ≥ 4,5:1; **texto grande** (≥ 24 px, ou ≥ 18,66 px em negrito) e **ícones/limites essenciais** exigem ≥ 3:1. [F] WCAG 2.2 (1.4.3, 1.4.11).
- `border.subtle` é puramente decorativo. Se a borda for a única indicação de um controle (ex.: campo de busca sem preenchimento), usar `border.interactive`.
- `text.tertiary` no tema claro só em tamanho grande; para legendas pequenas, usar `text.secondary`.
- Nunca usar `text.disabled` para informação necessária; ele é apenas estado.
- Capas coloridas não podem "tingir" o texto: superfícies de texto são sempre opacas ou têm scrim ≥ 60% de `ink-950`.
- Estado de reprodução: âmbar + ícone + (opcional) barra; nunca só a cor.
- Erro: `danger` + ícone + texto; nunca vermelho sozinho.

---

## 5. Tipografia

### 5.1 Famílias e licenças

| Uso | Fonte | Licença | Situação |
|---|---|---|---|
| UI e texto | **Inter** | SIL Open Font License 1.1 | [F] embutível; [R] padrão |
| Fallback nativo | **Segoe UI Variable** / Segoe UI | Proprietária Microsoft | [F] presente no Windows; não redistribuir |
| Números e tempo | **Inter com numerais tabulares** (`tnum`) | OFL 1.1 | [R] evita segunda fonte |
| Monoespaçada (dev/logs, futuro) | **JetBrains Mono** ou **Cascadia Mono** | OFL 1.1 | [F]; fora da UI do MVP |
| Ícones | ver §7 | — | — |

[R] Embutir Inter e usar Segoe como fallback melhora consistência entre Windows 10 e 11, mas aumenta o binário e o atlas de fontes. [Q] Se o orçamento de tamanho apertar, usar só Segoe UI Variable no MVP e reservar Inter para uma opção de "fonte do app".

### 5.2 Escala

| Token | Tamanho / entrelinha | Peso | Uso |
|---|---|---|---|
| `font.display` | 28 / 34 | 600 | título de Now Playing, boas-vindas |
| `font.title` | 20 / 26 | 600 | título de página/álbum |
| `font.section` | 16 / 22 | 600 | seção, cabeçalho de painel |
| `font.body` | 14 / 20 | 400 | texto e linhas padrão |
| `font.body-strong` | 14 / 20 | 600 | título de faixa, item ativo |
| `font.small` | 12 / 16 | 400 | metadados, duração, contagem |
| `font.caption` | 11 / 14 | 500 | rótulos uppercase, legendas |

Regras: entrelinha mínima de 1,4× para texto corrido; no máximo duas famílias; pesos 400/500/600 apenas; letra uppercase só na legenda, com `+0.06em` de espaçamento; tracking negativo (−0,01em) apenas em `display` e `title`. [R] Nunca texto abaixo de 11 px lógicos; 12 px é o piso para informação, 14 px o padrão.

---

## 6. Espaçamento, raios e elevação

### 6.1 Espaçamento [R]

Base de 4 px: `space-0` 0 · `space-1` 4 · `space-2` 8 · `space-3` 12 · `space-4` 16 · `space-5` 20 · `space-6` 24 · `space-8` 32 · `space-10` 40 · `space-12` 48 · `space-16` 64.

| Contexto | Valor |
|---|---|
| Padding interno de linha de lista | 8 horizontal, 0 vertical (altura fixa) |
| Padding de painel | 16–24 |
| Gutter de grade de álbuns | 16 |
| Separação entre seções | 24–32 |
| Margem de conteúdo | 24 (mínimo 16 a 125% de DPI) |
| Gap entre ícone e rótulo | 8 |
| Gap entre botões de ação | 8 |

### 6.2 Raios

`radius-1` 4 (badge, chip) · `radius-2` 6 (botão, input) · `radius-3` 8 (linha, card) · `radius-4` 12 (painel) · `radius-5` 16 (diálogo) · `radius-full` (pílula, avatar). [R] Capas de álbum usam 8; botão de play circular usa `full`.

### 6.3 Elevação

| Nível | Escuro | Claro | Uso |
|---|---|---|---|
| 0 | `bg.base` | `bg.base` | janela |
| 1 | `bg.surface` + borda 1 px | `bg.surface` + borda 1 px | painéis, sidebar |
| 2 | `bg.raised` + borda 1 px | `bg.surface` + sombra `0 1px 2px rgba(26,27,30,.08)` | card, menu |
| 3 | `bg.raised` + sombra `0 4px 12px rgba(0,0,0,.40)` | `bg.surface` + sombra `0 4px 12px rgba(26,27,30,.10)` | popover |
| 4 | `bg.raised` + sombra `0 8px 24px rgba(0,0,0,.45)` | `bg.surface` + sombra `0 12px 32px rgba(26,27,30,.18)` | modal, toast |

[F] Sombra em fundo escuro é pouco percebida; por isso o tema escuro usa **degraus de superfície + borda** como principal sinal de elevação. [R] Não empilhar mais de dois níveis de elevação visíveis ao mesmo tempo.

---

## 7. Iconografia

### 7.1 Família e licenças

| Conjunto | Licença | Estilo | Veredito |
|---|---|---|---|
| **Lucide** | ISC | traço 1,5–2 px, grade 24 | [R] padrão: consistente, permissivo, bom em tamanho pequeno |
| Phosphor | MIT | traço/preenchido, múltiplos pesos | reserva se precisar de variantes |
| Tabler Icons | MIT | traço uniforme | reserva |
| Material Symbols | Apache 2.0 | preenchido/outline | só se a GUI exigir glifos específicos |

[F] Lucide é ISC; Phosphor e Tabler são MIT; Material Symbols é Apache 2.0. Todas permitem uso comercial e redistribuição com atribuição nos termos da licença. [R] Incluir `THIRD_PARTY_NOTICES` com a licença dos ícones e das fontes.

### 7.2 Regras

- Grade 24, tamanhos 16 (dentro de linha), 18 (sidebar), 20 (toolbar), 24 (ações principais). Traço 1,5 px em 20 px; 2 px em 24 px.
- Ícone interativo sempre tem nome acessível e tooltip; preferir ícone + rótulo na sidebar e em ações destrutivas.
- Ícones de estado (play, pause, shuffle, repeat, volume, erro) precisam ser distintos em escala de cinza.
- Nunca misturar famílias; nunca esticar ou rotacionar ícone fora de 90°.
- O ícone de "tocando" é estático por padrão; a variante animada de equalizador é opcional e só roda quando visível (§9).

---

## 8. Movimento

### 8.1 Tokens

| Token | Duração | Curva | Uso |
|---|---|---|---|
| `motion.instant` | 0 ms | — | troca de conteúdo, scroll |
| `motion.fast` | 90 ms | `cubic-bezier(0.2, 0, 0, 1)` | hover, pressed |
| `motion.base` | 140 ms | `cubic-bezier(0.2, 0, 0, 1)` | foco, toggle, seleção |
| `motion.moderate` | 200 ms | `cubic-bezier(0.2, 0, 0, 1)` | painel lateral, fila |
| `motion.slow` | 240 ms | entrada `cubic-bezier(0.05, 0.7, 0.1, 1)`; saída `cubic-bezier(0.3, 0, 1, 1)` | diálogo, toast |

### 8.2 Regras e restrições de performance [R]

1. **Nada anima continuamente quando ocioso.** Sem shimmer, pulso, partículas ou espectro no MVP. [F] O egui só repinta sob interação ou animação; animação contínua é o principal risco de CPU/bateria ([[Agente 03 - Performance Engineer]]).
2. Animar apenas **opacidade e transformação**; nunca altura de linha, largura de coluna ou layout de lista virtualizada.
3. Barra de progresso atualiza no máximo a **10 Hz**; o valor textual (tempo) a 1 Hz.
4. Indicador de "tocando" animado, se existir: ≤ 8 fps, só quando visível, sem alocação por frame, para com janela minimizada ou "reduzir movimento".
5. Crossfade de capa: 120 ms de opacidade; texto nunca espera a imagem.
6. Diálogos entram com fade + 4 px de deslocamento vertical, não com escala.
7. **Reduzir movimento:** todo token vira 0 ms, exceto progresso essencial. [F] No Windows, ler `SPI_GETCLIENTAREAANIMATION` (Configurações → Acessibilidade → Efeitos visuais) ([[Agente 09 - Accessibility Specialist]]).
8. Orçamento: nenhuma animação pode empurrar o frame p95 acima de 4 ms na máquina esperada (meta do Agente 03).

---

## 9. Componentes-chave

Todos os componentes herdam estados de `hover`, `pressed`, `focused`, `selected`, `disabled`, `loading` e `error`, com foco visível de 2 px + 2 px de offset. Alturas e larguras são unidades lógicas (§12).

### 9.1 App shell

Grade: `sidebar (232 | 64) · conteúdo (flex) · painel direito (320, opcional)`; `topbar` 56; `player bar` 72 na base. Janela mínima 960×600; abaixo disso, o painel direito vira overlay e a sidebar colapsa. Papel acessível: `window`, com regiões nomeadas ("Navegação", "Conteúdo", "Reprodução").

### 9.2 Sidebar

- Largura 232 expandida / 64 colapsada; padding 12; grupos com legenda uppercase 11.
- Item: altura 36, raio 8, ícone 18 + rótulo 14, gap 8. Hover `bg.hover`; ativo `bg.selected` + filete âmbar de 2 px à esquerda + rótulo `body-strong`.
- Contador de fila em pílula discreta, não badge vermelho.
- Rodapé: progresso de varredura em texto 12 + barra fina; configurações.
- Acessível: lista de navegação; cada item é botão com nome; estado atual anunciado (`aria-current` equivalente).
- Colapsada: só ícones com tooltip; nunca esconder o filete ativo.

### 9.3 Top bar

- Altura 56; fundo `bg.base` com borda inferior `border.subtle`.
- Anatomia: voltar/avançar (32×32), título da vista (20/26, 600, truncado), espaço flexível, busca (máx. 360), ações à direita.
- Busca: input 32 de altura, raio 6, ícone 16, placeholder "Buscar (Ctrl+K)", borda `border.interactive`; foco com anel âmbar.
- Botões de ícone 32×32; nunca só ícone sem tooltip.
- Acessível: `toolbar`; ordem de tab lógica; Esc limpa busca.

### 9.4 Track list

- Cabeçalho fixo de 32 px, legenda 11 uppercase, colunas ordenáveis com indicador de seta.
- Linha: 40 px confortável / 32 px compacta. Colunas: indicador (40) · título (flex, mín. 160) · artista (22%) · álbum (22%) · duração (72, direita, tabular).
- Estados: hover `bg.hover`; seleção `bg.selected`; tocando: filete âmbar 2 px + ícone estático + título `body-strong`; erro: ícone e texto `danger` + motivo em tooltip.
- Sem zebra; divisor de 1 px `border.subtle` só entre grupos, não em toda linha (ruído).
- Duplo clique/Enter toca; setas navegam; Home/End; Ctrl+A seleciona tudo; Del remove com desfazer.
- Virtualizada: altura fixa, chave por ID, foco preservado ao rolar. [F] Expor posição e tamanho do conjunto para leitores de tela ([[Agente 09 - Accessibility Specialist]]).
- Performance: nenhuma alocação por frame; sem relayout global; capa da linha não é decodificada na thread de UI.

### 9.5 Album grid

- Card mínimo 168 px, capa 1:1 raio 8, gap 16, colunas por `auto-fill`.
- Título 14/20, uma linha com reticências; artista 12 `text.secondary`.
- Hover/foco: botão de play 32 px circular âmbar no canto inferior direito da capa, com fade de 90 ms; em touch, sempre visível.
- Capa ausente: monograma + cor de hash; fade-in de 120 ms quando decodificada.
- Acessível: cada card é link/botão com nome "Tocar álbum X de Y"; o botão de play interno tem nome próprio e não aninha foco confuso.

### 9.6 Now playing

- Painel direito 320 (ou overlay), fundo `bg.surface`.
- Anatomia: capa (mín. 144, máx. 256) · título 20/26 · artista 14 · álbum 12 · seek · controles (anterior 32, play 48, próximo 32) · volume · botões "Fila" e "Abrir álbum".
- O botão play é a única superfície âmbar cheia da tela; pause usa o mesmo círculo.
- Sem reprodução: estado vazio com "Nada tocando" e CTA para a biblioteca.
- Acessível: grupo nomeado; mudanças de faixa anunciadas em live region sem mover foco.

### 9.7 Queue

- Seções: "Tocando agora" (1 linha, destaque), "A seguir" (contexto + manual), "Contexto".
- Linha 36; capa 28; título 14; artista 12; remover e arrastar aparecem no hover/foco (também acessíveis por menu de contexto e Ctrl+↑/↓).
- Cabeçalho de seção com contagem; "Limpar" com confirmação e desfazer.
- Estado vazio: "Nada na fila." + "Tocar um álbum".
- Acessível: lista; itens reordenáveis anunciam posição; remoção não rouba foco.

### 9.8 Modais e diálogos

- Largura máx. 480; raio 16; padding 24; título 20; corpo 14; ações alinhadas à direita, primária âmbar, secundária fantasma.
- Scrim `ink-950` a 60%, **sem blur** (custo de GPU e ruído). Foco preso; Esc fecha; foco volta ao gatilho.
- Só confirmações destrutivas e entradas curtas usam modal. Configurações é página. [R]
- Acessível: `dialog` com nome; botão destrutivo nomeado pelo efeito ("Excluir playlist", não "OK").

### 9.9 Toasts

- Canto superior direito do conteúdo; largura máx. 360; raio 10; padding 12; barra de status de 3 px à esquerda; ícone 16 + mensagem 13 + ação.
- Duração 4 s (erro com ação: 8 s ou até dismiss); máx. 3 empilhados; hover pausa.
- Não roubam foco; `live region` polida. Erros persistentes vão para banner, não toast.
- Desfazer é a ação padrão de remoções.

### 9.10 Empty states

- Sem ilustração pesada: ícone de linha 48–64 em `text.tertiary`, título 16/22 600, corpo 13–14 `text.secondary` (máx. 52 caracteres por linha), ação primária e, no máximo, uma secundária.
- Exemplos: biblioteca ("Sua música, na sua máquina." → Adicionar pasta / arraste uma pasta), playlist vazia, fila vazia, busca sem resultado (mostra o termo e limpar).
- Acessível: título é cabeçalho; a ação é o próximo tab.

### 9.11 Player bar

- Altura 72; fundo `bg.surface` com borda superior; capa 48, título 14, artista 12; centro com anterior/play/próximo e seek; direita com volume, fila, expandir.
- Seek: trilha 4 px, preenchimento âmbar, thumb 12 no hover/foco; arrastar mostra destino; setas ±5 s, Shift ±30 s.
- Volume 0–100 com mute que lembra o nível anterior.
- Nunca desaparece; em janela estreita, esconde rótulos e mantém controles essenciais.

---

## 10. Arquitetura de tokens em três camadas

```
primitivo  →  semântico  →  componente
(hex, px)     (papel)        (uso)
```

### 10.1 Camada 1 — Primitivos

Valores brutos, sem significado de uso: `color.ink.900 = #121316`, `color.amber.500 = #E8A33D`, `space.4 = 16`, `radius.3 = 8`, `font.size.3 = 14`, `duration.2 = 140`.

Regras: nenhum componente importa primitivo; a camada é a única que muda quando a paleta é recalibrada.

### 10.2 Camada 2 — Semânticos

Papéis estáveis por tema: `color.bg.base`, `color.bg.surface`, `color.text.primary`, `color.text.secondary`, `color.accent.default`, `color.accent.on`, `color.focus.ring`, `color.border.subtle`, `color.border.interactive`, `color.status.danger`, `color.status.success`, `space.panel.padding`, `radius.control`, `motion.panel`.

Regras: o tema troca **apenas** esta camada; nenhum semântico aponta para outro semântico; nomes descrevem função, não aparência (`text.secondary`, não `cinza-claro`).

### 10.3 Camada 3 — Componente

Contrato de cada componente: `track.row.height`, `track.row.bg.hover`, `track.row.bg.selected`, `track.row.text.playing`, `sidebar.width.expanded`, `sidebar.item.height`, `player.bar.height`, `album.cover.radius`, `toast.max-width`, `modal.scrim`.

Regras: componente só referencia semânticos; não há hex na camada de componente; cada token tem documentação (uso, estados, tamanho mínimo).

### 10.4 Formato e governança [R]

- Fonte única em TOML/JSON versionado, com um gerador que emite constantes Rust tipadas e a tabela deste documento. Nada de parse de tema em tempo de execução.
- Nomes em `kebab-case` com três segmentos no mínimo; proibido `color.1`, `blue`, `big`.
- Todo token novo exige justificativa e par de contraste quando for cor de texto/fundo.
- Tokens obsoletos são marcados `deprecated` por uma versão antes de remoção.
- Teste automatizado: nenhum par semântico texto/fundo abaixo do limiar; nenhum componente com hex literal.

---

## 11. Temas

| Tema | Estado | Regras |
|---|---|---|
| **Grafite (escuro)** | [R] padrão do produto | paleta §4.2; superfícies em degraus; sombra só em overlay |
| **Papel (claro)** | [R] completo | paleta §4.3; off-white de janela; `text.tertiary` restrito |
| **Seguir o sistema** | [R] padrão de comportamento | lê a preferência do Windows e reage em tempo real |
| **Alto contraste** | [Q] P0 de acessibilidade, implementação a definir | mapear cores forçadas do Windows (SystemColor) ou tema dedicado; nunca ignorar |
| **Variações de acento** | [Q] P1 | âmbar/cobre fixos no MVP; customização depois |

Regras: tema é persistido e restaurado; trocar de tema não muda layout nem tamanhos; nenhum componente conhece o nome do tema, só os semânticos; capturas de tela de documentação sempre nos dois temas; o tema de alto contraste é testado com os quatro esquemas do Windows ([[Agente 09 - Accessibility Specialist]]).

---

## 12. DPI e consistência no Windows

### 12.1 Fatos

- [F] Unidades lógicas: o egui usa `pixels_per_point = zoom × escala nativa`; a 150%, 1 unidade lógica = 1,5 px físicos ([[Agente 09 - Accessibility Specialist]]).
- [F] Escalas comuns no Windows: 100, 125, 150, 175, 200, 225, 250% (e maiores). Há bugs abertos de redimensionamento ao mover a janela entre monitores com DPI diferente no egui (issue #7648).
- [F] O Windows 11 separa **escala de exibição** de **tamanho do texto** (Configurações → Acessibilidade → Tamanho do texto), que amplia fonte sem mudar o DPI.
- [F] Per-monitor DPI awareness V2 é o modo que permite janela nítida em monitores de escalas diferentes (Microsoft).

### 12.2 Regras de projeto [R]

1. **Tudo em unidades lógicas**; nenhuma constante em pixel físico.
2. **Traços snapados:** espessura efetiva = `round(espessura_lógica × ppp).max(1) / ppp`. Borda de 1 unidade nunca desaparece; a 125% ela pode virar 1 px físico e a 150% 2 px.
3. **Grade de ícones** em 16/20/24 lógicos; rasterizar do vetor no tamanho físico, não escalar bitmap.
4. **Texto:** tamanhos ímpares só em múltiplos de 1 lógico; testar hinting a 100/125/150/200%.
5. **Capas:** decodificar no bucket físico necessário (ex.: 2× para HiDPI) e cachear por bucket; nunca reamostrar por frame.
6. **Atlas de fontes:** regenerar ao mudar escala ou monitor; monitorar RAM com acentos e CJK ([[Agente 03 - Performance Engineer]]).
7. **Layout:** testar 100–200% e dois monitores com escalas diferentes; a 200%, sidebar+conteúdo+player continuam utilizáveis; abaixo da largura mínima, colapsar sidebar e painel direito.
8. **Janela:** tamanho mínimo e máximo em unidades lógicas; restaurar posição só se ainda visível no monitor atual.
9. **Chrome:** [Q] barra de título nativa (melhor DPI e consistência) ou própria (mais identidade). [R] Nativa no MVP; customização depois, se houver ganho medido.
10. **Windows:** seguir claro/escuro do sistema, respeitar alto contraste e "reduzir movimento", usar diálogos nativos para abrir pasta/arquivo, teclas de mídia/SMTC ([[Agente 01 - UI-UX Designer]]).
11. **Cursor e alvos:** 32×32 para mouse, mínimo legal 24×24, 44×44 em toque; hitbox medida a 200% também.
12. **Escala de texto independente:** [Q] P1; se implementada, capa o layout por regiões e nunca corta controle essencial.

### 12.3 Matriz de verificação de DPI

| Escala | Janela 960×600 | Dois monitores | Critério |
|---|---|---|---|
| 100% | baseline | mesmo DPI | sem clipping, bordas de 1 px |
| 125% | layout completo | 100 + 125 | sem texto borrado, sem 0,5 px perdido |
| 150% | layout completo | 150 + 100 | foco visível, ícones nítidos |
| 200% | ações principais visíveis | 200 + 150 | sem corte, player utilizável |
| 250% | modo compacto | — | conteúdo essencial acessível |

---

## 13. Acessibilidade visual (alinhamento com o Agente 09)

- Contraste: §4; todo par texto/fundo essencial ≥ 4,5:1; UI ≥ 3:1.
- Foco: anel de 2 px de acento + offset de 2 px, nunca só mudança de cor de fundo; visível sobre `bg.base`, `bg.surface` e `bg.selected`.
- Alvos: 32×32 de projeto, 24×24 mínimo, 44×44 em toque.
- Cor nunca é o único canal: reprodução, erro, seleção e shuffle têm ícone/forma/rótulo.
- Movimento reduzido: §8.
- Alto contraste: §11.
- Escala de texto/DPI: §12.
- Nomes e papéis: cada componente de §9 declara o papel UIA esperado; ícones só-ícone têm nome.

---

## 14. Questões em aberto

1. **[Q] Fonte:** embutir Inter (consistência, +tamanho) ou usar Segoe UI Variable do sistema (leve, dependente da versão do Windows)?
2. **[Q] Chrome da janela:** barra de título nativa ou própria? Qual o custo real de DPI e acessibilidade da própria?
3. **[Q] Densidade padrão:** 40 px confortável ou 32 px compacta? É preferência do usuário ou padrão fixo?
4. **[Q] Tema padrão:** seguir o sistema, escuro fixo ou claro fixo? O escuro é a identidade, mas seguir o sistema é mais nativo.
5. **[Q] Alto contraste:** mapear SystemColor do Windows ou manter um tema dedicado? Quem valida com os quatro esquemas?
6. **[Q] Indicador de reprodução animado:** vale o custo de repaint ou o ícone estático basta?
7. **[Q] Capa placeholder:** monograma + cor de hash ou padrão geométrico gerado? Qual envelhece melhor?
8. **[Q] Now Playing:** painel, página, tela cheia ou combinação? O MVP fica só com painel?
9. **[Q] Acento customizável:** âmbar/cobre fixos ou escolha do usuário (P1)? Muda os contrastes verificados.
10. **[Q] Espaço para idioma:** pt-BR e en-US no MVP? Os tamanhos de linha e truncamento mudam com o idioma.
11. **[Q] Escala de texto independente do DPI:** entra no MVP ou P1?
12. **[Q] Ícones:** Lucide é suficiente para todos os estados (play, pause, shuffle, repeat, volume mudo) ou precisa de conjunto próprio?
13. **[Q] Light theme no player bar:** mesma superfície do conteúdo ou leve separação tonal?
14. **[Q] Tokens:** TOML/JSON gerado para Rust é aceitável para a equipe ou preferem constantes Rust escritas à mão no MVP?

---

## 15. Fontes

Acessos em **2026-12-16**.

1. W3C — *Web Content Accessibility Guidelines (WCAG) 2.2*: https://www.w3.org/TR/WCAG22/
2. W3C — *Understanding SC 1.4.3 Contrast (Minimum)*: https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html
3. W3C — *Understanding SC 1.4.11 Non-text Contrast*: https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast.html
4. Inter (rsms) — licença e projeto: https://rsms.me/inter/ · https://github.com/rsms/inter
5. JetBrains Mono: https://www.jetbrains.com/lp/mono/ · Cascadia Code: https://github.com/microsoft/cascadia-code
6. Lucide Icons: https://lucide.dev/ · Phosphor: https://phosphoricons.com/ · Tabler: https://tabler.io/icons · Material Symbols: https://fonts.google.com/icons
7. Microsoft Learn — *High DPI desktop application development on Windows*: https://learn.microsoft.com/en-us/windows/win32/hidpi/high-dpi-desktop-application-development-on-windows
8. Microsoft Support — *Windows 11: Accessibility settings* (tamanho do texto e efeitos visuais): https://support.microsoft.com/windows
10. egui — README e issue de DPI multi-monitor #7648: https://github.com/emilk/egui · https://github.com/emilk/egui/issues/7648
11. SIL Open Font License 1.1: https://openfontlicense.org/
12. Notas internas: [[Agente 01 - UI-UX Designer]], [[Agente 03 - Performance Engineer]], [[Agente 09 - Accessibility Specialist]], [[Identidade Visual]], [[Design System]].

---

*Relatório do Agente 02 — Visual Designer. Proposta de direção artística; nenhum valor de performance foi medido no RustSound e todos os contrastes devem ser reverificados na implementação com o tema real renderizado.*
