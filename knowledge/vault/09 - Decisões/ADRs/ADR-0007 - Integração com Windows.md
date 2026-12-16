---
type: adr
id: ADR-0007
aliases: ["Integração com Windows"]
status: proposta
updated: 2026-12-16
tags:
  - rustsound
  - adr
  - windows
---
# ADR-0007 - Integração com Windows

- **Estado**: proposta
- **Data**: 2026-12-16

## Contexto
Um player desktop legítimo precisa de bandeja, controles de mídia (SMTC), instância única, atalhos e instalação - sem virar app web disfarçado.

## Problema
Quais integrações no MVP e com quais crates?

## Alternativas consideradas
- **tray-icon 0.28 + global-hotkey 0.11 + souvlaki 0.9 (SMTC) + windows-rs**: ecossistema Rust existente.
- **single-instance**: última release 2021-12 - desfavorável; alternativa: mutex nomeado via windows-rs.
- Instalador: Inno Setup (simples, maduro) vs WiX (MSI) vs MSIX (Store/identidade).

## Impactos
souvlaki tem reescrita 1.0 instável conforme README - planejar fallback com SMTC direto via windows-rs. Assinatura de código tem custo.

## Decisão
MVP: bandeja, SMTC, instância única (mutex), atalhos globais, restaurar janela. Pós-MVP: associação de arquivos, auto-update assinado, MSIX/Inno.

## Justificativa
Integrações do MVP são as que afetam o uso diário; o resto entra quando houver infraestrutura de release.

## Consequências
Ver [[Dependências]]; validar SMTC em spike.
