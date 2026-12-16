---
type: adr
id: ADR-0005
aliases: ["ADR-0005 - Organização do workspace"]
status: proposta
updated: 2026-12-16
tags:
  - rustsound
  - adr
  - workspace
  - arquitetura
---
# ADR-0005 - Organização do workspace

- **Estado**: proposta
- **Data**: 2026-12-16

## Contexto
Um player com UI, áudio, biblioteca e integração Windows pode virar um monolito difícil de testar e evoluir.

## Problema
Crate única com módulos ou workspace de crates com fronteiras explícitas?

## Alternativas consideradas
- **Workspace (core, audio, library/db, ui, platform + binário)**: fronteiras verificadas pelo compilador, testes sem GUI/áudio, build paralelo.
- **Crate única**: mais simples no início, mas dependências vazam entre áreas.
- **Serviços assíncronos**: desnecessário para áudio de tempo real e UI local.

## Decisão
Workspace Cargo com dependências unidirecionais:

```text
rustsound-app → ui · audio · library → db · platform · core
```

- `core` é domínio puro, sem I/O.
- A UI só conhece `Command`/`Event` e as portas `AudioControl`/`MediaSession`.
- O controlador é a única thread que toca o SQLite e a fonte YouTube.
- Sem Tokio no binário base.

## Consequências
Mais `Cargo.toml`s e custo de manutenção das fronteiras; ganho de testabilidade e isolamento. Revisar se algum crate deixar de se justificar.

## Detalhes
Fronteiras, ownership e concorrência em [[Detalhamento da arquitetura modular]] e [[Concorrência]].

## Links
- [[Estrutura de Módulos]]
- [[Arquitetura Geral]]
