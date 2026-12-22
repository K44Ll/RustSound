---
type: revisao-agente
agente: "UI Mobile Player"
rodada: 1
data: 2026-12-22
status: aberta
tags: [rustsound, revisao, ui]
---
# UI Mobile Player — Wave 2 (experiência de reprodução)

Branch `agent/ui-mobile-player`, worktree `/tmp/opencode/wt-ui-mobile-player`, base `agent/ui-mobile-base` (f47ebda). Escopo: reprodução no app Flutter (`mobile/app`). **`theme.dart`, `home_screen.dart`, `library_screen.dart` e `settings_screen.dart` não foram alterados.**

## O que mudou

- **`mobile/app/lib/src/widgets/cover_art.dart` (novo):** capa gerada a partir de hash do id (FNV-like, 31 bits) → matiz; saturação e luminosidade fixadas por tema (0.82 no claro, 0.24 no escuro) para manter AA da inicial. Primeira runa do título (não o primeiro code unit) em serifa, raio configurável (`card` no player, `control` no mini) e fio `line`. É decorativa: fica fora da árvore de acessibilidade porque o título sempre aparece ao lado.
- **`mobile/app/lib/src/screens/player_screen.dart`:** de placeholder para a tela de reprodução completa, parametrizada e sem mudar chamadas de backend/áudio. Capa grande, título em serifa (`headlineMedium`), artista em `bodyLarge`/`inkSoft`, slider de seek com valor otimista durante o arrasto, tempos em mono (`labelMedium`), play/pause/prev/next, shuffle e repeat (off/fila/faixa) com ponto de estado, volume opcional, banner de erro, estado de buffering, fila em bottom sheet e empty state honesto sem faixa. Layout: coluna centralizada (máx. 420 dp, capa máx. 360) abaixo de 720 dp; capa e controles lado a lado acima. Rola com texto grande.
- **`mobile/app/lib/src/widgets/transport_bar.dart`:** mini player com capa de 44, hierarquia título/artista, linha fina de progresso (determinada ou indeterminada ao carregar), erro com ícone + texto, `onOpen` opcional e botões desabilitados sem faixa. Todos os campos novos são opcionais, então `home_screen.dart` continua compilando sem alteração.

Nenhum pacote novo e nenhuma chamada de `MusicBackend`/`just_audio` mudou: os widgets continuam presentacionais e recebem callbacks.

## Achados

| ID | Severidade | Status | Local | Evidência | Correção |
|---|---|---|---|---|---|
| MPL-01 | Alta | aberto | `home_screen.dart:115` | `PlayerScreen` é aberto como `const PlayerScreen()`, sem faixa, player, posição nem fila; a tela completa existe mas mostra só o estado vazio no app real. | Passar `_current`, `_playing`, posição/duração do `_player`, callbacks e fila. Fora do meu escopo (arquivo de outro agente); a API já aceita tudo. |
| MPL-02 | Média | corrigido | `transport_bar.dart` | Mini player só tinha play/pause/prev/next; sem progresso, buffering ou erro. | Campos opcionais `position`, `duration`, `buffering`, `error`, `onOpen`; progresso com semântica percentual; botões desabilitados sem faixa. |
| MPL-03 | Média | corrigido | `player_screen.dart` | Tela era um placeholder com empty state apenas. | Experiência completa parametrizada: capa, seek, transporte, modos, volume, fila, erro e buffering. |
| MPL-04 | Média | aberto | geral | Sem Flutter/Dart nesta sandbox: nenhum `flutter analyze`, `flutter test` ou `flutter build` rodou. | Validar numa máquina com toolchain antes de integrar. |
| MPL-05 | Média | aberto | `player_screen.dart` | Shuffle/repeat/volume têm callbacks, mas o app não tem esses estados; sem wiring aparecem desabilitados. | Ligar aos modos do player (e persistir) na integração da Home. |
| MPL-06 | Baixa | aberto | `cover_art.dart` | Os tints HSL não foram vistos em dispositivo; podem ficar dissonantes em algum matiz nos quatro temas. | Revisar visualmente e, se preciso, limitar a faixa de hue. |
| MPL-07 | Baixa | aberto | geral | Falta teste com TalkBack, escala de fonte 200% e paisagem; as fontes Ratio não são embutidas (herdado da base). | Sessão de teste em dispositivo; decidir sobre embutir as fontes. |

## Propostas de token (`theme.dart` não alterado)

- **`AppMotion`**: `fast 120 ms` (hover/foco), `base 180 ms` (painéis), `panel 240 ms` (diálogos), `easeOut`. Já está no Design System, mas não existe em `theme.dart`; hoje nenhum widget anima com duração compartilhada.
- **Estilo "tempo"**: o par decorrido/total usa `labelMedium` (mono). Se virar padrão em mais telas, vale um nome semântico no `TextTheme` com numerais tabulares em vez de repintar `fontFeatures` em cada arquivo.
- **Observação:** `sliderTheme.inactiveTrackColor: muted` foi mantido (≥5:1 em todos os temas). Não sobrescrevi para `line`, que é decorativo e ficaria abaixo de 3:1.

## Riscos

- **Não compilado:** nomes de API menos comuns (`IconButton.filled` com `styleFrom`, `showModalBottomSheet(useSafeArea/showDragHandle)`, `FractionallySizedBox` no sheet, `HSLColor.fromAHSL`, `Slider.semanticFormatterCallback`, `MergeSemantics`) precisam de confirmação com `flutter analyze`.
- **Integração pendente (MPL-01):** sem wiring, a tela do player e o seek não aparecem no app real; o mini player também não abre a tela (`onOpen` não passado).
- **Seek otimista:** se o player demorar a emitir a nova posição, o slider pode voltar por um frame após o arrasto.
- **Alvos de toque:** 3 botões de 48 + play de 64 = 256 dp; cabe em 320 dp de tela com padding de 24, mas fica apertado em janelas muito estreitas ou split-screen.
- **Acessibilidade:** contraste calculado a partir dos tokens da base; falta validação com leitor de tela.
