---
type: revisao-agente
agente: "UI Mobile Home"
rodada: 1
data: 2026-12-22
status: aberta
tags: [rustsound, revisao, ui]
---
# UI Mobile Home — Wave 2 (busca e resultados)

Branch `agent/ui-mobile-home`, worktree `/tmp/opencode/wt-ui-mobile-home`, sobre `agent/ui-mobile-base` (f47ebda). Escopo: experiência de busca/início no app Flutter (`mobile/app`), sem tocar em `theme.dart` nem nas telas dos outros agentes.

## O que mudou

- **`screens/home_screen.dart` (reescrito):** estado de busca modelado por `_SearchPhase` (`idle`, `loading`, `results`, `empty`, `error`) no lugar da string `_status`; área de resultados com esqueleto de carregamento, estado vazio com ação, estado de erro com "Tentar de novo"; índices editoriais `01 / BUSCAR` e `02 / RESULTADOS`; layout responsivo com `LayoutBuilder`.
- **`widgets/search_field.dart` (novo):** campo com lupa à esquerda, botão de limpar que só existe quando há texto (e devolve o foco), submit pelo teclado e hint `Buscar no YouTube`.
- **`widgets/track_tile.dart`:** parâmetro opcional `index` (posição em mono, `01`, `02`…), `Semantics(selected:)` e ícone de equalizador na seleção usando `colorScheme.primary` (que é `accentFill`, ou seja, `signalDeep` no tema claro onde `signal` não passa AA).
- **`widgets/empty_state.dart`:** ação opcional e rolagem interna para tolerar escala de texto grande em telas baixas.
- **`test/widget_test.dart`:** dois testes novos (busca sem resultado e busca com erro + retry). **Não executados** nesta sandbox.
- Lógica preservada: as mesmas chamadas `MusicBackend.search` e `resolveStream`, o mesmo guard de busca concorrente, o mesmo player local de fallback e o mesmo transporte.

## Decisões com ID estável

- **MHO-01** — `_SearchPhase` em vez de string de status. Motivo: antes, durante a busca, a lista vazia era indistinguível de "nenhum resultado"; agora carregando, vazio e erro têm componentes próprios. `arquivo:line`: `home_screen.dart:45`.
- **MHO-02** — Corte responsivo em 720 px lógicos: abaixo disso a busca fica empilhada; acima, a busca vira uma coluna de 360 px ao lado dos resultados, com largura de conteúdo limitada a 1080. Baseado no espaço disponível (`constraints.maxWidth`), não no tipo de aparelho. `home_screen.dart:219`.
- **MHO-03** — O campo permanece editável durante a busca (só o botão desabilita). Desabilitar o campo fecharia o teclado e perderia o foco por nada; o guard em `_search` já impede buscas concorrentes.
- **MHO-04** — Esqueleto de carregamento estático (seis linhas), sem shimmer. O sistema pede que nada anime continuamente quando poderia ficar quieto; um pulso é repaint contínuo sem informação nova. `home_screen.dart:425`.
- **MHO-05** — Erros de reprodução saem da linha de status e viram banner persistente e dispensável acima do transporte, como pede [[Componentes]] ("erros persistentes vão para banners"). `home_screen.dart:507`.
- **MHO-06** — Resumo da busca e mensagem de erro são `liveRegion` para leitor de tela; o esqueleto não duplica o anúncio. `home_screen.dart:325` e `home_screen.dart:535`.
- **MHO-07** — Seleção de faixa tem três sinais (fundo do tile, `Semantics(selected:)` e ícone de equalizador), nunca só cor. `track_tile.dart:32`.
- **MHO-08** — Estado vazio e estado de erro têm saída: "Limpar busca" e "Tentar de novo". O retry reusa a última consulta e a devolve ao campo se ele tiver sido apagado, para não buscar texto invisível.

## Tokens propostos (não aplicados; `theme.dart` é de outro agente)

- `selectionTint` (fundo de linha selecionada) em vez do `accent.withValues(alpha: 0.08)` embutido no `listTileTheme`.
- `skeleton` (cor de placeholder) para não reutilizar `line`, que é decorativo mas tem outra função.
- `AppDurations` (`fast 120`, `panel 180`, `dialog 240`) já que o Design System define movimento e o tema não expõe durações.
- `contentMaxWidth` / `railWidth` como constantes de layout compartilhadas, hoje literais em `home_screen.dart`.

## Verificação

Esta sandbox não tem Flutter/Dart (`dart`, `flutter` e `dartanalyzer` ausentes). **Não rodei `flutter analyze`, `flutter test` nem `flutter build`.** A revisão foi estática: imports conferidos um a um, nomes de API plausíveis contra o Flutter Material 3 atual, delimitadores balanceados por script, e revisão manual de tipos (ex.: `switch` exaustivo sobre enum, `VoidCallback` recebendo closure que retorna `Future<void>`, `PreferredSize` no `AppBar.bottom`). O workspace Rust não foi tocado.

## Riscos em aberto

- **Sem compilação:** erros de tipo ou de API só aparecem com `flutter analyze` numa máquina com toolchain; os testes novos também não foram executados.
- **Layout largo:** em 720–800 px a coluna de resultados fica com ~360–440 px; o `AppBar` não acompanha o limite de 1080 do conteúdo em tablets grandes (título alinhado à borda, conteúdo centralizado).
- **Escala de texto:** o cabeçalho da busca usa uma `Row` (resumo + botão); a 200%+ o resumo trunca em duas linhas, mas a combinação extrema de fonte e largura mínima não foi medida.
- **Leitor de tela:** `liveRegion` e `Semantics(selected:)` são plausíveis, não testados com TalkBack.
- **Acento:** o botão primário e a faixa selecionada usam o mesmo acento. É o mesmo papel semântico (ação/estado), mas vale revisar visualmente se vira competição.
- **Fontes:** continuam sem pacote embutido; a hierarquia depende dos fallbacks do sistema.
