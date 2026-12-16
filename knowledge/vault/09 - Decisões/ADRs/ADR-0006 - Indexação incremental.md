---
type: adr
id: ADR-0006
status: proposta
updated: 2026-12-16
tags:
  - rustsound
  - adr
  - indexacao
---
# ADR-0006 - Indexação incremental

- **Estado**: proposta
- **Data**: 2026-12-16

## Contexto
Bibliotecas grandes não podem ser reescaneadas a cada abertura, nem congelar a UI.

## Problema
Rescan completo sempre, indexação em segundo plano com watcher, ou híbrido?

## Alternativas consideradas
- **Híbrido (incremental + watcher + reconcile)**: melhor UX e escala.
- **Só scan completo**: simples, mas lento e com I/O desnecessário.
- **Só watcher**: perde mudanças com o app fechado.

## Impactos
Complexidade de reconciliar estados; precisa de testes de idempotência e cancelamento.

## Decisão
Híbrido: (tamanho, mtime) por caminho em lotes SQLite; notify com debounce enquanto aberto; reconcile no início quando necessário; prioridades para nunca competir com áudio/UI.

## Justificativa
É o único desenho que atende simultaneamente a bibliotecas grandes, mudanças com o app fechado e responsividade.

## Consequências
Ver [[Indexação]] e casos de teste L-01..L-10.
