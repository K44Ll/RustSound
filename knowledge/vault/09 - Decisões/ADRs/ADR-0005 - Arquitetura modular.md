---
type: adr
id: ADR-0005
status: proposta
updated: 2026-12-16
tags:
  - rustsound
  - adr
  - arquitetura
---
---
title: ADR-0005 - Arquitetura modular
project: RustSound
status: proposta
date: 2026-12-16
tags: [rustsound, adr, arquitetura]
---

# ADR-0005 — Workspace modular com dependências unidirecionais

## Identificador

ADR-0005

## Título

Organização em workspace Rust com crates por responsabilidade e comunicação por comandos/eventos.

## Contexto

A UI não deve controlar detalhes do motor de áudio; indexação não pode bloquear reprodução nem a thread principal; as bordas (áudio, relógio, filesystem, leitura de tags) precisam ser testáveis com duplos.

## Problema

Um crate monolítico ou vários crates? Que modelo de concorrência e de estado?

## Alternativas consideradas

1. **Monólito em módulos** — simples no início; fronteiras viram convenção, não compilação.
2. **Workspace com crates por responsabilidade** — fronteiras impostas pelo compilador; build paralelo; mais `Cargo.toml`.
3. **Serviços assíncronos com tokio** — justificável para rede, não para áudio de tempo real nem para UI.

## Decisão

**Proposta (não aprovada):** workspace com:

    rustsound-app        (binário, wiring, ciclo de vida)
    ├── rustsound-ui     (egui, views, design system)
    ├── rustsound-audio  (engine, backend cpal, decode)
    ├── rustsound-library(indexação, metadados, playlists)
    ├── rustsound-db     (SQLite, migrações, consultas)
    ├── rustsound-core   (modelos, comandos, eventos, erros, config)
    └── rustsound-platform (Windows: tray, mídia, atalhos, paths)

Regras:

- Dependências apontam só para baixo: `app → ui/audio/library/platform → core`; `db` é usado por `library`, não por `ui`.
- UI e serviços conversam por enums versionados de **Command** e **Event** (canal), nunca por referências diretas ao motor.
- Thread principal: UI. Thread prioritária: áudio. Thread dedicada: escrita no SQLite. Pool: indexação (I/O + parse).
- Sem tokio no core. Rede, se existir, fica em crate opcional desligada por padrão.

## Justificativa

As fronteiras mais caras de corrigir depois são exatamente UI↔áudio e indexação↔reprodução. Impor isso pelo compilador custa pouco agora e evita acoplamento irreversível.

## Riscos

- Fragmentação excessiva em crates pequenos; começar com os 7 acima, não mais.
- Contratos de comandos/eventos podem crescer demais; versionar e manter snapshots de teste.

## Estado

`proposta` — detalhada no relatório do Agente 05. Restaurada em 2026-12-16 pelo arquiteto-chefe após o arquivo desaparecer do vault durante um processo paralelo.

## Links

- [[Arquitetura Geral]]
- [[Comunicação Interna]]
- [[Concorrência]]
