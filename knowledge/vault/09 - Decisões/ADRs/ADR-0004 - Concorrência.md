---
type: adr
id: ADR-0004
status: proposta
updated: 2026-12-16
tags:
  - rustsound
  - adr
  - concorrencia
---
# ADR-0004 - Concorrência

- **Estado**: proposta
- **Data**: 2026-12-16

## Contexto
O app tem UI, áudio em tempo real, indexação pesada de I/O e banco. Sem rede no MVP.

## Problema
Threads dedicadas com canais ou runtime async (Tokio)?

## Alternativas consideradas
- **Threads + crossbeam-channel**: previsível, sem executor, ideal para realtime e trabalho paralelo CPU/I/O.
- **Tokio**: ecossistema async, timers, rede - útil quando houver rede/timers, mas overhead conceitual e dependências no MVP.
- **rayon** para o pool de indexação em ambos os casos.

## Impactos
Mais código manual de orquestração; precisa de disciplina de shutdown e testes de concorrência.

## Decisão
Threads dedicadas com canais tipados; **sem async runtime no MVP**. Reavaliar ao adicionar rede (scrobbling/updates) se necessário.

## Justificativa
Nenhum requisito do MVP é dominado por I/O concorrente massivo além de disco, que rayon/threads resolvem. O callback de áudio não convive com async. Menos dependências = mais leve.

## Consequências
Mapa de threads e regras em [[Concorrência]].
