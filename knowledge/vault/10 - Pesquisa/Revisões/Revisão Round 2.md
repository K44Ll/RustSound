---
type: revisao
rodada: 2
status: fechada-com-pendentes
data: 2026-12-16
tags: [rustsound, revisao, agentes]
---
# Revisão Round 2

10 revisores reavaliaram o projeto após as correções da Round 1. Relatórios completos em `10 - Pesquisa/Revisões/Round 2/`.

## Corrigidos na Round 2 (commits `8d900fd`, `1c94ecf`, `690fa27`, `efd5654`, `adc9e3c`, `966d5dc`, `ed79bee`, `7c03ae3`)

| ID | Correção |
|---|---|
| R2-BE-01 / R2-YT-01 | Deadlock de pipes eliminado: drenagem concorrente de stdout/stderr |
| R2-YT-02 | Timeout por operação (60 s busca/resolução, 900 s download) e limpeza de `.part` |
| R2-YT-03/04 | URL sem mime ou WebM/Opus rejeitada; UTF-8 inválido não perde o status |
| R2-BE-02 | Falha ao preparar faixa não desliga áudio em reprodução |
| R2-UX-01/02 | Sessão salva a faixa tocando; restauração não tenta resumir silêncio |
| R2-DB-02/04 | `busy_timeout` antes do WAL; id inválido não inutiliza a sessão |
| R2-FE-05/07 / R2-V-01/02/03 | Volume inicial aplicado, ids estáveis, truncamento, alvos de 28 px, transporte coerente |
| R2-A-01/05 | Uma preparação por vez; faixa atual sempre presente na fila salva |
| R2-FN-01/02/05 | `InnertubeSearch` ligado como busca primária; cookies configuráveis; limpeza de `id.ext.part` |
| A11Y-01 (parcial) / V-01 (parcial) | Navegação por teclado na lista; tokens e paleta do design system aplicados |
| R2-A-02 (parcial) | Fade-in de 40 ms na reprodução |

## Abertos

- **A-01**: `Player::clear()` ainda pode bloquear a thread da UI.
- **A11Y-02**: live regions/announcements via AccessKit.
- **R2-FN-03/04**: evicção pode remover faixa em reprodução; histórico gravado antes de tocar.
- **R2-A-03/04**: cobertura do ramo de erro e posição ao fim da faixa.
- **R2-V-04..10**: playlists como pílulas, densidade, hierarquia tipográfica.
- **R2-DB-01/03/05/06**: leitura da sessão não atômica, teste de concorrência, fila vazia, N+1.
- **R2-S-***: toolchain/MSRV/`--locked`, permissões de CI, symlinks na evicção.
- Herdados da Round 1: fila sem visão dedicada, seek/anterior na UI, design system incompleto, reduzir movimento, alto contraste.

## Próximo passo

Round 3 de verificação após o commit `7c03ae3`; depois `v1.0.2` com o pacote mobile atualizado.
