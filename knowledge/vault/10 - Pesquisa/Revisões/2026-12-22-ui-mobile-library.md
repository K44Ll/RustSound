---
type: revisao-agente
agente: "UI Mobile Biblioteca"
rodada: 1
data: 2026-12-22
status: aberta
tags: [rustsound, revisao, ui]
---
# UI Mobile Biblioteca — Wave 2 (biblioteca e listagem)

Branch `agent/ui-mobile-library`, worktree `/tmp/opencode/wt-ui-mobile-library`, sobre `agent/ui-mobile-base` (f47ebda). Escopo: experiência de biblioteca/navegação em `mobile/app/lib/src/screens/library_screen.dart` e nos widgets `track_tile.dart` / `section_label.dart`. Comportamento preservado: nenhuma chamada de backend nova; a tela continua abrindo vazia hoje.

## O que mudou

- **`widgets/track_tile.dart`:** `TrackTile` deixou de ser um `ListTile` padrão e passou a ser uma linha própria de 64 dp mínimos, com fio inferior (`line`), ícone de largura fixa, título e artista com `ellipsis`, e duração em mono (`labelMedium`) alinhada à direita. O estado atual ganhou três sinais simultâneos: forma do ícone (`graphic_eq` tocando → `play_arrow` selecionada → `music_note`), régua de acento de 2 px à esquerda (sempre presente, transparente quando ociosa, para não deslocar o texto) e cor do título. Duração desconhecida (`Duration.zero`) não mostra mais um `0:00` falso. `onTap` virou opcional para linhas somente leitura. Semântica: `MergeSemantics` + `Semantics(selected:)`, com o ícone anunciando “Tocando”.
- **`widgets/section_label.dart`:** novo parâmetro opt-in `rule: true` desenha um fio até a largura disponível, transformando o rótulo em divisor de seção. O índice visível (`01 / …`) é decorativo para leitores de tela: o nó anuncia só o nome da seção como cabeçalho (`header: true`). O padrão `rule: false` mantém Player/Configurações como estavam.
- **`screens/library_screen.dart`:** o placeholder virou uma superfície de navegação. `LibraryData` (faixas, álbuns, playlists) e `LibraryCollection` descrevem o conteúdo; `LibraryScreen` recebe `data` (vazio por padrão), `onRefresh`, `onTrackTap` e `playingTrackId`. Renderiza estado vazio, resumo mono (`12 faixas · 3 álbuns`), chips de filtro single-select (só para categorias existentes), seções numeradas (`Faixas`, `Álbuns`, `Playlists`), linhas de coleção sem chevron enquanto não houver destino, `RefreshIndicator` somente quando há callback e uma lista em **duas colunas** a partir de 720 dp, com conteúdo limitado a 960 dp e centralizado. O par de colunas usa `IntrinsicHeight` + `Row` esticada para os fios inferiores ficarem alinhados mesmo com quebra de título ou escala de texto.
- **`test/library_screen_test.dart` (novo):** dois testes de widget — biblioteca vazia mantém o estado vazio e esconde os filtros; biblioteca com uma faixa mostra título, duração `1:02`, chip `Faixas` e não mostra o estado vazio.

## Achados

