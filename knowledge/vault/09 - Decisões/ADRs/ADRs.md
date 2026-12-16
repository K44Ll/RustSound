---
title: ADRs
project: RustSound
status: índice
date: 2026-12-16
tags: [rustsound, adr]
---

# Registros de Decisão Arquitetural

Toda decisão técnica importante vira um ADR com contexto, alternativas, decisão, justificativa e estado (`proposta`, `aprovada`, `rejeitada`).

> [!important] Regra de numeração
> Um número de ADR é **imutável** depois de referenciado por outra nota. Não criar um segundo ADR com o mesmo número; notas antigas que apontam para um título anterior devem ser atualizadas para o título canônico.

## Índice canônico

| ID | Decisão | Estado | Nota |
|---|---|---|---|
| 0001 | Escolha da GUI | **aprovada** (egui, 2026-12-16) | [[ADR-0001 - Escolha da GUI]] |
| 0002 | Motor de áudio | proposta | [[ADR-0002 - Motor de áudio]] |
| 0003 | Persistência | proposta | [[ADR-0003 - Persistência]] |
| 0004 | Concorrência | proposta | [[ADR-0004 - Concorrência]] |
| 0005 | Organização do workspace | proposta | [[ADR-0005 - Organização do workspace]] |
| 0006 | Indexação incremental | proposta | [[ADR-0006 - Indexação incremental]] |
| 0007 | Integração com Windows e distribuição | proposta | [[ADR-0007 - Integração com Windows]] |
| 0008 | Escopo do MVP | proposta | [[ADR-0008 - Escopo do MVP]] |
| 0009 | Privacidade e rede | proposta | [[ADR-0009 - Privacidade e rede]] |
| 0010 | Documentação no Obsidian | proposta | [[ADR-0010 - Documentação no Obsidian]] |
| 0011 | Fonte de música YouTube | **aprovada** (produto, 2026-12-16); adaptador proposto | [[ADR-0011 - Fonte de música YouTube]] |

## Decisões ainda sem ADR

- Identidade de faixa e estratégia de relink (path vs volume serial + file ID vs hash).
- Escala oficial de biblioteca (100k como p95; 1M como stress).
- Política de formatos e licenciamento de codecs (AAC).
- Windows 11-only vs Windows 10 "melhor esforço".
- Licença do projeto (proposta: MIT OR Apache-2.0).
- Timebox do planejamento e walking skeleton.

## Regra de aprovação

Um ADR só passa a `aprovada` com:
1. evidência de spike/benchmark quando envolver performance ou acessibilidade;
2. aprovação humana registrada no próprio ADR, com nome e data.

Nenhum ADR deste vault está aprovado em 2026-12-16.


---

## Atualização do arquiteto-chefe (2026-12-16, pós-consolidação)

- 0005: [[ADR-0005 - Arquitetura modular]] - restaurado pelo arquiteto-chefe após desaparecer do vault em um processo paralelo.
- 0006: **Indexação incremental** - proposta - [[ADR-0006 - Indexação incremental]].
- 0008: **Escopo do MVP** - proposta - [[ADR-0008 - Escopo do MVP]].
- 0009: **Privacidade e rede** - aceita pelo arquiteto-chefe (decorre do briefing) - [[ADR-0009 - Privacidade e rede]].
- 0010: **Documentação no Obsidian** - aceita - [[ADR-0010 - Documentação no Obsidian]].
- 0005: **Organização do workspace** - proposta - [[ADR-0005 - Arquitetura modular]] (aliases: "ADR-0005 - Organização do workspace"; a numeração 0011 foi reconciliada).

> "Aceita" aqui significa aceita pelo arquiteto-chefe em planejamento; aprovação humana continua exigida para as decisões de produto e tecnologia.