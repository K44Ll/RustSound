---
type: adr
id: ADR-0011
status: proposta
updated: 2026-12-16
tags:
  - rustsound
  - adr
  - workspace
---
# ADR-0011 - Organização do workspace

- **Estado**: proposta
- **Data**: 2026-12-16

## Contexto
Um player com UI, áudio, biblioteca e integração Windows pode virar um monolito difícil de testar e evoluir.

## Problema
Crate única com módulos ou workspace de crates com fronteiras?

## Alternativas consideradas
- **Workspace (rs-core, rs-audio, rs-library, rs-ui, rs-platform + binário)**: fronteiras verificadas pelo compilador, testes sem GUI/áudio, paralelismo de build.
- **Crate única**: mais simples no início, mas dependências vazam entre áreas e compilação fica monolítica.

## Impactos
Custo de mais Cargo.toml e dependências compartilhadas. Benefício: isolamento e clareza.

## Decisão
Workspace com 5 bibliotecas + binário ([[Estrutura de Módulos]]).

## Justificativa
O projeto prioriza arquitetura modular sem abstrações inúteis; crates por responsabilidade real são a materialização disso e permitem testar áudio/biblioteca sem UI.

## Consequências
Fronteiras documentadas na tabela de dependências; revisar se algum crate não se justificar.