| ID | Severidade | Status | Arquivo | Evidência | Correção |
|---|---|---|---|---|---|
| MLB-01 | média | corrigido | `widgets/track_tile.dart:23` (antes) | `ListTile` padrão: altura Material, sem fio, sem régua; linhas vizinhas sem separação editorial. | Linha própria com mínimo de 64 dp, fio inferior `line`, ícone e duração alinhados. |
| MLB-02 | média | corrigido | `widgets/track_tile.dart:22` (antes) | Seleção dependia só de cor (`selected` do `ListTile`) e do ícone trocar de cor; em daltonismo/escala de cinza ficava ambíguo. | Ícone muda de forma, régua de acento fixa e título acentuado; fundo a 6% é reforço, não o sinal. |
| MLB-03 | baixa | corrigido | `widgets/track_tile.dart:28` (antes) | Duração `0:00` aparecia quando o backend não informava duração. | Duração só é exibida quando `> Duration.zero`. |
| MLB-04 | média | corrigido | `widgets/track_tile.dart:23` (antes) | `ListTile` não anunciava estado selecionado nem “tocando”; leitor de tela recebia fragmentos soltos. | `MergeSemantics` + `Semantics(selected:)` + rótulo semântico do ícone. |
| MLB-05 | alta | corrigido | `screens/library_screen.dart:7` (antes) | Tela era só `SectionLabel` + `EmptyState`; nada de lista, filtros, grupos, atualização nem tablet. | Superfície de biblioteca com dados injetáveis, filtros, seções, pull-to-refresh opcional e duas colunas. |
| MLB-06 | baixa | corrigido | `widgets/section_label.dart:9` (antes) | Rótulo sem fio e com o índice lido literalmente (“zero um barra…”). | `rule` opt-in e semântica de cabeçalho com o nome limpo. |
| MLB-07 | média | aberta | `screens/library_screen.dart:63` | Não existe API de biblioteca no `MusicBackend`; em produção a tela ainda só mostra o estado vazio. | Ligar `LibraryData` ao núcleo Rust numa wave seguinte (sem alterar a assinatura de `LibraryScreen`). |
| MLB-08 | alta | aberta | `mobile/app` | Sem toolchain Flutter/Dart nesta sandbox: `flutter analyze`/`flutter test` não rodaram. | Rodar analyze/test numa máquina com Flutter antes do merge. |

## Propostas de token (não editei `theme.dart`)

- **`signalSurface` (ou `selectedRow`):** não há token para o fundo de linha selecionada; usei `accent.withValues(alpha: 0.06)`. Um token por tema deixaria o alfa explícito e contrastado.
- **`chipTheme` completo:** o tema define fundo, borda e rótulo do chip, mas não `selectedColor`/`checkmarkColor`/`labelStyle` selecionado. `_FilterBar` sobrescreve localmente; o ideal é resolver no tema.
- **`divider` de 1 px:** já existe via `dividerTheme` (`line`, 1 px); os fios das linhas usam `Border` direto. Um `hairline` token evitaria repetir a espessura.

## Contraste dos pares novos

Todos os textos novos usam pares já medidos na [[Design System]]: `ink/paper` ≥ 15, `muted/paper` ≥ 5, `inkSoft/raised` (chip) próximo de `inkSoft/paper` ≥ 10. `line` continua apenas decorativo; a borda do chip selecionado usa `inkSoft`, e o estado vem também de preenchimento, negrito e checkmark. Nada depende só de cor.

## Ferramentas

Revisão estática (sem `flutter`, `dart` ou `dartanalyzer`). Confirmei estrutura, balanceamento de delimitadores, nomes de API usados e imports. Não rodei `flutter analyze`, `flutter test` nem `flutter build`.

## Riscos

- **Sem compilação/teste:** APIs menos comuns (`SliverList.builder`, `ChoiceChip.side/showCheckmark`, `Semantics.selected`, `Ink` + `InkWell`) precisam de `flutter analyze`/`flutter test` numa máquina com toolchain.
- **`IntrinsicHeight` na grade de duas colunas:** custo pequeno por linha, mas proporcional ao número de linhas visíveis; validar com uma biblioteca grande.
- **Ordem de leitura em duas colunas:** o foco segue a ordem de pintura (linha a linha, esquerda→direita), que é a esperada, mas não foi testada com TalkBack.
- **Escala de texto:** alturas mínimas crescem com o texto; a duração à direita pode competir com o título em escalas extremas.
- **Sem dados reais:** filtros, grupos e pull-to-refresh não aparecem em produção até o backend existir; o layout de tablet não foi visto em dispositivo.
- **Acessibilidade:** rótulos semânticos revisados no código; falta teste com TalkBack e escala de fonte em dispositivo.
- **`playing` ainda não é passado pelo `HomeScreen`:** o parâmetro é opcional e a busca (arquivo de outro agente) só passa `selected`, então uma faixa em reprodução mostra `play_arrow` em vez do equalizador. Fica para a wave da tela inicial.
