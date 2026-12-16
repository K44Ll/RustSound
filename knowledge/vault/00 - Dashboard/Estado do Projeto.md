---
title: Estado do Projeto
project: RustSound
status: planejamento
updated: 2026-12-16
tags:
  - rustsound
  - estado
---

# Estado do Projeto

## Semáforo

| Frente | Estado | Evidência |
|---|---|---|
| Pesquisa de GUI | 🟡 Proposta | [[GUI]]; requer spike comparativo |
| Motor de áudio | 🟡 Proposta | [[Motor de Áudio]]; sem device real testado |
| Persistência e indexação | 🟡 Proposta | [[Persistência]] · [[Indexação]] |
| Arquitetura modular | 🟡 Proposta | [[Arquitetura Geral]] |
| UI/UX | 🟢 Direção definida | Relatórios 01 e 02 |
| Produto e MVP | 🟢 Escopo proposto | Relatório 07 · [[Escopo do MVP]] |
| Performance | 🟡 Metas propostas | Relatório 03 · [[Estratégia de Performance]] |
| QA | 🟢 Estratégia definida | Relatório 08 · [[Estratégia de Testes]] |
| Segurança | 🟢 Política definida | Relatório 10 · [[Segurança]] |
| Acessibilidade | 🟡 Em pesquisa | Relatório 09 (em produção) |
| Implementação | ⚪ Não iniciada | Sem Cargo.toml, por decisão de fase |

## O que já é fato

- O projeto é um player desktop em Rust, Windows-first, local-first.
- O repositório não contém código de produto; apenas configuração, skills e documentação.
- As metas de performance **não foram medidas** no RustSound. Qualquer número é meta ou estimativa.

## O que ainda é hipótese

- Que uma GUI nativa em Rust atinja o nível visual e de acessibilidade exigido.
- Que o público-alvo valorize leveza a ponto de trocar de player.
- Que a indexação de 100k faixas caiba no orçamento de memória com SQLite paginado.
- Que o WASAPI em modo compartilhado entregue gapless confiável sem DSP próprio.

## Bloqueios

1. Nenhuma decisão técnica pode ser marcada como aprovada sem spike ou benchmark.
2. A implementação não começa antes da aprovação humana do escopo e da GUI.

## Última atualização

2026-12-16 — pesquisa dos 12 especialistas concluída; ADRs 0001–0010 indexados; consolidação e cortes de escopo propostos. Nada aprovado.


---

> [!warning] Correção do arquiteto-chefe (2026-12-16)
> Nem todos os 12 relatórios são independentes: apenas os dos agentes 10 e 12 sobreviveram como trabalhos de subagente; os demais foram consolidados pelo arquiteto-chefe após o limite de uso do ambiente. Relatórios independentes dos agentes 01, 03, 07 e 08 foram sobrescritos durante a consolidação e não são recuperáveis (sem Git/lixeira). Detalhes em [[Limitações Conhecidas]]. Nada está aprovado; ADRs 0001-0011 existem em estado de proposta, exceto 0009 e 0010 (aceitas em planejamento).