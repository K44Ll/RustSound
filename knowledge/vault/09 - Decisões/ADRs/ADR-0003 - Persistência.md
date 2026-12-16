---
type: adr
id: ADR-0003
status: proposta
updated: 2026-12-16
tags:
  - rustsound
  - adr
  - persistencia
---
# ADR-0003 - Persistência

- **Estado**: proposta
- **Data**: 2026-12-16

## Contexto
Biblioteca, playlists, histórico e configurações precisam de armazenamento confiável, consultável e rápido para 100k faixas, em desktop local.

## Problema
SQLite relacional, banco KV puro Rust, camada async ou arquivos simples?

## Alternativas consideradas
- **rusqlite 0.44 (SQLite bundled)**: SQL, índices, FTS5, WAL, maturidade máxima.
- **redb 5**: puro Rust, transacional, mas sem SQL (consultas viram código).
- **sqlx 0.9**: async e queries checadas, mas exige runtime async desnecessário.
- **JSON/TOML para tudo**: simples, mas não escala para busca e junções.
- **sled**: sem release desde 2024-10 - desfavorável.

## Impactos
C em build (bundled compila do fonte); esquema precisa de migrações. Positivo: ferramentas de integridade e recuperação.

## Decisão
**SQLite via rusqlite (feature bundled)** para biblioteca/playlists/histórico; **TOML** para configurações; cache de capas em disco.

## Justificativa
O volume e os tipos de consulta (busca, agrupamentos, ordenação) favorecem SQL. WAL permite leitura durante escrita. Configuração em TOML é legível e editável.

## Consequências
Migrações versionadas; um único escritor; plano de reconstrução a partir dos arquivos. Ver [[Persistência]].
