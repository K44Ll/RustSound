---
type: adr
id: ADR-0008
status: proposta
updated: 2026-12-16
tags:
  - rustsound
  - adr
  - produto
---
# ADR-0008 - Escopo do MVP

- **Estado**: proposta
- **Data**: 2026-12-16

## Contexto
Há dezenas de recursos desejáveis (EQ, letras, scrobbling, sync, plugins) e o risco clássico de nunca lançar.

## Problema
O que entra na primeira versão utilizável?

## Alternativas consideradas
Ver tabela completa em [[Escopo do MVP]]: MVP (biblioteca, navegação, player, fila, playlists, bandeja/SMTC, configurações, temas, acessibilidade), Pós-MVP (EQ, ReplayGain, letras, scrobbling opt-in, crossfade, M3U, auto-update), Futuro (plugins, sync, streaming, visualizações).

## Impactos
Cortar agora reduz risco de projeto; adiar recursos não os elimina.

## Decisão
MVP = abrir, varrer, encontrar, tocar, organizar e controlar - com qualidade, leveza e acessibilidade. Nada de DSP avançado, rede ou plugins.

## Justificativa
Foco é o maior multiplicador de qualidade: um player simples e excelente ensina o que o usuário precisa antes de adicionar complexidade.

## Consequências
Reavaliar a cada release com dados de uso (sem telemetria: feedback e issues).
