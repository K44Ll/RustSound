---
type: adr
id: ADR-0010
status: aceita
updated: 2026-12-16
tags:
  - rustsound
  - adr
  - documentacao
---
# ADR-0010 - Documentação no Obsidian

- **Estado**: aceita
- **Data**: 2026-12-16

## Contexto
O planejamento precisa de uma base de conhecimento viva, interligada e revisável, versionada junto ao código.

## Problema
Onde vive a documentação oficial do projeto?

## Alternativas consideradas
- **Vault Obsidian em knowledge/vault (git)**: grafo, links, propriedades, edição local.
- Docs em README/wiki: menos navegável e sem grafo.
- Ferramenta externa SaaS: quebra o local-first.

## Impactos
Notas precisam de disciplina (sem duplicação, com fontes).

## Decisão
Documentação oficial no vault Obsidian em knowledge/vault/, acessada via MCP do Obsidian, versionada no Git.

## Justificativa
Permite o grafo de conhecimento produto↔design↔arquitetura↔áudio↔performance exigido no planejamento.

## Consequências
Este vault: comece por [[RustSound]].
