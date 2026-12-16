---
title: RustSound
project: RustSound
status: planejamento
phase: Fase 0 — Pesquisa e Arquitetura
date: 2026-12-16
tags:
  - rustsound
  - dashboard
  - mvp
---

# RustSound

> Um reprodutor de música desktop nativo, leve e local-first, escrito em Rust.
> Plataforma inicial: **Windows**. GUI nativa. Sem Electron, sem Chromium, sem WebView.

## Visão em uma frase

Um player que abre em menos de um segundo, toca a biblioteca local do usuário com confiabilidade e oferece uma interface própria, calma e refinada em computadores modestos.

## Objetivos desta fase

> Ponto de entrada operacional: [[Dashboard]].


1. Comparar as tecnologias candidatas com evidência, não por preferência.
2. Fixar a arquitetura modular e as fronteiras entre UI, áudio, biblioteca e persistência.
3. Delimitar o MVP e proteger o escopo.
4. Propor metas de performance mensuráveis, separando meta de resultado medido.
5. Registrar as decisões em ADRs e os riscos em notas próprias.
6. Deixar o vault utilizável como base para a implementação.

## Estado atual

- Planejamento em andamento, com o primeiro walking skeleton implementado: workspace Rust, domínio, fonte YouTube (porta + adaptador yt-dlp), SQLite, áudio e UI egui mínima.
- **Mudança de direção (2026-12-16):** as músicas vêm do YouTube, não de uma biblioteca local. Ver [[ADR-0011 - Fonte de música YouTube]].
- Relatórios de agentes concluídos: 01 (UI/UX), 02 (Visual), 03 (Performance), 07 (Produto), 08 (QA), 10 (Segurança e Privacidade).
- Relatórios dos 12 especialistas concluídos (o do Agente 02 foi reconstruído após perda do arquivo original).
- Consolidação e resolução de conflitos: [[Consolidação do Arquiteto-Chefe]].
- Estrutura do vault criada conforme a proposta do briefing, sem duplicar conteúdo dos relatórios.

## Decisões tomadas

> **Aprovadas pelo usuário em 2026-12-16:** egui como GUI ([[ADR-0001 - Escolha da GUI]]), YouTube como fonte de música ([[ADR-0011 - Fonte de música YouTube]]), Windows 10 suportado e licença Apache 2.0.
> Continuam como propostas: [[ADR-0002 - Motor de áudio]], [[ADR-0003 - Persistência]], [[ADR-0004 - Concorrência]] e [[ADR-0005 - Organização do workspace]].

## Decisões pendentes de aprovação humana

- GUI: recomendação preliminar e spike de validação ([[GUI]]).
- Escopo do MVP: corte final ([[Escopo do MVP]]).
- Formato de distribuição no Windows: MSIX vs MSI vs portátil (relatório 06).
- Assinatura de código: necessária antes da beta pública.

## Áreas do projeto

| Área | Nota | Relatório detalhado |
|---|---|---|
| Produto | [[Visão do Produto]] · [[Escopo do MVP]] | Agente 07 |
| UI/UX | [[Experiência do Usuário]] · [[Design System]] | Agentes 01 e 02 |
| Arquitetura | [[Arquitetura Geral]] | Agente 05 |
| Áudio | [[Motor de Áudio]] | Agente 04 |
| Performance | [[Estratégia de Performance]] | Agente 03 |
| Tecnologias | [[GUI]] · [[Dependências]] · [[Persistência]] · [[Indexação]] | Agentes 04, 05, 11 |
| Qualidade | [[Estratégia de Testes]] | Agente 08 |
| Segurança | [[Segurança]] · [[Privacidade]] | Agente 10 |
| Acessibilidade | [[Acessibilidade]] | Agente 09 |
| Riscos | [[Riscos Técnicos]] | Agente 12 + arquiteto-chefe |
| Decisões | [[ADRs]] · [[ADR-0001 - Escolha da GUI]] · [[ADR-0002 - Motor de áudio]] · [[ADR-0003 - Persistência]] · [[ADR-0004 - Concorrência]] · [[ADR-0005 - Arquitetura modular]] | arquiteto-chefe |

## Próximas etapas

1. Consolidar os 12 relatórios e resolver as discordâncias (Etapas C–E).
2. Rodar o spike de GUI (1 dia) antes de aprovar [[ADR-0001 - GUI]].
3. Validar as metas de performance em máquina de referência antes de tratá-las como orçamento.
4. Congelar o escopo do MVP por escrito.
5. Aprovação humana das decisões pendentes.
6. Somente então: plano de implementação.


---

> [!warning] Correção do arquiteto-chefe (2026-12-16)
> Nem todos os 12 relatórios são independentes: apenas os dos agentes 10 e 12 sobreviveram como trabalhos de subagente; os demais foram consolidados pelo arquiteto-chefe após o limite de uso do ambiente. Relatórios independentes dos agentes 01, 03, 07 e 08 foram sobrescritos durante a consolidação e não são recuperáveis (sem Git/lixeira). Detalhes em [[Limitações Conhecidas]]. Nada está aprovado; ADRs 0001-0011 existem em estado de proposta, exceto 0009 e 0010 (aceitas em planejamento).