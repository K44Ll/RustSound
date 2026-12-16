---
type: revisao
rodada: 3
status: fechada-com-pendentes
data: 2026-12-16
tags: [rustsound, revisao, agentes]
---
# Revisão Round 3

10 revisores reavaliaram o projeto após a rodada 2. Relatórios em `10 - Pesquisa/Revisões/Round 3/`.

## Corrigido na Round 3 (commits `36ee3b7`, `77ecc75`)

| ID | Correção |
|---|---|
| R3-YT-01 / R3-S-02 (deadline) | Coleta dos pipes com `recv_timeout` de 1 s: nenhum caminho espera indefinidamente |
| R3-FE-01 / R3-A11Y-01 / R3-UX-02 | Enter da busca não ativa mais a lista (propriedade explícita da tecla) |
| R3-FE-04 / R3-UX-01 / R3-A11Y-02 / R3-V-04 | Rolagem deixou de rodar a cada frame: alvo pontual via `vertical_scroll_offset` |
| R3-FE-03 / R3-V-05 | Linha selecionada ganhou fundo (não só cor de texto) |
| R3-FE-02 / R3-UX-03 / R3-FN-02 | Guarda de teclado passou a observar campos de texto reais, não "qualquer foco" |
| R3-FE-07 / R3-FN-03 | Seleção e cursor da fila só mudam quando `play` é aceito; seleção é resetada ao trocar de lista |
| R3-V-02 / R3-A11Y-05 (parcial) | `weak_bg_fill` e `bg_stroke` tematizados |

## Abertos

- **R3-S-01 / R3-BE-01**: busca serial (InnerTube 20 s + yt-dlp 60 s) pode bloquear o controlador por até 80 s.
- **R3-V-01**: hex da paleta divergem dos tokens do Design System; `bg.base` não é o fundo da janela.
- **R3-A11Y-03**: seleção não move o foco AccessKit nem é anunciada.
- **R3-DB-01**: cursor restaurado usa posição por vídeo e pode voltar à primeira ocorrência duplicada.
- **R3-A-02/03/04**: cancelamento de preparação, estado do botão após falha e trava de `preparing`.
- **R3-BE-02**: fallback de busca pode mascarar erro do yt-dlp como "0 resultados".
- **R3-DB-02/03/04/05**, **R3-S-03**, **R3-FE-05/06/08**, **R3-V-03** e os herdados das rodadas 1–2 continuam abertos.

## Mobile

Toolchain instalada nesta sessão (Flutter 3.50.3 + Android SDK 36 + NDK 28.2) e APK do scaffold Flutter compilado (43,1 MB). O núcleo Rust ainda não está integrado; ver `mobile/README.md`.
