---
type: revisao-agente
agente: "UI Mobile Base"
rodada: 1
data: 2026-12-22
status: aberta
tags: [rustsound, revisao, ui]
---
# UI Mobile Base — Wave 1 (fundação visual)

Branch `agent/ui-mobile-base`, worktree `/tmp/opencode/wt-ui-mobile-base`. Escopo: fundação visual do app Flutter (`mobile/app`), sem redesenhar telas.

## O que mudou

- **`mobile/app/lib/src/theme.dart` (novo):** tokens semânticos dos quatro temas como `ThemeExtension` (`RustSoundTokens`), escalas de espaço (base 4), raios, famílias/escala tipográfica e construtores de `ThemeData` Material 3 (`RustSoundTheme`), com `ColorScheme`, `TextTheme` e temas de input, botões, card, list tile, slider, ícone, snackbar, bottom sheet, diálogo, popup, tooltip, progresso, chip e seleção de texto. Enum `AppTheme` com os quatro temas e `accentFill`.
- **`mobile/app/lib/src/app.dart` (novo):** `RustSoundApp` agora é stateful e dono do tema selecionado (padrão `AppTheme.escuro`, o mais próximo da UI anterior).
- **`mobile/app/lib/src/backend/music_backend.dart` (novo):** `MusicBackend`, `Track`, `DemoBackend` e `RustBackend` movidos de `main.dart` sem alterar a lógica.
- **`mobile/app/lib/src/screens/`:** `home_screen.dart` (a tela existente, com a mesma busca/transporte e a mesma ligação com os backends), `player_screen.dart`, `library_screen.dart` e `settings_screen.dart` (este hospeda o seletor dos quatro temas).
- **`mobile/app/lib/src/widgets/`:** `track_tile.dart`, `transport_bar.dart`, `section_label.dart` e `empty_state.dart`.
- **`mobile/app/lib/main.dart`:** reduzido à inicialização (`RustLib.init`, `AudioService.init`, `runApp`) e reexporta `app.dart`, `music_backend.dart` e `theme.dart` para não quebrar `test/widget_test.dart`.
- **Vault:** `02 - UI e UX/Design System.md` e `Identidade Visual.md` ganharam a nova proposta editorial (quatro temas, tabela de contraste); as propostas anteriores ficaram preservadas no fim de cada nota.

## Contraste (medido com a fórmula WCAG 2.x)

Todos os pares de texto usados passam AA, com uma decisão: no tema **claro**, `signal` sobre `paper` = 4.25 (falha) e `onSignal` sobre `signal` = 4.49 (limite). Por isso o tema claro usa `signalDeep` para texto e controles preenchidos (6.50 / 6.85). `line`/`lineStrong` ficam só decorativos; fronteiras funcionais usam `muted` (≥5:1). Tabela completa em [[Design System]].

## Pronto para a Wave 2

- `context.tokens` / `context.textTheme` para qualquer widget.
- `AppSpacing`, `AppRadii`, `AppFonts`, `AppTypeScale`.
- `AppTheme.values` com `label`, `tokens` e `themeData`; o seletor já aplica ao vivo a partir de Configurações.
- Telas vazias reais (`PlayerScreen`, `LibraryScreen`) e widgets reutilizáveis que a Wave 2 pode preencher sem tocar na fundação.

## Telas que faltam

- **Tocando agora:** capa grande, seek real, fila.
- **Biblioteca:** curtidas, álbuns, artistas, playlists.
- **Configurações:** áudio, cache, atalhos, além do seletor de tema.
- **Busca:** estados de carregamento/erro com componentes próprios.
- **Fila / Playlists / Detalhes de álbum/artista.**

## Ferramentas

Esta sandbox não tem Flutter/Dart (`flutter`, `dart` e `dartanalyzer` ausentes). **Não rodei `flutter analyze`, `flutter test` nem `flutter build`.** A revisão foi estática: chequei a estrutura dos arquivos, o balanceamento de delimitadores, os nomes de API usados e as referências antigas em `test/widget_test.dart` (que continua importando `main.dart`, coberto pelos reexports). O `cargo` do workspace não é afetado por esta mudança (só Dart/vault).

## Riscos em aberto

- **Sem compilação:** nomes de construtores de temas menos comuns (`CardThemeData`, `DialogThemeData`, `PopupMenuThemeData.textStyle`, `ChipThemeData.side`) precisam ser confirmados com `flutter analyze` numa máquina com toolchain.
- **Fontes:** Source Serif 4 / Geist / Geist Mono não são embutidas; em dispositivos sem elas a UI cai nos fallbacks. Decidir se a Wave 2 ou uma rodada posterior embute as fontes (OFL) no APK.
- **Default do tema:** `escuro` foi escolhido por proximidade com a UI anterior; pode mudar para `claro` ou "seguir o sistema" quando houver um seletor persistente.
- **Ícone do seletor:** a marca de seleção usa o acento do tema candidato (prévia), não o ativo; validar visualmente.
- **Acessibilidade:** contraste de texto verificado por cálculo; falta teste com TalkBack e escala de fonte em dispositivo.
