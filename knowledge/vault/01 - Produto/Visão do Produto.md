---
title: Visão do Produto
project: RustSound
status: consolidado
date: 2026-12-16
tags: [rustsound, produto]
---

# Visão do Produto

## O que é

Um player de música desktop para Windows, nativo em Rust, focado em biblioteca local, que abre rápido, consome pouco e oferece uma interface própria e agradável.

## Para quem

- **Primária:** quem mantém uma biblioteca local grande (milhares a dezenas de milhares de faixas) em PC modesto e quer um player rápido, sem conta e sem nuvem.
- **Secundária:** quem organiza playlists e valoriza capa, ordem de álbum e integridade dos arquivos.
- **Terciária:** quem alterna streaming e acervo local e quer algo discreto ao lado do navegador.

## Proposta de valor

> Para donos de biblioteca local no Windows, especialmente em PCs modestos, o RustSound é um player nativo e local-first que abre rápido, encontra e toca qualquer faixa com fluidez, preserva os arquivos e oferece uma interface própria agradável — diferente de suítes sobrecarregadas, de players minimalistas que não organizam acervo e de apps Electron pesados.

## Diferenciais defensáveis

1. Execução local-first impecável (sem conta, sem telemetria obrigatória).
2. Performance como identidade, medida em hardware modesto.
3. Design próprio e coerente.
4. Cuidado com os arquivos do usuário (somente leitura por padrão).
5. Disciplina de escopo.

"Feito em Rust" não é diferencial de compra; é meio.

## Anti-objetivos

Não ser: catálogo de streaming, loja, rede social, gerenciador de podcasts, suíte de DSP/plugins, app Electron, produto multi-usuário.

## Relação com outros documentos

- Detalhamento completo: relatório do Agente 07 em `10 - Pesquisa/Relatórios dos Agentes/Agente 07 - Product Manager.md`.
- Corte de escopo: [[Escopo do MVP]].
- Direção visual e de interação: [[Design System]] · [[Experiência do Usuário]].
